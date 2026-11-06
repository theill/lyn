use alacritty_terminal::{
    grid::Scroll,
    index::{Column, Line, Point, Side},
    selection::{Selection, SelectionType},
    term::{TermMode, cell::Flags},
    vte::ansi::{Color, CursorShape},
};
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use lyn::{
    input,
    session::{Session, Size},
    theme,
};
use std::sync::atomic::Ordering;

pub struct TerminalView {
    generation: u64,
    rect: Rect,
    font_size: f32,
    shapes: Vec<Shape>,
    cursor: Option<(Rect, CursorShape)>,
    pub mode: TermMode,
    pub scroll_offset: usize,
    scroll_remainder: f32,
    last_mouse: Option<(usize, usize)>,
    pub rebuilds: u64,
    atlas_size: [usize; 2],
    atlas_fill: f32,
    pixels_per_point: f32,
    hyperlinks: Vec<(Rect, String)>,
}
impl Default for TerminalView {
    fn default() -> Self {
        Self {
            generation: 0,
            rect: Rect::NOTHING,
            font_size: 0.0,
            shapes: Vec::new(),
            cursor: None,
            mode: TermMode::empty(),
            scroll_offset: 0,
            scroll_remainder: 0.0,
            last_mouse: None,
            rebuilds: 0,
            atlas_size: [0; 2],
            atlas_fill: 0.0,
            pixels_per_point: 0.0,
            hyperlinks: Vec::new(),
        }
    }
}
impl TerminalView {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        session: &mut Session,
        font_size: f32,
        active: bool,
    ) -> bool {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let font = FontId::monospace(font_size);
        let cell_width = ui.fonts_mut(|f| f.glyph_width(&font, 'M'));
        let cell = egui::vec2(cell_width, (font_size * 1.5).ceil());
        let content = rect.shrink2(egui::vec2(18.0, 12.0));
        let size = Size {
            columns: (content.width() / cell.x).floor().max(2.0) as usize,
            rows: (content.height() / cell.y).floor().max(1.0) as usize,
        };
        if let Err(e) = session.resize(size) {
            session.metadata.lock().error = Some(e);
        }
        let generation = session.generation.load(Ordering::Acquire);
        let atlas_size = ui.fonts(|f| f.font_image_size());
        let atlas_fill = ui.fonts(|f| f.font_atlas_fill_ratio());
        if generation != self.generation
            || content != self.rect
            || font_size != self.font_size
            || atlas_size != self.atlas_size
            || atlas_fill < self.atlas_fill
            || ui.pixels_per_point() != self.pixels_per_point
        {
            self.rebuild(ui, session, content, cell, font.clone());
            self.generation = generation;
            self.rect = content;
            self.font_size = font_size;
            self.atlas_size = ui.fonts(|f| f.font_image_size());
            self.atlas_fill = ui.fonts(|f| f.font_atlas_fill_ratio());
            self.pixels_per_point = ui.pixels_per_point();
        }
        let painter = ui.painter().with_clip_rect(rect);
        painter.rect_filled(rect, 0.0, theme::BACKGROUND);
        painter.extend(self.shapes.iter().cloned());
        if active
            && !ui.ctx().wants_keyboard_input()
            && let Some((r, _)) = self.cursor
        {
            ui.ctx().output_mut(|o| {
                o.ime = Some(egui::output::IMEOutput {
                    rect,
                    cursor_rect: r,
                });
            });
        }
        if let Some((r, shape)) = self
            .cursor
            .filter(|_| self.scroll_offset == 0 && !session.has_exited())
        {
            if active {
                match shape {
                    CursorShape::Beam => {
                        painter.rect_filled(
                            Rect::from_min_size(r.min, Vec2::new(2.0, r.height())),
                            0.0,
                            theme::ACCENT,
                        );
                    }
                    CursorShape::Underline => {
                        painter.rect_filled(
                            Rect::from_min_size(
                                r.left_bottom() - Vec2::new(0.0, 2.0),
                                Vec2::new(r.width(), 2.0),
                            ),
                            0.0,
                            theme::ACCENT,
                        );
                    }
                    CursorShape::Hidden => {}
                    _ => {
                        painter.rect_filled(r, 1.0, theme::ACCENT.gamma_multiply(0.42));
                    }
                }
            } else {
                painter.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0_f32, theme::MUTED),
                    egui::StrokeKind::Inside,
                );
            }
        }
        if self.scroll_offset > 0 {
            let text = format!("↑ {} lines  ·  Esc to return", self.scroll_offset);
            let galley = painter.layout_no_wrap(text, FontId::proportional(11.0), theme::TEXT);
            let r = Rect::from_min_size(
                rect.right_bottom() - galley.size() - Vec2::new(24.0, 18.0),
                galley.size() + Vec2::new(12.0, 8.0),
            );
            painter.rect_filled(r, 4.0, theme::RAISED);
            painter.galley(r.min + Vec2::new(6.0, 4.0), galley, theme::TEXT);
        }
        if session.has_exited() {
            painter.text(
                rect.center_bottom() - Vec2::new(0.0, 24.0),
                egui::Align2::CENTER_BOTTOM,
                "Shell exited · ⌘T opens a new session",
                FontId::proportional(12.0),
                theme::MUTED,
            );
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
        }
        if ui.input(|i| i.modifiers.mac_cmd)
            && response.hovered()
            && let Some(pos) = ui.input(|i| i.pointer.hover_pos())
            && let Some((_, url)) = self.hyperlinks.iter().find(|(r, _)| r.contains(pos))
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if response.clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                return true;
            }
        }
        let shift = ui.input(|i| i.modifiers.shift);
        let mouse_modifiers = ui.input(|i| input::mouse_modifiers(i.modifiers));
        let mouse_mode = self.mode.intersects(TermMode::MOUSE_MODE) && !shift;
        if response.hovered() {
            let delta = ui.input(|i| i.raw_scroll_delta.y);
            if delta != 0.0 {
                self.scroll_remainder += delta / cell.y;
                let lines = self.scroll_remainder.trunc() as i32;
                self.scroll_remainder -= lines as f32;
                if lines != 0 {
                    if mouse_mode {
                        let pos = ui.input(|i| i.pointer.hover_pos()).unwrap_or(content.min);
                        let (col, row) = coords(pos, content, cell, size);
                        for _ in 0..lines.unsigned_abs().min(12) {
                            if let Some(b) = input::mouse_report(
                                (if lines > 0 { 64 } else { 65 }) | mouse_modifiers,
                                col,
                                row,
                                false,
                                self.mode,
                            ) {
                                send(session, b);
                            }
                        }
                    } else if self.mode.contains(TermMode::ALT_SCREEN) {
                        let key = if lines > 0 {
                            egui::Key::ArrowUp
                        } else {
                            egui::Key::ArrowDown
                        };
                        for _ in 0..lines.unsigned_abs().min(12) {
                            if let Some(b) =
                                input::key_bytes(key, egui::Modifiers::NONE, self.mode, false)
                            {
                                send(session, b);
                            }
                        }
                    } else {
                        session.scroll(Scroll::Delta(lines));
                    }
                    ui.ctx().request_repaint();
                }
            }
        }
        if let Some(pos) = response.interact_pointer_pos().or_else(|| {
            if response.hovered() {
                ui.input(|i| i.pointer.hover_pos())
            } else {
                None
            }
        }) {
            let (col, row) = coords(pos, content, cell, size);
            if mouse_mode {
                let mut down_button = None;
                let mut changed = false;
                for (button, code) in [
                    (egui::PointerButton::Primary, 0),
                    (egui::PointerButton::Middle, 1),
                    (egui::PointerButton::Secondary, 2),
                ] {
                    let (pressed, released, down) = ui.input(|i| {
                        (
                            i.pointer.button_pressed(button),
                            i.pointer.button_released(button),
                            i.pointer.button_down(button),
                        )
                    });
                    if down {
                        down_button = Some(code);
                    }
                    for release in [false, true] {
                        let triggered = if release { released } else { pressed };
                        if triggered {
                            changed = true;
                            if let Some(bytes) = input::mouse_report(
                                code | mouse_modifiers,
                                col,
                                row,
                                release,
                                self.mode,
                            ) {
                                send(session, bytes);
                            }
                        }
                    }
                }
                if !changed
                    && self.last_mouse != Some((col, row))
                    && (self.mode.contains(TermMode::MOUSE_MOTION)
                        || down_button.is_some() && self.mode.contains(TermMode::MOUSE_DRAG))
                {
                    let button = (32 + down_button.unwrap_or(3)) | mouse_modifiers;
                    if let Some(b) = input::mouse_report(button, col, row, false, self.mode) {
                        send(session, b);
                    }
                }
                self.last_mouse = Some((col, row));
            } else {
                let point = Point::new(Line(row as i32 - self.scroll_offset as i32), Column(col));
                let side = if (pos.x - content.left()) % cell.x > cell.x * 0.5 {
                    Side::Right
                } else {
                    Side::Left
                };
                if response.double_clicked() {
                    session.terminal.lock().selection =
                        Some(Selection::new(SelectionType::Semantic, point, side));
                    session.touch();
                } else if response.triple_clicked() {
                    session.terminal.lock().selection =
                        Some(Selection::new(SelectionType::Lines, point, side));
                    session.touch();
                } else if response.drag_started() {
                    let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
                    let (c, r) = coords(origin, content, cell, size);
                    session.terminal.lock().selection = Some(Selection::new(
                        SelectionType::Simple,
                        Point::new(Line(r as i32 - self.scroll_offset as i32), Column(c)),
                        Side::Left,
                    ));
                    session.touch();
                } else if response.dragged() {
                    if let Some(s) = session.terminal.lock().selection.as_mut() {
                        s.update(point, side);
                    }
                    session.touch();
                } else if response.clicked() {
                    session.terminal.lock().selection = None;
                    session.touch();
                }
            }
        }
        response.clicked() || response.drag_started() || response.is_pointer_button_down_on()
    }
    fn rebuild(&mut self, ui: &egui::Ui, session: &Session, rect: Rect, cell: Vec2, font: FontId) {
        // Snapshot only the viewport; release the parser lock before font layout / painting.
        let (cells, selection, cursor, offset, mode, colors) = {
            let term = session.terminal.lock();
            let content = term.renderable_content();
            (
                content
                    .display_iter
                    .map(|c| (c.point, c.cell.clone()))
                    .collect::<Vec<_>>(),
                content.selection,
                content.cursor,
                content.display_offset,
                content.mode,
                *content.colors,
            )
        };
        self.mode = mode;
        self.scroll_offset = offset;
        self.shapes.clear();
        self.hyperlinks.clear();
        self.rebuilds += 1;
        let row = cursor.point.line.0 + offset as i32;
        self.cursor = if row >= 0 && row < session.size().rows as i32 {
            Some((
                Rect::from_min_size(
                    rect.min
                        + egui::vec2(cursor.point.column.0 as f32 * cell.x, row as f32 * cell.y),
                    cell,
                ),
                cursor.shape,
            ))
        } else {
            None
        };
        let mut run = String::new();
        let mut run_pos = rect.min;
        let mut run_fg = theme::TEXT;
        let mut run_flags = Flags::empty();
        let mut run_row = -1;
        let mut next_column = 0;
        let flush =
            |text: &mut String, pos: Pos2, fg: Color32, flags: Flags, shapes: &mut Vec<Shape>| {
                if text.trim().is_empty() {
                    text.clear();
                    return;
                }
                let format = egui::TextFormat {
                    font_id: font.clone(),
                    color: fg,
                    italics: flags.contains(Flags::ITALIC),
                    underline: if flags.intersects(Flags::ALL_UNDERLINES) {
                        Stroke::new(1.0_f32, fg)
                    } else {
                        Stroke::NONE
                    },
                    strikethrough: if flags.contains(Flags::STRIKEOUT) {
                        Stroke::new(1.0_f32, fg)
                    } else {
                        Stroke::NONE
                    },
                    ..Default::default()
                };
                let mut job = egui::text::LayoutJob::default();
                job.append(text, 0.0, format);
                let galley = ui.fonts_mut(|f| f.layout_job(job));
                let y = ((cell.y - galley.size().y) * 0.5).max(0.0);
                shapes.push(Shape::galley(pos + egui::vec2(0.0, y), galley, fg));
                text.clear();
            };
        for (point, c) in cells {
            let row = point.line.0 + offset as i32;
            let pos = rect.min + egui::vec2(point.column.0 as f32 * cell.x, row as f32 * cell.y);
            if let Some(link) = c.hyperlink() {
                let uri = link.uri();
                if uri.starts_with("https://") || uri.starts_with("http://") {
                    self.hyperlinks
                        .push((Rect::from_min_size(pos, cell), uri.to_owned()));
                }
            }
            let resolve = |color: Color, bold: bool| {
                let index = match color {
                    Color::Indexed(i) => Some(i as usize),
                    Color::Named(n) => Some(n as usize),
                    _ => None,
                };
                if let Some(rgb) = index.and_then(|i| colors[i]) {
                    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
                } else {
                    theme::color(color, bold)
                }
            };
            let mut fg = resolve(c.fg, c.flags.contains(Flags::BOLD));
            let mut bg = resolve(c.bg, false);
            if c.flags.contains(Flags::INVERSE) {
                std::mem::swap(&mut fg, &mut bg);
            }
            if c.flags.contains(Flags::DIM) {
                fg = fg.gamma_multiply(0.65);
            }
            if selection.is_some_and(|s| s.contains(point)) {
                bg = theme::SELECTION;
            }
            if bg != theme::BACKGROUND {
                let ppp = ui.pixels_per_point();
                let snap =
                    |p: Pos2| Pos2::new((p.x * ppp).round() / ppp, (p.y * ppp).round() / ppp);
                let mut mesh = egui::Mesh::default();
                mesh.add_colored_rect(Rect::from_min_max(snap(pos), snap(pos + cell)), bg);
                self.shapes.push(Shape::mesh(mesh));
            }
            if c.flags
                .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
            {
                continue;
            }
            if let Some((parts, alpha)) = block_element(c.c)
                .filter(|_| !c.flags.contains(Flags::HIDDEN) && c.zerowidth().is_none())
            {
                flush(&mut run, run_pos, run_fg, run_flags, &mut self.shapes);
                next_column = usize::MAX;
                // Snap to physical pixels so neighbouring cells meet without seams or overlap.
                let ppp = ui.pixels_per_point();
                let snap = |v: f32| (v * ppp).round() / ppp;
                let color = fg.gamma_multiply(alpha);
                let mut mesh = egui::Mesh::default();
                for [x0, y0, x1, y1] in parts {
                    mesh.add_colored_rect(
                        Rect::from_min_max(
                            Pos2::new(snap(pos.x + x0 * cell.x), snap(pos.y + y0 * cell.y)),
                            Pos2::new(snap(pos.x + x1 * cell.x), snap(pos.y + y1 * cell.y)),
                        ),
                        color,
                    );
                }
                self.shapes.push(Shape::mesh(mesh));
                continue;
            }
            let flags = c.flags & (Flags::ITALIC | Flags::ALL_UNDERLINES | Flags::STRIKEOUT);
            let special =
                !c.c.is_ascii() || c.zerowidth().is_some() || c.flags.contains(Flags::WIDE_CHAR);
            if row != run_row
                || fg != run_fg
                || flags != run_flags
                || point.column.0 != next_column
                || special
            {
                flush(&mut run, run_pos, run_fg, run_flags, &mut self.shapes);
                run_pos = pos;
                run_fg = fg;
                run_flags = flags;
                run_row = row;
            }
            run.push(if c.flags.contains(Flags::HIDDEN) {
                ' '
            } else {
                c.c
            });
            if let Some(chars) = c.zerowidth() {
                run.extend(chars);
            }
            next_column = point.column.0 + 1;
            if special {
                flush(&mut run, run_pos, run_fg, run_flags, &mut self.shapes);
                next_column = usize::MAX;
            }
        }
        flush(&mut run, run_pos, run_fg, run_flags, &mut self.shapes);
    }
}
/// Block elements (U+2580–U+259F) as (rects in cell fractions, coverage alpha). Painted as
/// geometry so they fill the whole cell regardless of line height, like other terminals do;
/// font glyphs only cover the font's ascent+descent and leave seams (e.g. Claude Code's logo).
fn block_element(ch: char) -> Option<(Vec<[f32; 4]>, f32)> {
    let quadrants = |mask: u8| {
        [
            (1, [0.0, 0.0, 0.5, 0.5]),
            (2, [0.5, 0.0, 1.0, 0.5]),
            (4, [0.0, 0.5, 0.5, 1.0]),
            (8, [0.5, 0.5, 1.0, 1.0]),
        ]
        .into_iter()
        .filter(|(bit, _)| mask & bit != 0)
        .map(|(_, r)| r)
        .collect()
    };
    let eighths = |n: u32| n as f32 / 8.0;
    Some(match ch as u32 {
        0x2580 => (vec![[0.0, 0.0, 1.0, 0.5]], 1.0),
        c @ 0x2581..=0x2588 => (vec![[0.0, 1.0 - eighths(c - 0x2580), 1.0, 1.0]], 1.0),
        c @ 0x2589..=0x258F => (vec![[0.0, 0.0, eighths(0x2590 - c), 1.0]], 1.0),
        0x2590 => (vec![[0.5, 0.0, 1.0, 1.0]], 1.0),
        c @ 0x2591..=0x2593 => (vec![[0.0, 0.0, 1.0, 1.0]], (c - 0x2590) as f32 * 0.25),
        0x2594 => (vec![[0.0, 0.0, 1.0, 0.125]], 1.0),
        0x2595 => (vec![[0.875, 0.0, 1.0, 1.0]], 1.0),
        0x2596 => (quadrants(4), 1.0),
        0x2597 => (quadrants(8), 1.0),
        0x2598 => (quadrants(1), 1.0),
        0x2599 => (quadrants(1 | 4 | 8), 1.0),
        0x259A => (quadrants(1 | 8), 1.0),
        0x259B => (quadrants(1 | 2 | 4), 1.0),
        0x259C => (quadrants(1 | 2 | 8), 1.0),
        0x259D => (quadrants(2), 1.0),
        0x259E => (quadrants(2 | 4), 1.0),
        0x259F => (quadrants(2 | 4 | 8), 1.0),
        _ => return None,
    })
}
fn coords(pos: Pos2, rect: Rect, cell: Vec2, size: Size) -> (usize, usize) {
    let col = ((pos.x - rect.left()) / cell.x).floor().max(0.0) as usize;
    let row = ((pos.y - rect.top()) / cell.y).floor().max(0.0) as usize;
    (col.min(size.columns - 1), row.min(size.rows - 1))
}
fn send(session: &Session, bytes: Vec<u8>) {
    if let Err(e) = session.write(bytes) {
        session.metadata.lock().error = Some(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_elements_fill_their_cell_fractions() {
        assert_eq!(block_element('█'), Some((vec![[0.0, 0.0, 1.0, 1.0]], 1.0)));
        assert_eq!(block_element('▌'), Some((vec![[0.0, 0.0, 0.5, 1.0]], 1.0)));
        assert_eq!(block_element('▁'), Some((vec![[0.0, 0.875, 1.0, 1.0]], 1.0)));
        assert_eq!(block_element('▛').unwrap().0.len(), 3);
        assert_eq!(block_element('▒').unwrap().1, 0.5);
        assert_eq!(block_element('a'), None);
    }
    #[test]
    fn ascii_run_width_matches_terminal_grid() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.set_pixels_per_point(2.0);
        for _ in 0..2 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                ctx.fonts_mut(|fonts| {
                    let font = FontId::monospace(14.0);
                    let width = fonts.glyph_width(&font, 'M');
                    let text = "Real shells. Native windows. Metal rendering.";
                    let galley = fonts.layout_no_wrap(text.into(), font, theme::TEXT);
                    for (index, glyph) in galley.rows[0].glyphs.iter().enumerate() {
                        assert!((glyph.pos.x - index as f32 * width).abs() < 0.5);
                    }
                    assert!((galley.size().x - text.len() as f32 * width).abs() < 1.0);
                });
            });
        }
    }
    #[test]
    fn unchanged_frames_reuse_terminal_layouts() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let settings = lyn::settings::Settings {
            shell: "/usr/bin/true".into(),
            ..Default::default()
        };
        let mut session =
            Session::spawn(&settings, std::path::Path::new("/tmp"), ctx.clone()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while !session.has_exited() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let mut parser: alacritty_terminal::vte::ansi::Processor = Default::default();
        parser.advance(
            &mut *session.terminal.lock(),
            &b"\x1b[32mCached rendering\x1b[0m\r\n".repeat(35),
        );
        session.touch();
        let mut view = TerminalView::default();
        let mut frame = |view: &mut TerminalView| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1100.0, 700.0))),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        view.show(ui, &mut session, 14.0, true);
                    });
                },
            );
        };
        frame(&mut view);
        frame(&mut view);
        assert!(view.rebuilds > 0 && !view.shapes.is_empty());
        let rebuilds = view.rebuilds;
        let started = std::time::Instant::now();
        for _ in 0..100 {
            frame(&mut view);
        }
        assert_eq!(
            view.rebuilds, rebuilds,
            "idle frames must not snapshot or lay out terminal text"
        );
        eprintln!("100 cached terminal UI frames: {:?}", started.elapsed());
        ctx.set_pixels_per_point(2.0);
        frame(&mut view);
        frame(&mut view);
        assert!(
            view.rebuilds > rebuilds,
            "display scale changes must refresh glyphs"
        );
    }
}
