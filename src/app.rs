use crate::{
    layout::{Axis, Direction, Layout, MAX_PANES},
    render::TerminalView,
    tab_style::{TAB_COLORS, TabStyle},
};
use alacritty_terminal::{
    grid::Scroll,
    index::{Point, Side},
    selection::{Selection, SelectionType},
    term::TermMode,
};
use eframe::egui::{self, FontId, Key, RichText, Vec2};
use lyn::{input, session::Session, settings::Settings, theme};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

fn header_button_style(ui: &mut egui::Ui, selected: bool) {
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.weak_bg_fill = if selected {
        theme::p().tab_selected
    } else {
        theme::p().header
    };
    widgets.hovered.weak_bg_fill = if selected {
        theme::p().tab_selected_hover
    } else {
        theme::p().tab_hover
    };
    widgets.active.weak_bg_fill = theme::p().tab_selected_hover;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        state.bg_stroke = egui::Stroke::NONE;
        state.expansion = 0.0;
    }
}

/// Space between pane cards, and between the cards and the window's sides.
const PANE_GAP: f32 = 6.0;
const PANE_RADIUS: f32 = 8.0;
/// The pane header's height, and the square buttons on its right.
const PANE_TITLE: f32 = 38.0;
const PANE_BUTTON: f32 = 22.0;
const PANE_BUTTON_GAP: f32 = 2.0;
/// The gap from a header button to the card's top edge, used at the right edge too.
/// With the program icon 12 points from the top and the left, the buttons' glyphs end
/// up the same distance from the top and right edges.
const PANE_BUTTON_INSET: f32 = (PANE_TITLE - PANE_BUTTON) / 2.0;
/// The header icon's distance from the card's left edge, the same as from its top.
const PANE_ICON_INSET: f32 = (PANE_TITLE - TAB_ICON.y) / 2.0;
const PANE_BUTTON_RADIUS: f32 = 5.0;
/// How long panes take to slide to their new places after a split, close or zoom.
const PANE_ANIMATION: f32 = 0.22;
/// How strongly a pane without focus is washed toward the background (0–255).
const UNFOCUSED_WASH: u8 = 110;
const TAB_ICON: Vec2 = Vec2::new(18.0, 14.0);
const TAB_ICON_STEP: f32 = 5.0;
/// Padding inside the track the tabs sit in, and the space between two tabs.
const TRACK_PAD: f32 = 4.0;
const TAB_GAP: f32 = 4.0;
const TAB_HEIGHT: f32 = 32.0;
/// Space from a tab's edge to its icon, and from the icon to the title.
const TAB_PAD: f32 = 14.0;
const TAB_ICON_GAP: f32 = 10.0;
/// How a pane names itself in its header and its tab: the program in the foreground,
/// or the shell and its folder while it waits at the prompt.
struct PaneLabel {
    name: String,
    detail: String,
    /// The program whose real icon to show; `None` at the shell prompt.
    program: Option<String>,
}
/// Icons are rasterised at this many pixels a side and drawn at 18 points.
const ICON_PIXELS: usize = 64;
/// A program's real icon, ready to draw: its texture, and the color around its artwork,
/// which fills the rest of the wide tile so the whole icon shows uncropped.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Icon {
    texture: egui::TextureId,
    background: egui::Color32,
}
/// The color an icon's artwork sits on, read from just inside the left and top edges of
/// its body (macOS icons keep about a tenth of their size as margin).
fn icon_background(pixels: &[u8], side: usize) -> egui::Color32 {
    let at = |x: f32, y: f32| {
        let (x, y) = ((x * side as f32) as usize, (y * side as f32) as usize);
        let i = (y * side + x) * 4;
        (pixels[i], pixels[i + 1], pixels[i + 2], pixels[i + 3])
    };
    [at(0.14, 0.5), at(0.5, 0.14), at(0.86, 0.5)]
        .into_iter()
        .max_by_key(|&(_, _, _, a)| a)
        .filter(|&(_, _, _, a)| a > 200)
        .map(|(r, g, b, _)| egui::Color32::from_rgb(r, g, b))
        .unwrap_or(egui::Color32::from_gray(40))
}
/// The real icon of the program in `pane`, looked up once per program name (see
/// `menu::program_icon`) and kept, including when it has none.
fn icon_texture(
    icons: &mut HashMap<String, Option<(egui::TextureHandle, egui::Color32)>>,
    ctx: &egui::Context,
    pane: &Pane,
    label: &PaneLabel,
) -> Option<Icon> {
    let program = label.program.as_ref()?;
    // Before the native library loads, ask again next frame instead of remembering
    // that this program has no icon.
    if !crate::menu::icons_ready() {
        return None;
    }
    icons
        .entry(program.clone())
        .or_insert_with(|| {
            let path = pane
                .session
                .foreground_executable()
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default();
            let pixels = crate::menu::program_icon(program, &path, ICON_PIXELS)?;
            let background = icon_background(&pixels, ICON_PIXELS);
            Some((
                ctx.load_texture(
                    format!("program-icon-{program}"),
                    egui::ColorImage::from_rgba_premultiplied([ICON_PIXELS; 2], &pixels),
                    egui::TextureOptions::LINEAR,
                ),
                background,
            ))
        })
        .as_ref()
        .map(|(texture, background)| Icon {
            texture: texture.id(),
            background: *background,
        })
}
/// The program a command line runs: `FOO=1 sudo /usr/bin/vim x` is `vim`.
fn program(command: &str) -> Option<&str> {
    command
        .split_whitespace()
        .find(|word| {
            !word.contains('=')
                && !matches!(
                    *word,
                    "sudo" | "exec" | "env" | "command" | "time" | "nohup"
                )
        })
        .map(|word| word.rsplit('/').next().unwrap_or(word))
        .filter(|word| !word.is_empty())
}
fn pane_label(pane: &Pane, shell: &str) -> PaneLabel {
    let meta = pane.session.metadata.lock();
    if pane.git_repo.is_some() {
        return PaneLabel {
            name: "git".into(),
            detail: folder(&meta.cwd),
            program: None,
        };
    }
    let running = meta
        .commands
        .back()
        .filter(|c| c.duration.is_none())
        .and_then(|c| program(&c.command));
    match running {
        Some(name) => PaneLabel {
            name: if name == "claude" {
                "Claude Code".into()
            } else {
                name.into()
            },
            detail: String::new(),
            program: Some(name.into()),
        },
        None => PaneLabel {
            name: shell.into(),
            detail: short_path(&meta.cwd),
            program: None,
        },
    }
}
/// The body of a macOS app icon, inside the margin of about a tenth it keeps around
/// its artwork.
const ICON_BODY_UV: egui::Rect = egui::Rect {
    min: egui::pos2(0.1, 0.1),
    max: egui::pos2(0.9, 0.9),
};
/// One card of an icon stack as it is drawn this frame.
#[derive(Clone, Copy, Debug)]
struct Card {
    icon: Option<Icon>,
    /// 0 in front, 1 behind it, and so on; fractional while the card moves.
    depth: f32,
    /// Raised a little while it travels, like a card being picked up.
    lift: f32,
    alpha: f32,
}
/// A tab's icon stack between frames: where each pane's card is drawn.
#[derive(Default)]
struct Stack {
    depths: HashMap<u64, f32>,
}
/// One rounded tile as an anti-aliased mesh that can be rotated, shaded top to bottom
/// and filled with a texture: the building block of the icon stack.
struct Tile {
    center: egui::Pos2,
    size: Vec2,
    radius: f32,
    angle: f32,
    /// Vertex colors at the top and bottom edge; multiplied with the texture, if any.
    top: egui::Color32,
    bottom: egui::Color32,
    /// How far the edge fades out, in points: a hairline for crisp edges, a few points
    /// for a soft shadow.
    feather: f32,
    texture: Option<(egui::TextureId, egui::Rect)>,
}
impl Tile {
    fn paint(&self, painter: &egui::Painter) {
        let segments = 6;
        let (w, h) = (self.size.x / 2.0, self.size.y / 2.0);
        let r = self.radius.min(w).min(h).max(0.0);
        let rot = egui::emath::Rot2::from_angle(self.angle);
        // The outline, corner by corner, with each point's outward normal.
        let mut outline: Vec<(Vec2, Vec2)> = Vec::with_capacity(4 * (segments + 1));
        for (corner, start) in [
            (Vec2::new(w - r, -h + r), -std::f32::consts::FRAC_PI_2),
            (Vec2::new(w - r, h - r), 0.0),
            (Vec2::new(-w + r, h - r), std::f32::consts::FRAC_PI_2),
            (Vec2::new(-w + r, -h + r), std::f32::consts::PI),
        ] {
            for step in 0..=segments {
                let normal = Vec2::angled(
                    start + std::f32::consts::FRAC_PI_2 * step as f32 / segments as f32,
                );
                outline.push((corner + normal * r, normal));
            }
        }
        let (texture, uv) = self.texture.unwrap_or((
            egui::TextureId::default(),
            egui::Rect::from_min_size(egui::epaint::WHITE_UV, Vec2::ZERO),
        ));
        let shade = |local: Vec2| {
            let t = ((local.y + h) / self.size.y).clamp(0.0, 1.0);
            self.top.lerp_to_gamma(self.bottom, t)
        };
        let uv_at = |local: Vec2| uv.min + ((local + Vec2::new(w, h)) / self.size) * uv.size();
        let place = |local: Vec2| self.center + rot * local;
        let mut mesh = egui::Mesh::with_texture(texture);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: self.center,
            uv: uv_at(Vec2::ZERO),
            color: shade(Vec2::ZERO),
        });
        let half = self.feather / 2.0;
        for (point, normal) in &outline {
            let inner = *point - *normal * half;
            let outer = *point + *normal * half;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: place(inner),
                uv: uv_at(inner),
                color: shade(inner),
            });
            mesh.vertices.push(egui::epaint::Vertex {
                pos: place(outer),
                uv: uv_at(outer),
                color: egui::Color32::TRANSPARENT,
            });
        }
        let n = outline.len() as u32;
        for i in 0..n {
            let j = (i + 1) % n;
            let (inner_i, outer_i, inner_j, outer_j) = (1 + 2 * i, 2 + 2 * i, 1 + 2 * j, 2 + 2 * j);
            mesh.add_triangle(0, inner_i, inner_j);
            mesh.add_triangle(inner_i, outer_i, inner_j);
            mesh.add_triangle(outer_i, outer_j, inner_j);
        }
        painter.add(mesh);
    }
}
/// A stack of tiles, one per pane: depth 0 is the focused pane, in front, and each
/// following card is the next pane to the right. A card is the program's real icon,
/// whole, on its own background color, or a terminal tile when it has none.
///
/// Each tile sits on a light rim with a soft shadow under it and a gloss over its top
/// half. The cards behind fan out to the right: each a little smaller, turned a little
/// further and a little darker than the one in front, so the stack reads as depth.
/// `spread` widens that fan for a moment when the tab is selected; `pop` swells the
/// front card (1.0 leaves it as it is).
fn program_icon(
    painter: &egui::Painter,
    left_center: egui::Pos2,
    cards: &[Card],
    spread: f32,
    pop: f32,
    ink: egui::Color32,
    paper: egui::Color32,
) {
    let front = egui::Rect::from_min_size(left_center - Vec2::new(0.0, TAB_ICON.y / 2.0), TAB_ICON);
    let dark_paper = {
        let [r, g, b, _] = paper.to_array();
        0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32 <= 140.0
    };
    let rim = if dark_paper {
        mix(paper, egui::Color32::WHITE, 0.13)
    } else {
        egui::Color32::WHITE
    };
    let stacked = cards.len() > 1;
    let mut order: Vec<&Card> = cards.iter().collect();
    order.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    for card in order {
        let depth = card.depth.max(0.0);
        let fade = |color: egui::Color32| color.gamma_multiply(card.alpha);
        let swell = 1.0 + (pop - 1.0) * (1.0 - depth).clamp(0.0, 1.0);
        let scale = (1.0 - 0.09 * depth) * swell;
        let size = TAB_ICON * scale;
        // Right edges step out by TAB_ICON_STEP, so each card behind shows a sliver.
        let center = egui::pos2(
            front.right() - (TAB_ICON.x * (swell - 1.0)) / 2.0 + TAB_ICON_STEP * depth * spread
                - size.x / 2.0,
            front.center().y + 0.4 * depth + card.lift,
        );
        // A slight lean in front, falling further away card by card.
        let angle = if stacked {
            (-2.5 + (5.5 * depth + 1.5 * depth * depth) * spread).to_radians()
        } else {
            0.0
        };
        let dim = 1.0 - 0.16 * depth;
        let darken = |color: egui::Color32| mix(color, egui::Color32::BLACK, 1.0 - dim);
        let radius = 4.0 * scale;
        let rim_width = if dark_paper { 0.8 } else { 1.1 };
        // Shadow: the tile's shape, a little lower, blurred by a wide feather.
        Tile {
            center: center + Vec2::new(0.0, 1.0 + card.lift.abs() * 0.5),
            size: size + Vec2::splat(1.0),
            radius: radius + 0.5,
            angle,
            top: fade(egui::Color32::from_black_alpha(if dark_paper {
                90
            } else {
                46
            })),
            bottom: fade(egui::Color32::from_black_alpha(if dark_paper {
                110
            } else {
                64
            })),
            feather: 3.0 + card.lift.abs(),
            texture: None,
        }
        .paint(painter);
        // Rim.
        Tile {
            center,
            size: size + Vec2::splat(2.0 * rim_width),
            radius: radius + rim_width,
            angle,
            top: fade(rim),
            bottom: fade(mix(rim, egui::Color32::BLACK, 0.06)),
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        // Body, lit from above: the icon's own background, or the terminal tile.
        let base = darken(card.icon.map_or(ink, |icon| icon.background));
        Tile {
            center,
            size,
            radius,
            angle,
            top: fade(mix(base, egui::Color32::WHITE, 0.12)),
            bottom: fade(base),
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        // The whole icon, scaled to the tile's height so nothing is cut off.
        if let Some(icon) = card.icon {
            Tile {
                center,
                size: Vec2::splat(size.y),
                radius: radius * 0.8,
                angle,
                top: fade(egui::Color32::from_gray((255.0 * dim) as u8)),
                bottom: fade(egui::Color32::from_gray((236.0 * dim) as u8)),
                feather: 0.4,
                texture: Some((icon.texture, ICON_BODY_UV)),
            }
            .paint(painter);
        }
        // Gloss: a soft highlight over the top half.
        Tile {
            center: center - egui::emath::Rot2::from_angle(angle) * Vec2::new(0.0, size.y * 0.22),
            size: Vec2::new(size.x - 1.5, size.y * 0.5),
            radius: radius - 0.5,
            angle,
            top: fade(egui::Color32::from_white_alpha(46)),
            bottom: egui::Color32::TRANSPARENT,
            feather: 0.6,
            texture: None,
        }
        .paint(painter);
        if card.icon.is_none() {
            let rot = egui::emath::Rot2::from_angle(angle);
            let at = |x: f32, y: f32| center + rot * (Vec2::new(x - 9.0, y - 7.0) * scale);
            let stroke = egui::Stroke::new(1.3_f32 * scale, fade(paper));
            painter.line(vec![at(4.5, 4.5), at(7.0, 7.0), at(4.5, 9.5)], stroke);
            painter.line_segment([at(9.0, 9.8), at(13.0, 9.8)], stroke);
        }
    }
}
/// A quiet square button in the title bar; the caller draws its glyph in the returned
/// color.
fn header_icon_button(ui: &mut egui::Ui, label: &str) -> (egui::Response, egui::Color32) {
    let response = ui
        .scope(|ui| {
            header_button_style(ui, false);
            ui.add_sized([26.0, 26.0], egui::Button::new("").corner_radius(5.0))
        })
        .inner
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let color = if response.hovered() || response.has_focus() {
        theme::p().text
    } else {
        theme::p().muted
    };
    (response, color)
}
/// Right to left in the pane header.
/// The pane header's buttons, right to left. A zoomed pane only offers restore and
/// close; zoom needs a second pane to make sense.
fn pane_buttons(panes: usize, zoomed: bool) -> Vec<(Action, &'static str)> {
    let mut buttons = vec![(Action::ClosePane, "Close pane · ⌘W")];
    if zoomed {
        buttons.push((Action::ZoomPane, "Restore pane · ⌘⇧↩"));
        return buttons;
    }
    if panes > 1 {
        buttons.push((Action::ZoomPane, "Zoom pane · ⌘⇧↩"));
    }
    buttons.push((Action::SplitBelow, "Split below · ⌘⇧D"));
    buttons.push((Action::SplitRight, "Split right · ⌘D"));
    buttons
}
fn pane_button_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    action: Action,
    zoomed: bool,
    color: egui::Color32,
) {
    // Drawn on a 16-point grid centred on the button, like the design they come from.
    let at = |x: f32, y: f32| center + Vec2::new(x - 8.0, y - 8.0);
    let stroke = egui::Stroke::new(1.3_f32, color);
    let line = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            stroke,
        ));
    };
    match action {
        Action::ClosePane => {
            line(&[(4.5, 4.5), (11.5, 11.5)]);
            line(&[(11.5, 4.5), (4.5, 11.5)]);
        }
        // Four corner brackets, pointing out to zoom and in to restore.
        Action::ZoomPane if zoomed => {
            line(&[(6.0, 2.5), (6.0, 6.0), (2.5, 6.0)]);
            line(&[(10.0, 2.5), (10.0, 6.0), (13.5, 6.0)]);
            line(&[(13.5, 10.0), (10.0, 10.0), (10.0, 13.5)]);
            line(&[(2.5, 10.0), (6.0, 10.0), (6.0, 13.5)]);
        }
        Action::ZoomPane => {
            line(&[(2.5, 6.0), (2.5, 2.5), (6.0, 2.5)]);
            line(&[(10.0, 2.5), (13.5, 2.5), (13.5, 6.0)]);
            line(&[(13.5, 10.0), (13.5, 13.5), (10.0, 13.5)]);
            line(&[(6.0, 13.5), (2.5, 13.5), (2.5, 10.0)]);
        }
        // A pane with the half that becomes the new pane tinted.
        _ => {
            let frame = egui::Rect::from_min_max(at(2.0, 3.0), at(14.0, 13.0));
            let radius = 2.5;
            let tint = color.gamma_multiply(0.38);
            if action == Action::SplitRight {
                let half = egui::Rect::from_min_max(at(8.0, 3.0), frame.max);
                painter.rect_filled(
                    half,
                    egui::CornerRadius {
                        nw: 0,
                        ne: radius as u8,
                        sw: 0,
                        se: radius as u8,
                    },
                    tint,
                );
                painter.vline(center.x, frame.y_range(), stroke);
            } else {
                let half = egui::Rect::from_min_max(at(2.0, 8.0), frame.max);
                painter.rect_filled(
                    half,
                    egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: radius as u8,
                        se: radius as u8,
                    },
                    tint,
                );
                painter.hline(frame.x_range(), center.y, stroke);
            }
            painter.rect_stroke(frame, radius, stroke, egui::StrokeKind::Middle);
        }
    }
}

/// The colors of a pane's card and header, worked out from the background the program
/// in it paints, so the header stays readable on a dark program in the light theme.
struct PaneColors {
    background: egui::Color32,
    text: egui::Color32,
    muted: egui::Color32,
    /// The header buttons at rest: lighter than `muted`, so they step back until
    /// you reach for them.
    button: egui::Color32,
    hover: egui::Color32,
    line: egui::Color32,
}
impl PaneColors {
    fn on(background: egui::Color32) -> Self {
        let p = theme::p();
        if background == p.background {
            return Self {
                background,
                text: p.text,
                muted: p.muted,
                button: if theme::is_dark() {
                    egui::Color32::from_rgb(94, 107, 125)
                } else {
                    egui::Color32::from_rgb(156, 165, 178)
                },
                hover: p.tab_hover,
                line: p.line,
            };
        }
        let [r, g, b, _] = background.to_array();
        let luma = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
        let text = if luma > 140.0 {
            egui::Color32::from_rgb(33, 40, 51)
        } else {
            egui::Color32::from_rgb(232, 235, 240)
        };
        Self {
            background,
            text,
            muted: mix(text, background, 0.4),
            button: mix(text, background, 0.55),
            hover: mix(background, text, 0.12),
            line: mix(background, text, 0.14),
        }
    }
}
/// `a` moved `t` of the way toward `b`.
fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let channel = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

/// A confirmation in Lyn's own style: a rounded card on a soft dimmed backdrop, the
/// question, a line of explanation, an optional preview, and two buttons on the right,
/// the confirming one filled. Return confirms and Escape or a click outside cancels.
/// `Some(true)` once confirmed, `Some(false)` once cancelled, `None` while it is open.
fn dialog(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    message: &str,
    preview: Option<&str>,
    cancel: &str,
    confirm: &str,
) -> Option<bool> {
    let p = theme::p();
    let mut answer = None;
    let response = egui::Modal::new(egui::Id::new(("dialog", id)))
        .backdrop_color(egui::Color32::from_black_alpha(if theme::is_dark() {
            110
        } else {
            46
        }))
        .frame(
            egui::Frame::new()
                .fill(p.background)
                .stroke(egui::Stroke::new(1.0_f32, p.line))
                .corner_radius(14.0)
                .inner_margin(egui::Margin::same(22))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 32,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(if theme::is_dark() { 120 } else { 40 }),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(380.0);
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
            ui.label(RichText::new(title).size(15.0).strong().color(p.text));
            ui.add_space(6.0);
            ui.label(RichText::new(message).size(12.5).color(p.muted));
            if let Some(preview) = preview {
                ui.add_space(12.0);
                egui::Frame::new()
                    .fill(p.panel)
                    .corner_radius(8.0)
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(preview).monospace().size(11.5).color(p.text));
                    });
            }
            ui.add_space(20.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if dialog_button(ui, confirm, true).clicked() {
                    answer = Some(true);
                }
                if dialog_button(ui, cancel, false).clicked() {
                    answer = Some(false);
                }
            });
        });
    if ctx.input(|i| i.key_pressed(Key::Enter)) {
        answer = Some(true);
    } else if response.should_close() {
        answer.get_or_insert(false);
    }
    answer
}
/// A pill button for `dialog`: filled with the accent when it confirms, quiet otherwise.
fn dialog_button(ui: &mut egui::Ui, text: &str, primary: bool) -> egui::Response {
    let p = theme::p();
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        FontId::proportional(13.0),
        if primary {
            egui::Color32::WHITE
        } else {
            p.text
        },
    );
    let size = Vec2::new((galley.size().x + 28.0).max(84.0), 30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hovered = response.hovered();
    let fill = match (primary, hovered) {
        (true, false) => p.accent,
        (true, true) => mix(p.accent, egui::Color32::BLACK, 0.12),
        (false, false) => p.raised,
        (false, true) => p.tab_hover,
    };
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, p.text);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

struct Pane {
    id: u64,
    session: Session,
    view: TerminalView,
    /// Set for the ⌘G git pane: the repository gitglance shows.
    git_repo: Option<PathBuf>,
    /// The bell rang while this pane was out of sight. Cleared once it is seen.
    bell: bool,
}
struct Tab {
    id: u64,
    style: TabStyle,
    pane_bounds: Option<egui::Rect>,
    panes: Vec<Pane>,
    active: usize,
    layout: Layout,
    /// The shell folder the git pane last followed, so a `cd` is only resolved once.
    git_followed: String,
    /// The project workspace file this tab was opened from, so opening it again shows
    /// these tabs instead of adding them twice.
    origin: Option<PathBuf>,
    /// The pane that fills the whole tab for now; the layout underneath is kept.
    zoomed: Option<u64>,
    /// Where each pane was drawn last frame, and the layout animation in progress:
    /// when it started and where each pane set out from.
    shown: HashMap<u64, egui::Rect>,
    animation: Option<(Instant, HashMap<u64, egui::Rect>)>,
}
impl Tab {
    /// Moves the panes from where they are drawn now to their new places over the next
    /// few frames. Called by the actions that change the layout, not by dragging a
    /// divider or resizing the window, which already follow the pointer.
    fn animate(&mut self) {
        self.animation = Some((Instant::now(), self.shown.clone()));
    }
    /// The panes on screen and where: just the zoomed one, or the whole layout.
    fn visible_panes(&self, rect: egui::Rect) -> Vec<(u64, egui::Rect)> {
        match self.zoomed {
            Some(id) if self.panes.iter().any(|p| p.id == id) => vec![(id, rect)],
            _ => self.layout.panes(rect, PANE_GAP),
        }
    }
}
/// Runs in the user's login shell, which can be zsh, bash or fish: only `exec` and one
/// single-quoted POSIX script, so every one of them parses it the same way.
const GIT_PANE_SCRIPT: &str = r#"exec /bin/sh -c 'if command -v gitglance >/dev/null 2>&1; then if gitglance --help 2>/dev/null | grep -q -- --repo; then exec gitglance --repo .; fi; printf "\n  This gitglance is too old for Lyn. Update it with:\n\n    gitglance update\n\n"; else printf "\n  The git pane uses gitglance, which isn'"'"'t installed. Install it with:\n\n    cargo install --git https://github.com/theill/gitglance\n\n"; fi; printf "  Press Return to close. "; read _'"#;
/// The top of the git repository `dir` is in: the nearest folder with a `.git` (a folder,
/// or the file a linked worktree has).
fn tab_git_repo(tab: &Tab, index: usize) -> Option<&PathBuf> {
    tab.panes[index].git_repo.as_ref()
}
fn repo_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}
impl Direction {
    fn shortcut(key: Key, modifiers: egui::Modifiers) -> Option<Self> {
        if !modifiers.mac_cmd || modifiers.ctrl {
            return None;
        }
        if modifiers.shift && !modifiers.alt && key == Key::ArrowRight {
            return Some(Self::Right);
        }
        if !modifiers.alt || modifiers.shift {
            return None;
        }
        match key {
            Key::ArrowLeft => Some(Self::Left),
            Key::ArrowRight => Some(Self::Right),
            Key::ArrowUp => Some(Self::Up),
            Key::ArrowDown => Some(Self::Down),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
    NewTab,
    EditTab,
    SplitRight,
    SplitBelow,
    ClosePane,
    History,
    Find,
    Preferences,
    ZoomIn,
    ZoomOut,
    ResetZoom,
    GrowPane,
    ShrinkPane,
    ZoomPane,
    Clear,
    NextTab,
    PreviousTab,
    FocusPane(Direction),
    GitPane,
    OpenWorkspace,
    SaveWorkspace,
    /// Menu-only: copy the selection.
    Copy,
    /// Menu-only: the pasteboard text arrives with the menu event.
    Paste,
    Quit,
    Palette,
}
impl Action {
    fn resize_shortcut(
        key: Key,
        physical_key: Option<Key>,
        modifiers: egui::Modifiers,
    ) -> Option<Self> {
        if !modifiers.mac_cmd || !modifiers.alt || modifiers.ctrl {
            return None;
        }
        let resize_key = |key| match key {
            Key::Plus | Key::Equals => Some(Self::GrowPane),
            Key::Minus => Some(Self::ShrinkPane),
            _ => None,
        };
        resize_key(key).or_else(|| physical_key.and_then(resize_key))
    }

    fn tab_shortcut(key: Key, modifiers: egui::Modifiers) -> Option<Self> {
        if !modifiers.mac_cmd || !modifiers.shift || modifiers.ctrl {
            return None;
        }
        // Layouts can report either the base bracket or the shifted brace.
        // Option may be necessary to produce brackets on non-US keyboards.
        match key {
            Key::OpenBracket | Key::OpenCurlyBracket => Some(Self::PreviousTab),
            Key::CloseBracket | Key::CloseCurlyBracket => Some(Self::NextTab),
            _ => None,
        }
    }
}
const ACTIONS: &[(&str, &str, Action)] = &[
    ("New tab", "⌘T", Action::NewTab),
    ("Open workspace…", "⌘O", Action::OpenWorkspace),
    ("Save workspace as…", "⌘⇧S", Action::SaveWorkspace),
    ("Rename tab", "⌘⇧R", Action::EditTab),
    ("Split right", "⌘D", Action::SplitRight),
    ("Split below", "⌘⇧D", Action::SplitBelow),
    ("Close pane", "⌘W", Action::ClosePane),
    ("Toggle command journal", "⌘⇧H", Action::History),
    ("Find in scrollback", "⌘F", Action::Find),
    ("Git details", "⌘G", Action::GitPane),
    ("Focus pane left", "⌘⌥←", Action::FocusPane(Direction::Left)),
    (
        "Focus pane right",
        "⌘⌥→ / ⌘⇧→",
        Action::FocusPane(Direction::Right),
    ),
    ("Focus pane above", "⌘⌥↑", Action::FocusPane(Direction::Up)),
    (
        "Focus pane below",
        "⌘⌥↓",
        Action::FocusPane(Direction::Down),
    ),
    ("Next tab", "⌘⇧]", Action::NextTab),
    ("Previous tab", "⌘⇧[", Action::PreviousTab),
    ("Clear screen and scrollback", "⌘K", Action::Clear),
    ("Increase text size", "⌘+", Action::ZoomIn),
    ("Decrease text size", "⌘−", Action::ZoomOut),
    ("Reset text size", "⌘0", Action::ResetZoom),
    ("Grow pane", "⌘⌥+", Action::GrowPane),
    ("Shrink pane", "⌘⌥−", Action::ShrinkPane),
    ("Zoom pane / restore", "⌘⇧↩", Action::ZoomPane),
    ("Settings", "⌘,", Action::Preferences),
];
// One catalog feeds both the native palette and the existing action dispatcher.
fn command_catalog() -> Result<String, serde_json::Error> {
    let commands: Vec<_> = ACTIONS
        .iter()
        .enumerate()
        .map(|(id, (title, shortcut, action))| {
            let (category, symbol, keywords) = match action {
                Action::EditTab => (
                    "Workspace",
                    "pencil",
                    "rename title name tab color appearance label",
                ),
                Action::GrowPane => (
                    "Workspace",
                    "arrow.up.left.and.arrow.down.right",
                    "resize expand split pane larger",
                ),
                Action::ShrinkPane => (
                    "Workspace",
                    "arrow.down.right.and.arrow.up.left",
                    "resize reduce split pane smaller",
                ),
                Action::NewTab => ("Workspace", "plus.square", "create terminal session"),
                Action::OpenWorkspace => (
                    "Workspace",
                    "folder",
                    "open project load file tabs lyn-workspace",
                ),
                Action::SaveWorkspace => (
                    "Workspace",
                    "square.and.arrow.down",
                    "save project export file tabs lyn-workspace",
                ),
                Action::SplitRight => ("Workspace", "rectangle.split.2x1", "vertical pane beside"),
                Action::SplitBelow => (
                    "Workspace",
                    "rectangle.split.1x2",
                    "horizontal pane underneath down",
                ),
                Action::ClosePane => ("Workspace", "xmark.square", "close terminal session"),
                Action::History => (
                    "Tools",
                    "clock.arrow.circlepath",
                    "history recent output show hide journal",
                ),
                Action::Find => ("Tools", "magnifyingglass", "search text output history"),
                Action::ZoomPane => (
                    "Panes",
                    "arrow.up.left.and.arrow.down.right",
                    "maximize zoom fullscreen restore pane",
                ),
                Action::GitPane => (
                    "Tools",
                    "arrow.triangle.branch",
                    "git gitglance repository branch status changes commit push pull fetch",
                ),
                Action::FocusPane(Direction::Left) => {
                    ("Navigation", "arrow.left", "move switch left pane")
                }
                Action::FocusPane(Direction::Right) => {
                    ("Navigation", "arrow.right", "move switch right pane")
                }
                Action::FocusPane(Direction::Up) => {
                    ("Navigation", "arrow.up", "move switch up top pane")
                }
                Action::FocusPane(Direction::Down) => {
                    ("Navigation", "arrow.down", "move switch down bottom pane")
                }
                Action::NextTab => (
                    "Navigation",
                    "arrow.right.to.line",
                    "move switch forward tab",
                ),
                Action::PreviousTab => ("Navigation", "arrow.left.to.line", "move switch back tab"),
                Action::Clear => ("Tools", "eraser", "clean reset screen output"),
                Action::ZoomIn => (
                    "Appearance",
                    "textformat.size.larger",
                    "font zoom bigger increase",
                ),
                Action::ZoomOut => (
                    "Appearance",
                    "textformat.size.smaller",
                    "font zoom smaller decrease",
                ),
                Action::ResetZoom => ("Appearance", "textformat.size", "font zoom default reset"),
                Action::Preferences => (
                    "Lyn",
                    "gearshape",
                    "preferences configuration appearance shell keyboard light dark",
                ),
                // Menu bar only; not listed in the palette.
                Action::Copy | Action::Paste | Action::Quit | Action::Palette => {
                    ("Lyn", "command", "")
                }
            };
            serde_json::json!({"id":id, "title":title, "shortcut":shortcut,
            "category":category, "symbol":symbol, "keywords":keywords})
        })
        .collect();
    serde_json::to_string(&commands)
}

#[derive(Default)]
struct Search {
    open: bool,
    query: String,
    last_query: String,
    matches: Vec<(Point, Point)>,
    selected: usize,
    focus: bool,
    pane_id: u64,
    epoch: u64,
    generation: u64,
    pending: bool,
    refresh_after: Option<std::time::Instant>,
}
pub struct LynApp {
    settings: Settings,
    workspace: Option<crate::workspace::Store>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    last_header_tab: Option<u64>,
    /// The tab being dragged along the track, and where in it the pointer grabbed it.
    tab_drag: Option<(u64, f32)>,
    /// Real program icons by program name, looked up once each.
    icons: HashMap<String, Option<(egui::TextureHandle, egui::Color32)>>,
    /// Each tab's icon stack as drawn, so cards can move between places.
    stacks: HashMap<u64, Stack>,
    palette: bool,
    tab_editor: bool,
    history_filter: String,
    search: Search,
    search_worker: lyn::search::SearchWorker,
    error: Option<String>,
    confirm_quit: bool,
    pending_paste: Option<String>,
    ime: String,
    startup: std::time::Instant,
    terminal_events: Vec<egui::Event>,
    input_modifiers: egui::Modifiers,
    journal_cache: std::sync::Arc<Vec<lyn::session::CommandRecord>>,
    journal_generation: (u64, u64),
    output_preview: Option<(String, String, bool)>,
    menu_installed: bool,
    /// The Dock icon already bounced for a bell since Lyn lost focus.
    bell_bounced: bool,
    /// The appearance last handed to egui and AppKit.
    applied_appearance: Option<lyn::settings::Appearance>,
}
impl LynApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cwd: Option<PathBuf>) -> Self {
        theme::install(&cc.egui_ctx);
        let (settings, error) = match Settings::load() {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(e)),
        };
        let mut app = Self {
            settings,
            workspace: None,
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            last_header_tab: None,
            tab_drag: None,
            icons: HashMap::new(),
            stacks: HashMap::new(),
            palette: false,
            tab_editor: false,
            history_filter: String::new(),
            search: Search::default(),
            search_worker: lyn::search::SearchWorker::new(cc.egui_ctx.clone()),
            error,
            confirm_quit: false,
            pending_paste: None,
            ime: String::new(),
            startup: std::time::Instant::now(),
            terminal_events: Vec::new(),
            input_modifiers: egui::Modifiers::NONE,
            journal_cache: Default::default(),
            journal_generation: (0, 0),
            output_preview: None,
            menu_installed: false,
            bell_bounced: false,
            applied_appearance: None,
        };
        crate::documents::set_context(&cc.egui_ctx);
        // Launched to open workspace files: they are the window, not the last session.
        for path in crate::documents::take_opened() {
            app.open_workspace_file(&cc.egui_ctx, &path);
        }
        // An explicit directory is an isolated invocation (also used by benchmarks).
        if cwd.is_none() {
            let path = std::env::var_os("LYN_WORKSPACE_PATH")
                .map(PathBuf::from)
                .unwrap_or_else(|| Settings::directory().join("workspace.json"));
            match crate::workspace::Workspace::load(&path) {
                Ok(saved) => {
                    let restored = !app.tabs.is_empty()
                        || saved
                            .as_ref()
                            .is_none_or(|saved| app.restore_workspace(&cc.egui_ctx, saved));
                    if restored {
                        app.workspace = Some(crate::workspace::Store::new(path, saved));
                    }
                }
                Err(error) => app.error = Some(error),
            }
        }
        if app.tabs.is_empty() {
            app.new_tab(&cc.egui_ctx, cwd);
        }
        app
    }
    /// Opens a project workspace file's tabs after the ones already here and shows the
    /// first. If its tabs are open already, shows them instead of adding them again.
    fn open_workspace_file(&mut self, ctx: &egui::Context, path: &Path) {
        use crate::workspace_file::{self, EXTENSION};
        let name = workspace_file::file_name(path);
        if path.extension().is_none_or(|e| e != EXTENSION) {
            self.error = Some(format!("Lyn opens .{EXTENSION} files; {name} isn't one."));
            return;
        }
        let origin = workspace_file::identity(path);
        if let Some(index) = self
            .tabs
            .iter()
            .position(|t| t.origin.as_ref() == Some(&origin))
        {
            self.active = index;
            return;
        }
        let project = match workspace_file::read(path) {
            Ok(project) => project,
            Err(error) => {
                self.error = Some(error);
                return;
            }
        };
        let home = workspace_file::home();
        let first = self.tabs.len();
        for tab in project {
            let (mut layout, folders) = tab.tree.assign(&mut self.next_id);
            let mut panes = Vec::new();
            for (id, folder) in folders {
                let cwd = crate::workspace::restored_directory(&folder.to_string_lossy(), &home);
                if cwd != folder {
                    self.error = Some(format!(
                        "The folder {} is unavailable; its pane opened in your home folder.",
                        short_path(&folder.to_string_lossy())
                    ));
                }
                match Session::spawn(&self.settings, &cwd, ctx.clone()) {
                    Ok(session) => panes.push(Pane {
                        id,
                        session,
                        view: Default::default(),
                        git_repo: None,
                        bell: false,
                    }),
                    Err(error) => {
                        self.error = Some(format!("Could not open a terminal: {error}"));
                        layout.remove(id);
                    }
                }
            }
            if panes.is_empty() {
                continue;
            }
            self.tabs.push(Tab {
                id: self.next_id,
                style: tab.style,
                pane_bounds: None,
                zoomed: None,
                shown: HashMap::new(),
                animation: None,
                panes,
                active: 0,
                layout,
                git_followed: String::new(),
                origin: Some(origin.clone()),
            });
            self.next_id += 1;
        }
        if self.tabs.len() > first {
            self.active = first;
        }
    }
    /// Writes the window's tabs to a project workspace file, which they then belong to.
    fn save_workspace_file(&mut self, path: &Path) {
        let mut path = path.to_owned();
        if path
            .extension()
            .is_none_or(|e| e != crate::workspace_file::EXTENSION)
        {
            path.as_mut_os_string()
                .push(format!(".{}", crate::workspace_file::EXTENSION));
        }
        match crate::workspace_file::write(&path, &self.workspace_snapshot()) {
            Ok(()) => {
                let origin = crate::workspace_file::identity(&path);
                for tab in &mut self.tabs {
                    tab.origin = Some(origin.clone());
                }
            }
            Err(error) => self.error = Some(error),
        }
    }
    fn restore_workspace(
        &mut self,
        ctx: &egui::Context,
        saved: &crate::workspace::Workspace,
    ) -> bool {
        let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into()));
        let active_tab = saved.tabs.get(saved.active).map(|t| t.id);
        let mut complete = true;
        for saved_tab in &saved.tabs {
            let focused = saved_tab.panes[saved_tab.active].id;
            let mut layout = saved_tab.layout.clone();
            let mut panes = Vec::new();
            for pane in &saved_tab.panes {
                let cwd = crate::workspace::restored_directory(&pane.cwd, &home);
                if cwd != std::path::Path::new(&pane.cwd) {
                    self.error = Some(format!(
                        "The folder {} is unavailable; its pane reopened in your home folder.",
                        pane.cwd
                    ));
                }
                match Session::spawn(&self.settings, &cwd, ctx.clone()) {
                    Ok(session) => panes.push(Pane {
                        id: pane.id,
                        session,
                        view: Default::default(),
                        git_repo: None,
                        bell: false,
                    }),
                    Err(error) => {
                        complete = false;
                        self.error = Some(format!(
                            "Could not restore a terminal: {error}. Your saved workspace has been kept."
                        ));
                        layout.remove(pane.id);
                    }
                }
            }
            if !panes.is_empty() {
                let active = panes.iter().position(|p| p.id == focused).unwrap_or(0);
                self.tabs.push(Tab {
                    id: saved_tab.id,
                    style: saved_tab.style.clone(),
                    pane_bounds: None,
                    zoomed: None,
                    shown: HashMap::new(),
                    animation: None,
                    panes,
                    active,
                    layout,
                    git_followed: String::new(),
                    origin: saved_tab.origin.as_ref().map(PathBuf::from),
                });
            }
        }
        self.active = self
            .tabs
            .iter()
            .position(|t| Some(t.id) == active_tab)
            .unwrap_or(0);
        self.next_id = saved
            .tabs
            .iter()
            .flat_map(|t| std::iter::once(t.id).chain(t.panes.iter().map(|p| p.id)))
            .max()
            .unwrap_or(0)
            + 1;
        complete
    }
    fn workspace_snapshot(&self) -> crate::workspace::Workspace {
        use crate::workspace::{SavedPane, SavedTab, Workspace};
        Workspace {
            version: 1,
            active: self.active,
            tabs: self
                .tabs
                .iter()
                .map(|t| {
                    // The git pane is a view, not a place: it isn't restored. A tab with
                    // nothing else keeps it as a shell in that repository.
                    let keep = |p: &&Pane| {
                        p.git_repo.is_none() || t.panes.iter().all(|p| p.git_repo.is_some())
                    };
                    let mut layout = t.layout.clone();
                    for p in t.panes.iter().filter(|p| !keep(p)) {
                        layout.remove(p.id);
                    }
                    let panes: Vec<SavedPane> = t
                        .panes
                        .iter()
                        .filter(keep)
                        .map(|p| SavedPane {
                            id: p.id,
                            cwd: p.session.metadata.lock().cwd.clone(),
                        })
                        .collect();
                    let focused = t.panes[t.active].id;
                    SavedTab {
                        id: t.id,
                        style: t.style.clone(),
                        active: panes.iter().position(|p| p.id == focused).unwrap_or(0),
                        layout,
                        panes,
                        origin: t.origin.as_ref().map(|o| o.to_string_lossy().into_owned()),
                    }
                })
                .collect(),
        }
    }
    fn save_workspace(&mut self) {
        if self.workspace.is_none() {
            return;
        }
        let snapshot = self.workspace_snapshot();
        if let Some(store) = &mut self.workspace {
            store.observe(snapshot);
            if let Some(error) = store.error() {
                self.error = Some(error);
            }
        }
    }
    fn active_pane(&self) -> Option<&Pane> {
        let t = self.tabs.get(self.active)?;
        t.panes.get(t.active)
    }
    fn cwd(&self) -> PathBuf {
        self.active_pane()
            .map(|p| PathBuf::from(&p.session.metadata.lock().cwd))
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()))
    }
    fn make_pane(&mut self, ctx: &egui::Context, cwd: PathBuf) -> Option<Pane> {
        match Session::spawn(&self.settings, &cwd, ctx.clone()) {
            Ok(session) => {
                let id = self.next_id;
                self.next_id += 1;
                Some(Pane {
                    id,
                    session,
                    view: Default::default(),
                    git_repo: None,
                    bell: false,
                })
            }
            Err(e) => {
                self.error = Some(e);
                None
            }
        }
    }
    fn new_tab(&mut self, ctx: &egui::Context, cwd: Option<PathBuf>) {
        if let Some(pane) = self.make_pane(ctx, cwd.unwrap_or_else(|| self.cwd())) {
            let id = pane.id;
            self.tabs.push(Tab {
                id,
                style: TabStyle::default(),
                pane_bounds: None,
                zoomed: None,
                shown: HashMap::new(),
                animation: None,
                panes: vec![pane],
                active: 0,
                layout: Layout::Pane(id),
                git_followed: String::new(),
                origin: None,
            });
            self.active = self.tabs.len() - 1;
        }
    }
    fn busy(&self) -> bool {
        self.active_pane().is_some_and(|p| {
            p.session
                .metadata
                .lock()
                .commands
                .back()
                .is_some_and(|c| c.duration.is_none())
                && !p.session.has_exited()
        })
    }
    fn close_tab(&mut self, index: usize, ctx: &egui::Context) {
        if index >= self.tabs.len() {
            return;
        }
        self.tabs.remove(index);
        if self.active > index {
            self.active -= 1;
        }
        self.active = self.active.min(self.tabs.len().saturating_sub(1));
        if self.tabs.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn close_pane(&mut self, ctx: &egui::Context) {
        if let Some(tab) = self.tabs.get(self.active) {
            self.remove_pane(self.active, tab.active, ctx);
        }
    }
    /// Removes a pane of any tab. Focus stays where it was, or moves to the removed
    /// pane's neighbor if it had focus.
    fn remove_pane(&mut self, t: usize, index: usize, ctx: &egui::Context) {
        let Some(tab) = self.tabs.get_mut(t) else {
            return;
        };
        let focused = tab.panes[tab.active].id;
        let removed = tab.panes.remove(index);
        if tab.zoomed == Some(removed.id) || tab.panes.len() < 2 {
            tab.zoomed = None;
        }
        tab.animate();
        tab.shown.remove(&removed.id);
        let neighbor = tab.layout.remove(removed.id);
        if tab.panes.is_empty() {
            self.tabs.remove(t);
            if self.active >= t {
                self.active = self.active.saturating_sub(1);
            }
        } else {
            let next = if focused == removed.id {
                neighbor
            } else {
                Some(focused)
            };
            tab.active = next
                .and_then(|id| tab.panes.iter().position(|p| p.id == id))
                .unwrap_or_else(|| tab.active.min(tab.panes.len() - 1));
        }
        if self.tabs.is_empty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
    fn spawn_git_session(&mut self, ctx: &egui::Context, repo: &Path) -> Option<Session> {
        Session::spawn_script(&self.settings, repo, ctx.clone(), GIT_PANE_SCRIPT)
            .map_err(|e| self.error = Some(format!("Could not open the git pane: {e}")))
            .ok()
    }
    /// ⌘G: gitglance for the focused pane's repository in a pane on the right, or closes it.
    fn toggle_git_pane(&mut self, ctx: &egui::Context) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        if let Some(i) = tab.panes.iter().position(|p| p.git_repo.is_some()) {
            self.remove_pane(self.active, i, ctx);
            return;
        }
        // The kernel's folder for the shell decides where git runs, not the one its output
        // claims: any printed escape sequence can set the reported folder (see `shell_cwd`).
        let shell = &tab.panes[tab.active].session;
        let followed = shell.metadata.lock().cwd.clone();
        // Fail closed: without the kernel's answer (the shell has exited, say) git doesn't run.
        let Some(cwd) = shell.shell_cwd() else {
            self.error = Some("Can't tell which folder this pane's shell is in.".into());
            return;
        };
        let Some(repo) = repo_root(&cwd) else {
            self.error = Some(format!(
                "{} isn't in a git repository.",
                short_path(&cwd.to_string_lossy())
            ));
            return;
        };
        if tab.panes.len() >= MAX_PANES {
            self.error = Some(format!(
                "Up to {MAX_PANES} panes per tab. Close one to open the git pane."
            ));
            return;
        }
        let Some(session) = self.spawn_git_session(ctx, &repo) else {
            return;
        };
        let id = self.next_id;
        self.next_id += 1;
        let tab = &mut self.tabs[self.active];
        tab.layout.split(tab.panes[tab.active].id, id, Axis::Right);
        tab.git_followed = followed;
        tab.panes.push(Pane {
            id,
            session,
            view: Default::default(),
            git_repo: Some(repo),
            bell: false,
        });
        tab.active = tab.panes.len() - 1;
    }
    /// Closes git panes whose gitglance quit, and points the active tab's git pane at the
    /// repository its focused shell has moved to.
    fn tend_git_panes(&mut self, ctx: &egui::Context) {
        for t in (0..self.tabs.len()).rev() {
            while let Some(i) = self.tabs.get(t).and_then(|tab| {
                tab.panes
                    .iter()
                    .position(|p| p.git_repo.is_some() && p.session.has_exited())
            }) {
                self.remove_pane(t, i, ctx);
            }
        }
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(git) = tab.panes.iter().position(|p| p.git_repo.is_some()) else {
            return;
        };
        let shell = &tab.panes[tab.active];
        if shell.git_repo.is_some() {
            return;
        }
        // The reported folder (an escape sequence) only says when to look again; where git
        // runs comes from the kernel, so printed output can't aim gitglance at a folder.
        let reported = shell.session.metadata.lock().cwd.clone();
        if reported == tab.git_followed {
            return;
        }
        let repo = shell.session.shell_cwd().and_then(|cwd| repo_root(&cwd));
        self.tabs[self.active].git_followed = reported;
        // Outside any repository the pane keeps showing the last one.
        if let Some(repo) = repo
            && tab_git_repo(&self.tabs[self.active], git) != Some(&repo)
            && let Some(session) = self.spawn_git_session(ctx, &repo)
        {
            let pane = &mut self.tabs[self.active].panes[git];
            pane.session = session;
            pane.view = Default::default();
            pane.git_repo = Some(repo);
        }
    }
    fn act(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::NewTab => self.new_tab(ctx, None),
            Action::EditTab => {
                if let Some(tab) = self.tabs.get(self.active) {
                    let automatic = folder(&tab.panes[tab.active].session.metadata.lock().cwd);
                    let data = serde_json::json!({
                        "id": tab.id, "name": tab.style.name.as_deref().unwrap_or(""),
                        "automaticName": automatic, "color": tab.style.color.map(|c| c as i32).unwrap_or(-1),
                        "colors": TAB_COLORS.iter().enumerate().map(|(id, (name, rgb))|
                            serde_json::json!({"id": id, "name": name, "rgb": rgb})).collect::<Vec<_>>()
                    });
                    self.tab_editor = true;
                    if let Err(error) =
                        crate::native_settings::show_tab_editor(&data.to_string(), ctx)
                    {
                        self.tab_editor = false;
                        self.error = Some(format!("Could not edit tab: {error}"));
                    }
                }
            }
            Action::ZoomPane => {
                if let Some(t) = self.tabs.get_mut(self.active)
                    && t.panes.len() > 1
                {
                    let id = t.panes[t.active].id;
                    t.animate();
                    t.zoomed = if t.zoomed == Some(id) { None } else { Some(id) };
                }
            }
            Action::SplitRight | Action::SplitBelow => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    t.zoomed = None;
                }
                if self
                    .tabs
                    .get(self.active)
                    .is_some_and(|t| t.panes.len() >= MAX_PANES)
                {
                    self.error = Some(format!(
                        "Up to {MAX_PANES} panes per tab. Open another tab with ⌘T."
                    ));
                    return;
                }
                if let Some(pane) = self.make_pane(ctx, self.cwd())
                    && let Some(tab) = self.tabs.get_mut(self.active)
                {
                    let axis = if matches!(action, Action::SplitBelow) {
                        Axis::Below
                    } else {
                        Axis::Right
                    };
                    let parent = tab.panes[tab.active].id;
                    tab.animate();
                    // The new pane grows out of the far edge of the pane it splits.
                    if let (Some((_, from)), Some(old)) =
                        (tab.animation.as_mut(), tab.shown.get(&parent))
                    {
                        let edge = match axis {
                            Axis::Right => {
                                egui::Rect::from_x_y_ranges(old.max.x..=old.max.x, old.y_range())
                            }
                            Axis::Below => {
                                egui::Rect::from_x_y_ranges(old.x_range(), old.max.y..=old.max.y)
                            }
                        };
                        from.insert(pane.id, edge);
                    }
                    tab.layout.split(parent, pane.id, axis);
                    tab.panes.push(pane);
                    tab.active = tab.panes.len() - 1;
                }
            }
            // Closing is a deliberate act, so it doesn't ask, even with a program running.
            Action::ClosePane => self.close_pane(ctx),
            Action::History => {
                self.settings.show_history = !self.settings.show_history;
                self.save();
            }
            Action::Find => {
                self.search.open = true;
                self.search.focus = true;
            }
            Action::GitPane => self.toggle_git_pane(ctx),
            Action::OpenWorkspace => {
                if let Err(error) = crate::documents::open_panel(&self.cwd()) {
                    self.error = Some(error);
                }
            }
            Action::SaveWorkspace => {
                // A project's workspace belongs at the top of its repository.
                let cwd = self.cwd();
                let cwd = repo_root(&cwd).unwrap_or(cwd);
                let name = cwd
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| "Workspace".into());
                let name = format!("{name}.{}", crate::workspace_file::EXTENSION);
                if let Err(error) = crate::documents::save_panel(&cwd, &name) {
                    self.error = Some(error);
                }
            }
            Action::Preferences => {
                if let Err(error) = crate::native_settings::show(&self.settings, ctx) {
                    self.error = Some(format!("Could not open Settings: {error}"));
                }
            }
            Action::GrowPane | Action::ShrinkPane => {
                if let Some(tab) = self.tabs.get_mut(self.active)
                    && let Some(bounds) = tab.pane_bounds
                {
                    let delta = if matches!(action, Action::GrowPane) {
                        40.0
                    } else {
                        -40.0
                    };
                    tab.animate();
                    tab.layout
                        .resize_focused(tab.panes[tab.active].id, delta, bounds, PANE_GAP);
                }
            }
            Action::ZoomIn => {
                self.settings.font_size = (self.settings.font_size + 1.0).min(28.0);
                self.save();
            }
            Action::ZoomOut => {
                self.settings.font_size = (self.settings.font_size - 1.0).max(10.0);
                self.save();
            }
            Action::ResetZoom => {
                self.settings.font_size = 14.0;
                self.save();
            }
            Action::Clear => self.clear_screen(),
            Action::NextTab => {
                if !self.tabs.is_empty() {
                    self.active = (self.active + 1) % self.tabs.len();
                }
            }
            Action::PreviousTab => {
                if !self.tabs.is_empty() {
                    self.active = (self.active + self.tabs.len() - 1) % self.tabs.len();
                }
            }
            Action::FocusPane(direction) => {
                if let Some(t) = self.tabs.get_mut(self.active)
                    && t.zoomed.is_none()
                    && let Some(id) = t.layout.neighbor(t.panes[t.active].id, direction)
                    && let Some(next) = t.panes.iter().position(|p| p.id == id)
                {
                    t.active = next;
                }
            }
            Action::Copy => {
                if let Some(p) = self.active_pane()
                    && let Some(text) = p.session.terminal.lock().selection_to_string()
                {
                    ctx.copy_text(text);
                }
            }
            // The text comes with the menu event; see `menu_events`.
            Action::Paste => {}
            // Goes through the window's close request, which asks first when a command runs.
            Action::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Action::Palette => {
                self.palette = true;
                let result = command_catalog()
                    .map_err(|error| error.to_string())
                    .and_then(|catalog| crate::native_settings::show_palette(&catalog, ctx));
                if let Err(error) = result {
                    self.palette = false;
                    self.error = Some(format!("Could not open Commands: {error}"));
                }
                return;
            }
        }
        ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
    }
    fn save(&mut self) {
        crate::native_settings::sync(&self.settings);
        if let Err(e) = self.settings.save() {
            self.error = Some(e);
        }
    }
    fn send(&mut self, bytes: Vec<u8>) {
        if let Some(p) = self.active_pane() {
            if let Err(e) = p.session.write(bytes) {
                self.error = Some(e);
            } else {
                p.session.scroll(Scroll::Bottom);
            }
        }
    }
    /// ⌘K clears the screen and scrollback. At the prompt the shell gets
    /// Ctrl-L to redraw its prompt and whatever you typed at the top. While a
    /// command runs, its current line stays. Full-screen programs such as vim
    /// own their screen, so they are left alone.
    fn clear_screen(&mut self) {
        let busy = self.busy();
        let Some(p) = self.active_pane() else {
            return;
        };
        {
            let mut term = p.session.terminal.lock();
            if term.mode().contains(TermMode::ALT_SCREEN) {
                return;
            }
            lyn::session::clear_screen_and_scrollback(&mut term, busy);
        }
        p.session.touch();
        if !busy {
            self.send(vec![12]);
        }
    }
    fn paste(&mut self, text: String) {
        let mode = self
            .active_pane()
            .map(|p| *p.session.terminal.lock().mode())
            .unwrap_or_default();
        if text.len() > 1_048_576 {
            self.error = Some("Paste exceeds 1 MiB. Use a file for larger input.".into());
        } else if text.contains(['\n', '\r']) && !mode.contains(TermMode::BRACKETED_PASTE) {
            self.pending_paste = Some(text);
        } else {
            self.send(input::paste_bytes(&text, mode));
        }
    }
    /// Files dragged from Finder (or anywhere) are typed into the active pane as
    /// escaped paths, like other terminals. TUIs such as Claude Code then pick
    /// the path up as an attachment.
    fn file_drop(&mut self, ctx: &egui::Context) {
        let (hovering, dropped) = ctx.input(|i| {
            (
                !i.raw.hovered_files.is_empty(),
                i.raw
                    .dropped_files
                    .iter()
                    .filter_map(|f| f.path.clone())
                    .collect::<Vec<_>>(),
            )
        });
        let blocked = self.palette
            || self.tab_editor
            || self.confirm_quit
            || self.pending_paste.is_some()
            || self.output_preview.is_some();
        if blocked {
            return;
        }
        if hovering && let Some(rect) = self.active_pane_rect() {
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("file_drop"),
            ));
            painter.rect_filled(rect, 0.0, theme::p().background.gamma_multiply(0.6));
            painter.rect_stroke(
                rect.shrink(6.0),
                6.0,
                egui::Stroke::new(1.5_f32, theme::p().accent),
                egui::StrokeKind::Inside,
            );
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Drop to insert path",
                FontId::proportional(15.0),
                theme::p().accent,
            );
        }
        if let Some(text) = input::dropped_paths_text(&dropped) {
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
            if let Some(p) = self.active_pane() {
                p.session.scroll(Scroll::Bottom);
            }
            self.paste(text);
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
    }
    fn active_pane_rect(&self) -> Option<egui::Rect> {
        let tab = self.tabs.get(self.active)?;
        let bounds = tab.pane_bounds?;
        let id = tab.panes.get(tab.active)?.id;
        tab.visible_panes(bounds)
            .into_iter()
            .find(|(pane, _)| *pane == id)
            .map(|(_, rect)| rect)
    }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.tab_editor {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            if let egui::Event::Key {
                key,
                physical_key,
                pressed: true,
                modifiers: m,
                ..
            } = event
            {
                if !m.mac_cmd {
                    continue;
                }
                if let Some(action) = Action::resize_shortcut(key, physical_key, m) {
                    self.act(action, ctx);
                    continue;
                }
                if let Some(action) = Action::tab_shortcut(key, m) {
                    self.act(action, ctx);
                    continue;
                }
                if let Some(direction) = Direction::shortcut(key, m) {
                    self.act(Action::FocusPane(direction), ctx);
                    continue;
                }
                let action = match key {
                    Key::T => Some(Action::NewTab),
                    Key::O if !m.shift && !m.alt && !m.ctrl => Some(Action::OpenWorkspace),
                    Key::S if m.shift && !m.alt && !m.ctrl => Some(Action::SaveWorkspace),
                    Key::R if m.shift && !m.alt && !m.ctrl => Some(Action::EditTab),
                    Key::D => Some(if m.shift {
                        Action::SplitBelow
                    } else {
                        Action::SplitRight
                    }),
                    Key::W => Some(Action::ClosePane),
                    Key::H if m.shift => Some(Action::History),
                    Key::F => Some(Action::Find),
                    Key::G if !m.shift && !m.alt && !m.ctrl => Some(Action::GitPane),
                    Key::Comma => Some(Action::Preferences),
                    Key::Plus | Key::Equals => Some(Action::ZoomIn),
                    Key::Minus => Some(Action::ZoomOut),
                    Key::Num0 => Some(Action::ResetZoom),
                    Key::K => Some(Action::Clear),
                    Key::Enter if m.shift && !m.alt && !m.ctrl => Some(Action::ZoomPane),
                    Key::P => Some(Action::Palette),
                    Key::Q if !m.shift && !m.alt && !m.ctrl => Some(Action::Quit),
                    Key::Num1
                    | Key::Num2
                    | Key::Num3
                    | Key::Num4
                    | Key::Num5
                    | Key::Num6
                    | Key::Num7
                    | Key::Num8
                    | Key::Num9 => {
                        if let Ok(n) = key.name().parse::<usize>()
                            && n <= self.tabs.len()
                        {
                            self.active = n - 1;
                        }
                        None
                    }
                    _ => None,
                };
                if let Some(action) = action {
                    self.act(action, ctx);
                }
            }
        }
    }
    fn terminal_input(&mut self, ctx: &egui::Context) {
        if self.palette
            || self.tab_editor
            || self.confirm_quit
            || self.pending_paste.is_some()
            || self.output_preview.is_some()
            || ctx.wants_keyboard_input()
        {
            return;
        }
        let Some(p) = self.active_pane() else {
            return;
        };
        let mode = *p.session.terminal.lock().mode();
        let events = std::mem::take(&mut self.terminal_events);
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    let m = self.input_modifiers;
                    if !m.mac_cmd
                        && !m.ctrl
                        && !(m.alt && self.settings.option_as_alt)
                        && self.ime.is_empty()
                    {
                        self.send(text.into_bytes());
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers: m,
                    ..
                } => {
                    if key == Key::Escape && self.search.open {
                        self.search.open = false;
                        continue;
                    }
                    if key == Key::Escape
                        && self.active_pane().is_some_and(|p| p.view.scroll_offset > 0)
                    {
                        if let Some(p) = self.active_pane() {
                            p.session.scroll(Scroll::Bottom);
                        }
                        continue;
                    }
                    if m.shift && matches!(key, Key::PageUp | Key::PageDown) {
                        if let Some(p) = self.active_pane() {
                            p.session.scroll(if key == Key::PageUp {
                                Scroll::PageUp
                            } else {
                                Scroll::PageDown
                            });
                        }
                        continue;
                    }
                    if let Some(bytes) = input::key_bytes(key, m, mode, self.settings.option_as_alt)
                    {
                        self.send(bytes);
                    }
                }
                egui::Event::Paste(text) => self.paste(text),
                egui::Event::Copy => {
                    if let Some(p) = self.active_pane()
                        && let Some(text) = p.session.terminal.lock().selection_to_string()
                    {
                        ctx.copy_text(text);
                    }
                }
                egui::Event::Ime(egui::ImeEvent::Preedit(text)) => self.ime = text,
                egui::Event::Ime(egui::ImeEvent::Commit(text)) => {
                    self.ime.clear();
                    self.send(text.into_bytes());
                }
                egui::Event::Ime(egui::ImeEvent::Disabled) => self.ime.clear(),
                egui::Event::WindowFocused(focused) if mode.contains(TermMode::FOCUS_IN_OUT) => {
                    self.send(if focused { b"\x1b[I" } else { b"\x1b[O" }.to_vec());
                }
                _ => {}
            }
        }
    }
    fn header(&mut self, ctx: &egui::Context) {
        let mut new_tab = false;
        let mut palette = false;
        let mut edit_tab = None;
        let mut move_tab = None;
        let mut close_tab = None;
        let mut focus_terminal = false;
        let active_tab = self.tabs.get(self.active).map(|tab| tab.id);
        let reveal_active = active_tab != self.last_header_tab;
        self.last_header_tab = active_tab;
        let shell = folder(&self.settings.shell);
        egui::TopBottomPanel::top("titlebar")
            .exact_height(TAB_HEIGHT + 2.0 * TRACK_PAD + 4.0)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().header)
                    .inner_margin(egui::Margin::symmetric(12, 2)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 26.0;
                ui.spacing_mut().button_padding.y = 5.0;
                ui.horizontal_centered(|ui| {
                    // Leave room for the native macOS window controls.
                    ui.add_space(72.0);
                    // The palette and new-tab buttons stay at the right edge.
                    let available = (ui.available_width() - 84.0).max(80.0);
                    // Tabs share the track equally, up to a comfortable width.
                    let count = self.tabs.len().max(1) as f32;
                    let tab_width = ((available - 2.0 * TRACK_PAD - (count - 1.0) * TAB_GAP)
                        / count)
                        .clamp(112.0, 200.0);
                    egui::Frame::new()
                        .fill(theme::p().raised)
                        .corner_radius(TAB_HEIGHT / 2.0 + TRACK_PAD)
                        .inner_margin(egui::Margin::same(TRACK_PAD as i8))
                        .show(ui, |ui| {
                            ui.spacing_mut().interact_size.y = TAB_HEIGHT;
                            egui::ScrollArea::horizontal()
                                .id_salt("header_tabs")
                                .max_width(available - 2.0 * TRACK_PAD)
                                .scroll_bar_visibility(
                                    egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                                )
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = TAB_GAP;
                                        let tabs = self.tabs.len();
                                        let mut previous_quiet = false;
                                        let mut slots = Vec::with_capacity(tabs);
                                        let mut dragging: Option<(usize, f32)> = None;
                                        for (i, tab) in self.tabs.iter().enumerate() {
                                            let pane = &tab.panes[tab.active];
                                            let program = pane_label(pane, &shell);
                                            // One card per pane, up to three: the focused
                                            // pane, then the panes after it in layout order,
                                            // wrapping round, as ⌘⌥→ would visit them.
                                            let order: Vec<u64> = tab
                                                .layout
                                                .panes(
                                                    egui::Rect::from_min_size(
                                                        egui::Pos2::ZERO,
                                                        Vec2::splat(1000.0),
                                                    ),
                                                    0.0,
                                                )
                                                .into_iter()
                                                .map(|(id, _)| id)
                                                .collect();
                                            let start = order
                                                .iter()
                                                .position(|id| *id == pane.id)
                                                .unwrap_or(0);
                                            // Every pane's card eases toward its place in
                                            // that order; only the front three show, and a
                                            // card fades as it moves past the third.
                                            let dt = ui.ctx().input(|i| i.stable_dt).min(0.1);
                                            let ease = 1.0 - (-dt * 11.0).exp();
                                            let selected = i == self.active;
                                            let stack = self.stacks.entry(tab.id).or_default();
                                            stack.depths.retain(|id, _| order.contains(id));
                                            let mut cards = Vec::with_capacity(4);
                                            let mut moving = false;
                                            for step in 0..order.len() {
                                                let id = order[(start + step) % order.len()];
                                                let target = step as f32;
                                                let depth =
                                                    stack.depths.entry(id).or_insert(target);
                                                *depth += (target - *depth) * ease;
                                                if (target - *depth).abs() < 0.003 {
                                                    *depth = target;
                                                } else {
                                                    moving = true;
                                                }
                                                let depth = *depth;
                                                if depth >= 3.0 {
                                                    continue;
                                                }
                                                if let Some(card) =
                                                    tab.panes.iter().find(|p| p.id == id)
                                                {
                                                    let label = pane_label(card, &shell);
                                                    cards.push(Card {
                                                        icon: icon_texture(
                                                            &mut self.icons,
                                                            ui.ctx(),
                                                            card,
                                                            &label,
                                                        ),
                                                        depth,
                                                        lift: -2.5
                                                            * (target - depth).abs().min(1.0),
                                                        alpha: (3.0 - depth).clamp(0.0, 1.0),
                                                    });
                                                }
                                            }
                                            if moving {
                                                ui.ctx().request_repaint();
                                            }
                                            let cwd = pane.session.metadata.lock().cwd.clone();
                                            let name =
                                                tab.style.name.as_deref().unwrap_or(&program.name);
                                            let panes = order.len().clamp(1, 3);
                                            let icon =
                                                TAB_ICON.x + TAB_ICON_STEP * (panes - 1) as f32;
                                            let mut label = egui::text::LayoutJob::default();
                                            label.wrap.max_width = (tab_width
                                                - TAB_PAD
                                                - icon
                                                - TAB_ICON_GAP
                                                - TAB_PAD)
                                                .max(0.0);
                                            label.wrap.max_rows = 1;
                                            label.wrap.break_anywhere = true;
                                            if let Some(color) = tab.style.dot() {
                                                label.append(
                                                    "●  ",
                                                    0.0,
                                                    egui::TextFormat {
                                                        font_id: FontId::proportional(10.0),
                                                        color,
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                            label.append(
                                                name,
                                                0.0,
                                                egui::TextFormat {
                                                    font_id: FontId::proportional(12.0),
                                                    color: if selected {
                                                        theme::p().text
                                                    } else {
                                                        theme::p().muted
                                                    },
                                                    ..Default::default()
                                                },
                                            );
                                            if tab.style.name.is_none()
                                                && !program.detail.is_empty()
                                            {
                                                // A tab has room for the folder, not the path.
                                                let detail = if program.detail.len() > 18 {
                                                    format!("…/{}", folder(&program.detail))
                                                } else {
                                                    program.detail.clone()
                                                };
                                                label.append(
                                                    &detail,
                                                    5.0,
                                                    egui::TextFormat {
                                                        font_id: FontId::proportional(12.0),
                                                        color: theme::p()
                                                            .muted
                                                            .gamma_multiply(0.75),
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                            let bell = tab.panes.iter().any(|p| p.bell);
                                            if bell {
                                                label.append(
                                                    "  ●",
                                                    0.0,
                                                    egui::TextFormat {
                                                        font_id: FontId::proportional(8.0),
                                                        color: theme::p().accent,
                                                        valign: egui::Align::Center,
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                            let response = ui
                                                .push_id(tab.id, |ui| {
                                                    let galley = ui.painter().layout_job(label);
                                                    let (slot, response) = ui.allocate_exact_size(
                                                        Vec2::new(tab_width, TAB_HEIGHT),
                                                        egui::Sense::click_and_drag(),
                                                    );
                                                    slots.push(slot);
                                                    if response.drag_started()
                                                        && let Some(pointer) =
                                                            response.interact_pointer_pos()
                                                    {
                                                        self.tab_drag =
                                                            Some((tab.id, pointer.x - slot.left()));
                                                        self.active = i;
                                                    }
                                                    // A dragged tab follows the pointer on a layer
                                                    // above the others; its slot stays empty.
                                                    let dragged = self
                                                        .tab_drag
                                                        .filter(|(id, _)| *id == tab.id)
                                                        .and_then(|(_, grab)| {
                                                            let pointer =
                                                                ui.ctx().pointer_latest_pos()?;
                                                            Some(pointer.x - grab)
                                                        });
                                                    let (rect, painter) = match dragged {
                                                        Some(left) => {
                                                            dragging =
                                                                Some((i, left + tab_width / 2.0));
                                                            (
                                                                egui::Rect::from_min_size(
                                                                    egui::pos2(left, slot.top()),
                                                                    slot.size(),
                                                                ),
                                                                ui.painter().clone().with_layer_id(
                                                                    egui::LayerId::new(
                                                                        egui::Order::Foreground,
                                                                        egui::Id::new("tab_drag"),
                                                                    ),
                                                                ),
                                                            )
                                                        }
                                                        None => (slot, ui.painter().clone()),
                                                    };
                                                    let quiet = !selected
                                                        && !response.hovered()
                                                        && dragged.is_none();
                                                    let fill = match (selected, response.hovered())
                                                    {
                                                        (true, false) => theme::p().tab_selected,
                                                        (true, true) => {
                                                            theme::p().tab_selected_hover
                                                        }
                                                        (false, true) => theme::p().tab_hover,
                                                        (false, false) => theme::p().raised,
                                                    };
                                                    painter.rect(
                                                        rect,
                                                        TAB_HEIGHT / 2.0,
                                                        fill,
                                                        egui::Stroke::new(
                                                            1.0_f32,
                                                            if selected {
                                                                theme::p().line
                                                            } else {
                                                                egui::Color32::TRANSPARENT
                                                            },
                                                        ),
                                                        egui::StrokeKind::Inside,
                                                    );
                                                    // A hairline between two resting tabs.
                                                    if quiet
                                                        && previous_quiet
                                                        && dragging.is_none_or(|(d, _)| d + 1 != i)
                                                    {
                                                        painter.vline(
                                                            rect.left() - TAB_GAP / 2.0,
                                                            rect.shrink(8.0).y_range(),
                                                            egui::Stroke::new(
                                                                1.0_f32,
                                                                theme::p().line,
                                                            ),
                                                        );
                                                    }
                                                    previous_quiet = quiet;
                                                    program_icon(
                                                        &painter,
                                                        rect.left_center()
                                                            + Vec2::new(TAB_PAD, 0.0),
                                                        &cards,
                                                        1.0,
                                                        1.0,
                                                        if selected {
                                                            theme::p().text
                                                        } else {
                                                            theme::p().muted
                                                        },
                                                        fill,
                                                    );
                                                    painter.galley(
                                                        egui::pos2(
                                                            rect.left()
                                                                + TAB_PAD
                                                                + icon
                                                                + TAB_ICON_GAP,
                                                            rect.center().y - galley.size().y / 2.0,
                                                        ),
                                                        galley,
                                                        theme::p().text,
                                                    );
                                                    response.widget_info(|| {
                                                        egui::WidgetInfo::selected(
                                                            egui::WidgetType::Button,
                                                            true,
                                                            selected,
                                                            name,
                                                        )
                                                    });
                                                    response
                                                })
                                                .inner
                                                .on_hover_cursor(if self.tab_drag.is_some() {
                                                    egui::CursorIcon::Grabbing
                                                } else {
                                                    egui::CursorIcon::PointingHand
                                                })
                                                .on_hover_text(format!(
                                                    "{name}\n{cwd}\n{}Double-click to rename · ⌘⇧R",
                                                    if bell {
                                                        "A program rang the bell\n"
                                                    } else {
                                                        ""
                                                    }
                                                ));
                                            if selected && reveal_active {
                                                response.scroll_to_me(Some(egui::Align::Center));
                                            }
                                            response.context_menu(|ui| {
                                                if ui.button("Rename Tab…    ⌘⇧R").clicked() {
                                                    edit_tab = Some(i);
                                                    ui.close();
                                                }
                                                if ui.button("Tab Color…").clicked() {
                                                    edit_tab = Some(i);
                                                    ui.close();
                                                }
                                                ui.separator();
                                                if ui
                                                    .add_enabled(
                                                        i > 0,
                                                        egui::Button::new("Move Tab Left"),
                                                    )
                                                    .clicked()
                                                {
                                                    move_tab = Some((i, i - 1));
                                                    ui.close();
                                                }
                                                if ui
                                                    .add_enabled(
                                                        i + 1 < tabs,
                                                        egui::Button::new("Move Tab Right"),
                                                    )
                                                    .clicked()
                                                {
                                                    move_tab = Some((i, i + 1));
                                                    ui.close();
                                                }
                                                ui.separator();
                                                if ui.button("Close Tab").clicked() {
                                                    close_tab = Some(i);
                                                    ui.close();
                                                }
                                            });
                                            if response.double_clicked() {
                                                edit_tab = Some(i);
                                            }
                                            if response.clicked() {
                                                self.active = i;
                                                focus_terminal = true;
                                            }
                                        }
                                        // The dragged tab takes the slot nearest its middle.
                                        if let Some((from, middle)) = dragging {
                                            let target = slots
                                                .iter()
                                                .enumerate()
                                                .min_by(|(_, a), (_, b)| {
                                                    (a.center().x - middle)
                                                        .abs()
                                                        .total_cmp(&(b.center().x - middle).abs())
                                                })
                                                .map_or(from, |(index, _)| index);
                                            if target != from {
                                                move_tab = Some((from, target));
                                            }
                                            ui.ctx().request_repaint();
                                        }
                                    });
                                });
                        });
                    // The empty rest of the bar acts as the title bar: drag it to move
                    // the window, double-click it to zoom like any Mac window.
                    let drag = ui.allocate_response(
                        Vec2::new((ui.available_width() - 68.0).max(0.0), 26.0),
                        egui::Sense::click_and_drag(),
                    );
                    if drag.double_clicked() {
                        crate::menu::title_bar_double_click();
                    } else if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    let (response, color) = header_icon_button(ui, "Commands");
                    ui.painter().text(
                        response.rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "⌘",
                        FontId::proportional(14.0),
                        color,
                    );
                    palette = response.on_hover_text("Commands · ⌘P").clicked();
                    let (response, color) = header_icon_button(ui, "New tab");
                    // A geometric plus stays optically centered regardless of font metrics.
                    let center = response.rect.center();
                    let stroke = egui::Stroke::new(1.5_f32, color);
                    ui.painter().line_segment(
                        [center - Vec2::new(4.0, 0.0), center + Vec2::new(4.0, 0.0)],
                        stroke,
                    );
                    ui.painter().line_segment(
                        [center - Vec2::new(0.0, 4.0), center + Vec2::new(0.0, 4.0)],
                        stroke,
                    );
                    new_tab = response.on_hover_text("New tab · ⌘T").clicked();
                });
            });
        if !ctx.input(|i| i.pointer.any_down()) {
            self.tab_drag = None;
        }
        if let Some((from, to)) = move_tab {
            let active = self.tabs.get(self.active).map(|t| t.id);
            let tab = self.tabs.remove(from);
            self.tabs.insert(to, tab);
            if let Some(index) = self.tabs.iter().position(|t| Some(t.id) == active) {
                self.active = index;
            }
        } else if let Some(index) = close_tab {
            self.close_tab(index, ctx);
        } else if let Some(index) = edit_tab {
            self.active = index;
            self.act(Action::EditTab, ctx);
        } else if palette {
            self.act(Action::Palette, ctx);
        } else if new_tab {
            self.act(Action::NewTab, ctx);
        } else if focus_terminal {
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
    }
    fn journal(&mut self, ctx: &egui::Context) {
        if !self.settings.show_history {
            return;
        }
        let (id, revision, integrated, cwd) = self
            .active_pane()
            .map(|p| {
                let m = p.session.metadata.lock();
                (p.id, m.revision, m.integrated, m.cwd.clone())
            })
            .unwrap_or_default();
        if self.journal_generation != (id, revision) {
            self.journal_cache = std::sync::Arc::new(
                self.active_pane()
                    .map(|p| p.session.metadata.lock().commands.iter().cloned().collect())
                    .unwrap_or_default(),
            );
            self.journal_generation = (id, revision);
        }
        let records = self.journal_cache.clone();
        let mut insert = None;
        let mut preview = None;
        egui::SidePanel::left("journal").resizable(true).default_width(248.0).width_range(210.0..=380.0)
            .frame(egui::Frame::new().fill(theme::p().panel).inner_margin(16)).show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Command journal").size(14.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(records.len().to_string()).small().color(theme::p().muted)); });
            });
            ui.add_space(3.0);
            ui.label(RichText::new("This session, at a glance.").size(11.0).color(theme::p().muted));
            ui.add_space(12.0);
            ui.add(egui::TextEdit::singleline(&mut self.history_filter).hint_text("Filter commands…").desired_width(f32::INFINITY));
            ui.add_space(14.0);
            let filter = self.history_filter.to_lowercase();
            let visible: Vec<_> = records.iter().rev().filter(|r| r.command.to_lowercase().contains(&filter)).collect();
            if records.is_empty() {
                ui.add_space(20.0);
                ui.label(RichText::new(if integrated { "Your next command starts here." } else { "Waiting for shell integration…" }).size(13.0));
                ui.add_space(8.0);
                ui.label(RichText::new(if integrated { "Run a command below. Its result and duration will appear here." } else { "The journal is available with zsh. Your terminal works with other shells too." }).color(theme::p().muted).size(12.0));
            } else if visible.is_empty() {
                ui.label(RichText::new("No matching commands.").color(theme::p().muted));
            } else {
                // Fixed-height virtual rows: only visible journal entries are laid out.
                egui::ScrollArea::vertical().id_salt("journal_records").auto_shrink([false, false])
                    .max_height((ui.available_height()-75.0).max(50.0))
                    .show_rows(ui, 112.0, visible.len(), |ui, range| {
                        for i in range {
                            let record = visible[i];
                            ui.push_id(i, |ui| {
                                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(),112.0),egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                    ui.spacing_mut().item_spacing.y=5.0;
                                    ui.horizontal(|ui| {
                                        let (mark,color)=match record.exit_code { Some(0)=>("✓",theme::p().green), Some(_)=>("×",theme::p().red), None=>("•",theme::p().accent) };
                                        ui.label(RichText::new(mark).color(color));
                                        ui.label(RichText::new(record.duration.map(duration).unwrap_or_else(||"Running".into())).small().color(theme::p().muted));
                                        if let Some(code)=record.exit_code.filter(|c|*c!=0) { ui.label(RichText::new(format!("exit {code}")).small().color(theme::p().red)); }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui| {
                                            if ui.small_button("↗").on_hover_text("Insert into prompt for editing").clicked() { insert=Some(record.command.clone()); }
                                            if ui.small_button("⧉").on_hover_text("Copy command").clicked() { ctx.copy_text(record.command.clone()); }
                                        });
                                    });
                                    let mut job=egui::text::LayoutJob::simple(record.command.clone(),FontId::monospace(11.0),theme::p().text,ui.available_width());
                                    job.wrap.max_rows=2;
                                    let galley=ui.fonts_mut(|f|f.layout_job(job));
                                    ui.add(egui::Label::new(galley)).on_hover_text(&record.command);
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Label::new(RichText::new(truncate(&folder(&record.cwd),15)).size(10.0).color(theme::p().muted)).truncate());
                                        if record.duration.is_some() && ui.add(egui::Button::new(RichText::new("View output").size(10.0).color(theme::p().accent)).frame(false)).clicked() {
                                            preview=Some((record.command.clone(),record.plain_output(),record.output_truncated));
                                        }
                                    });
                                    ui.add_space(4.0); ui.separator();
                                });
                            });
                        }
                    });
            }
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT),|ui| {
                ui.label(RichText::new("Kept in memory. Never uploaded.").size(10.0).color(theme::p().muted));
                ui.add(egui::Label::new(RichText::new(short_path(&cwd)).size(11.0).color(theme::p().muted)).truncate());
            });
        });
        if preview.is_some() {
            self.output_preview = preview;
        }
        if let Some(text) = insert {
            self.paste(text);
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
    }
    /// Shows an error the focused pane's shell reported, such as a failed resize.
    fn pane_errors(&mut self) {
        let Some(p) = self.active_pane() else {
            return;
        };
        let error = p.session.metadata.lock().error.clone();
        if error.is_some() {
            self.error = error;
        }
    }
    fn find(&mut self, ctx: &egui::Context) {
        if !self.search.open {
            return;
        }
        let mut navigate = 0;
        egui::TopBottomPanel::top("find")
            .frame(egui::Frame::new().fill(theme::p().raised).inner_margin(10))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Find");
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.search.query)
                            .hint_text("Search scrollback (case-sensitive)")
                            .desired_width(300.0),
                    );
                    if self.search.focus {
                        response.request_focus();
                        self.search.focus = false;
                    }
                    if ui.button("↑").clicked() {
                        navigate = -1;
                    }
                    if ui.button("↓").clicked()
                        || response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
                    {
                        navigate = 1;
                    }
                    ui.label(
                        RichText::new(if self.search.pending {
                            "Searching…".into()
                        } else if self.search.matches.is_empty() {
                            "No matches".into()
                        } else {
                            format!(
                                "{} / {}{}",
                                self.search.selected + 1,
                                self.search.matches.len(),
                                if self.search.matches.len() == 2000 {
                                    "+"
                                } else {
                                    ""
                                }
                            )
                        })
                        .small()
                        .color(theme::p().muted),
                    );
                    if ui.button("Done").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.search.open = false;
                        response.surrender_focus();
                    }
                });
            });
        if !self.search.open {
            self.search_worker.cancel();
            self.search.pending = false;
            self.search.pane_id = 0;
            self.search.refresh_after = None;
            return;
        }
        if let Some(result) = self.search_worker.poll()
            && result.epoch == self.search.epoch
            && result.pane == self.search.pane_id
        {
            self.search.pending = false;
            let current = self
                .active_pane()
                .map(|p| {
                    p.session
                        .generation
                        .load(std::sync::atomic::Ordering::Acquire)
                })
                .unwrap_or(0);
            if !result.changed && current == result.generation {
                self.search.matches = result.matches;
                self.search.selected = self
                    .search
                    .selected
                    .min(self.search.matches.len().saturating_sub(1));
                self.select_match();
                self.search.generation = self
                    .active_pane()
                    .map(|p| {
                        p.session
                            .generation
                            .load(std::sync::atomic::Ordering::Acquire)
                    })
                    .unwrap_or(0);
            } else {
                self.search.refresh_after =
                    Some(std::time::Instant::now() + Duration::from_millis(250));
            }
        }
        let (id, generation) = self
            .active_pane()
            .map(|p| {
                (
                    p.id,
                    p.session
                        .generation
                        .load(std::sync::atomic::Ordering::Acquire),
                )
            })
            .unwrap_or_default();
        let changed = self.search.query != self.search.last_query || id != self.search.pane_id;
        let due = self
            .search
            .refresh_after
            .is_some_and(|t| t <= std::time::Instant::now());
        if changed || due {
            if let Some(p) = self.active_pane() {
                self.search.epoch =
                    self.search_worker
                        .request(p.id, &p.session, self.search.query.clone());
                self.search.pending = true;
            }
            if changed {
                self.search.matches.clear();
                self.search.selected = 0;
            }
            self.search.last_query = self.search.query.clone();
            self.search.pane_id = id;
            self.search.generation = generation;
            self.search.refresh_after = None;
        } else if !self.search.pending
            && generation != self.search.generation
            && self.search.refresh_after.is_none()
        {
            self.search.refresh_after =
                Some(std::time::Instant::now() + Duration::from_millis(250));
        }
        if self.search.refresh_after.is_some() {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if navigate != 0 && !self.search.matches.is_empty() {
            let n = self.search.matches.len() as i32;
            self.search.selected = ((self.search.selected as i32 + n + navigate) % n) as usize;
            self.select_match();
            self.search.generation = self
                .active_pane()
                .map(|p| {
                    p.session
                        .generation
                        .load(std::sync::atomic::Ordering::Acquire)
                })
                .unwrap_or(0);
        }
    }
    fn select_match(&self) {
        if let (Some(p), Some(&(start, end))) = (
            self.active_pane(),
            self.search.matches.get(self.search.selected),
        ) {
            let mut t = p.session.terminal.lock();
            let mut s = Selection::new(SelectionType::Simple, start, Side::Left);
            s.update(end, Side::Right);
            t.selection = Some(s);
            t.scroll_to_point(start);
            drop(t);
            p.session.touch();
        }
    }
    /// Follows the Appearance setting and, for System, macOS. Runs before anything is
    /// painted, so a change repaints every pane in the new palette.
    fn appearance(&mut self, ctx: &egui::Context) {
        use lyn::settings::Appearance;
        let appearance = self.settings.appearance;
        if self.applied_appearance != Some(appearance) {
            self.applied_appearance = Some(appearance);
            ctx.set_theme(match appearance {
                Appearance::System => egui::ThemePreference::System,
                Appearance::Light => egui::ThemePreference::Light,
                Appearance::Dark => egui::ThemePreference::Dark,
            });
            crate::menu::set_appearance(appearance);
        }
        if theme::set_dark(ctx.theme() == egui::Theme::Dark) {
            ctx.request_repaint();
        }
    }
    /// Installs the menu bar after the first frame, then runs the items chosen in it.
    fn menu_events(&mut self, ctx: &egui::Context) {
        if !self.menu_installed && ctx.cumulative_frame_nr() > 0 {
            self.menu_installed = true;
            match crate::menu::install(ctx) {
                Ok(()) => crate::menu::set_appearance(self.settings.appearance),
                Err(error) => eprintln!("Lyn: the menu bar is unavailable: {error}"),
            }
        }
        for path in crate::documents::take_opened() {
            self.open_workspace_file(ctx, &path);
        }
        for path in crate::documents::take_saved() {
            self.save_workspace_file(&path);
        }
        for (action, text) in crate::menu::take_events() {
            match action {
                // A focused egui field (Find, the journal filter) takes the edit itself.
                Action::Copy if ctx.wants_keyboard_input() => {
                    ctx.input_mut(|i| i.events.push(egui::Event::Copy));
                }
                Action::Paste => {
                    if let Some(text) = text {
                        if ctx.wants_keyboard_input() {
                            ctx.input_mut(|i| i.events.push(egui::Event::Paste(text)));
                        } else {
                            self.paste(text);
                        }
                    }
                }
                action => self.act(action, ctx),
            }
        }
    }
    /// BEL from a program marks its pane and tab until you look at it, and bounces the
    /// Dock icon once per spell in the background, however often the bell rings.
    fn bells(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let active = self.active;
        let mut attention = false;
        for (t, tab) in self.tabs.iter_mut().enumerate() {
            let focused_pane = tab.active;
            for (i, pane) in tab.panes.iter_mut().enumerate() {
                let rang = std::mem::take(&mut pane.session.metadata.lock().bell);
                let seen = focused && t == active && i == focused_pane;
                if seen {
                    pane.bell = false;
                } else if rang {
                    pane.bell = true;
                }
                attention |= rang && !focused;
            }
        }
        if focused {
            self.bell_bounced = false;
        } else if attention && !self.bell_bounced {
            self.bell_bounced = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
    }
    fn overlays(&mut self, ctx: &egui::Context) {
        if self.confirm_quit {
            let answer = dialog(
                ctx,
                "quit",
                "Quit Lyn?",
                "A command is still running. Quitting ends every shell and the programs running in them.",
                None,
                "Keep working",
                "Quit",
            );
            if answer == Some(true) {
                self.tabs.clear();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if answer.is_some() {
                self.confirm_quit = false;
            }
        }
        if let Some(text) = self.pending_paste.clone() {
            let answer = dialog(
                ctx,
                "paste",
                "Paste several lines?",
                "This program hasn't turned on bracketed paste, so each line may run as soon as it arrives.",
                Some(&truncate(&text, 500)),
                "Cancel",
                "Paste",
            );
            if answer == Some(true) {
                let mode = self
                    .active_pane()
                    .map(|p| *p.session.terminal.lock().mode())
                    .unwrap_or_default();
                self.send(input::paste_bytes(&text, mode));
            }
            if answer.is_some() {
                self.pending_paste = None;
            }
        }
        if let Some((command, output, truncated)) = self.output_preview.clone() {
            let mut close = false;
            egui::Modal::new(egui::Id::new("command_output")).show(ctx, |ui| {
                ui.set_width(650.0);
                ui.heading("Command output");
                ui.add_space(8.0);
                ui.monospace(truncate(&command, 180));
                ui.separator();
                egui::ScrollArea::both().max_height(380.0).show(ui, |ui| {
                    if output.is_empty() {
                        ui.label(
                            RichText::new("This command produced no output.")
                                .color(theme::p().muted),
                        );
                    } else {
                        let mut text = output.as_str();
                        ui.add(
                            egui::TextEdit::multiline(&mut text)
                                .font(FontId::monospace(12.0))
                                .desired_width(f32::INFINITY)
                                .frame(false),
                        );
                    }
                });
                if truncated {
                    ui.label(
                        RichText::new("Showing the first 32 KiB of output.")
                            .small()
                            .color(theme::p().muted),
                    );
                }
                ui.horizontal(|ui| {
                    if ui.button("Copy output").clicked() {
                        ctx.copy_text(output.clone());
                    }
                    if ui.button("Done").clicked() {
                        close = true;
                    }
                });
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    close = true;
                }
            });
            if close {
                self.output_preview = None;
                ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
            }
        }
        if let Some(error) = self.error.clone() {
            egui::Window::new("Lyn needs your attention")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.set_max_width(440.0);
                    ui.label(error);
                    if ui.button("Dismiss").clicked() {
                        self.error = None;
                        for tab in &self.tabs {
                            for pane in &tab.panes {
                                pane.session.metadata.lock().error = None;
                            }
                        }
                    }
                });
        }
    }
}
impl eframe::App for LynApp {
    fn on_exit(&mut self) {
        self.save_workspace();
        if let Some(store) = &self.workspace {
            store.flush();
            if let Some(error) = store.error() {
                eprintln!("Lyn: {error}");
            }
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.terminal_events.clear();
        if !self.palette
            && !self.tab_editor
            && !self.confirm_quit
            && self.pending_paste.is_none()
            && self.output_preview.is_none()
            && !ctx.wants_keyboard_input()
        {
            self.input_modifiers = raw.modifiers;
            self.terminal_events = input::capture_terminal_events(&mut raw.events);
            // Dispatch before layout/painting instead of adding a whole GUI frame
            // to the input path. Response output can reach this frame's snapshot.
            self.terminal_input(ctx);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(event) = crate::native_settings::take_tab_edit() {
            self.tab_editor = false;
            if let Some(style) = event.style
                && let Some(tab) = self.tabs.iter_mut().find(|t| t.id == event.id)
            {
                tab.style = style;
            }
        }
        if let Some(settings) = crate::native_settings::take_update() {
            self.settings = settings;
        }
        if let Some(id) = crate::native_settings::take_palette_event() {
            self.palette = false;
            if id == -2 {
                self.error = Some("Could not read the command catalog.".into());
            } else if let Ok(index) = usize::try_from(id)
                && let Some((_, _, action)) = ACTIONS.get(index)
            {
                self.act(*action, ctx);
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.tabs.is_empty() {
            let busy = self.tabs.iter().flat_map(|t| &t.panes).any(|p| {
                p.session
                    .metadata
                    .lock()
                    .commands
                    .back()
                    .is_some_and(|c| c.duration.is_none())
                    && !p.session.has_exited()
            });
            if busy {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.confirm_quit = true;
            }
        }
        self.appearance(ctx);
        self.menu_events(ctx);
        self.tend_git_panes(ctx);
        self.bells(ctx);
        self.shortcuts(ctx);
        self.header(ctx);
        self.pane_errors();
        self.journal(ctx);
        self.find(ctx);
        let mut focus_terminal = false;
        let mut pane_action = None;
        let shell = folder(&self.settings.shell);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::p().background))
            .show(ctx, |ui| {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    // Panes are cards on the window chrome, with a gap between them.
                    let panes = tab.panes.len();
                    let rect = ui.available_rect_before_wrap();
                    ui.painter().rect_filled(rect, 0.0, theme::p().header);
                    let mut rect = rect.shrink2(Vec2::new(PANE_GAP, 0.0));
                    rect.max.y -= PANE_GAP;
                    tab.pane_bounds = Some(rect);
                    // Each pane's place in the layout, and where it is drawn on the way
                    // there while the layout animates.
                    let progress = tab.animation.as_ref().map(|(start, _)| {
                        (start.elapsed().as_secs_f32() / PANE_ANIMATION).min(1.0)
                    });
                    let ease = progress.map(|t| 1.0 - (1.0 - t).powi(3));
                    let mut placed: Vec<(u64, egui::Rect, egui::Rect)> = tab
                        .visible_panes(rect)
                        .into_iter()
                        .map(|(id, target)| {
                            let drawn = match (&tab.animation, ease) {
                                (Some((_, from)), Some(e)) => from.get(&id).map_or(target, |f| {
                                    egui::Rect::from_min_max(
                                        f.min.lerp(target.min, e),
                                        f.max.lerp(target.max, e),
                                    )
                                }),
                                _ => target,
                            };
                            (id, target, drawn)
                        })
                        .collect();
                    for (id, _, drawn) in &placed {
                        tab.shown.insert(*id, *drawn);
                    }
                    if progress.is_some_and(|t| t >= 1.0) {
                        tab.animation = None;
                    } else if progress.is_some() {
                        // The focused pane is drawn last, so a pane that zooms or
                        // restores slides over its neighbours rather than under them.
                        let focused = tab.panes.get(tab.active).map(|p| p.id);
                        placed.sort_by_key(|(id, _, _)| Some(*id) == focused);
                        ctx.request_repaint();
                    }
                    for (id, target, mut r) in placed {
                        let Some(i) = tab.panes.iter().position(|p| p.id == id) else {
                            continue;
                        };
                        let pane = &mut tab.panes[i];
                        let pointer_inside = ui.rect_contains_pointer(r);
                        let card = r;
                        // The card takes on the background the program paints.
                        let colors = PaneColors::on(pane.view.background);
                        ui.painter()
                            .rect_filled(card, PANE_RADIUS, colors.background);
                        let title = RectExt::top_strip(&mut r, PANE_TITLE);
                        // The terminal fills a square, so it stops short of the card's
                        // rounded bottom corners.
                        r.max.y -= PANE_RADIUS - 1.0;
                        let focused = tab.active == i;
                        let program = pane_label(pane, &shell);
                        let icon = icon_texture(&mut self.icons, ui.ctx(), pane, &program);
                        let ink = if focused { colors.text } else { colors.muted };
                        program_icon(
                            &ui.painter().with_clip_rect(card),
                            title.left_center() + Vec2::new(PANE_ICON_INSET, 0.0),
                            &[Card {
                                icon,
                                depth: 0.0,
                                lift: 0.0,
                                alpha: 1.0,
                            }],
                            1.0,
                            1.0,
                            ink,
                            colors.background,
                        );
                        // Split and close buttons, on the focused pane and the one under
                        // the pointer. In a narrow pane the ones that don't fit drop off,
                        // split right first, so close always stays.
                        let buttons = focused || pointer_inside;
                        let zoomed = tab.zoomed == Some(pane.id);
                        let mut button_list = pane_buttons(panes, zoomed);
                        let text_left = title.left() + PANE_ICON_INSET + TAB_ICON.x + 8.0;
                        let button_step = PANE_BUTTON + PANE_BUTTON_GAP;
                        if buttons {
                            let room = title.right() - PANE_BUTTON_INSET + PANE_BUTTON_GAP
                                - (text_left + 24.0);
                            button_list.truncate((room / button_step).floor().max(1.0) as usize);
                        } else {
                            button_list.clear();
                        }
                        let buttons_left = title.right() - PANE_BUTTON_INSET + PANE_BUTTON_GAP
                            - button_list.len() as f32 * button_step;
                        let text_right = if button_list.is_empty() {
                            title.right() - PANE_ICON_INSET
                        } else {
                            buttons_left - 6.0
                        };
                        // The name and folder end in an ellipsis where the room runs out,
                        // and nothing in the header draws outside its own pane.
                        let header = ui.painter().with_clip_rect(card);
                        let mut label = egui::text::LayoutJob::default();
                        label.wrap.max_width = (text_right - text_left).max(0.0);
                        label.wrap.max_rows = 1;
                        label.wrap.break_anywhere = true;
                        label.append(
                            &program.name,
                            0.0,
                            egui::TextFormat {
                                font_id: FontId::proportional(12.0),
                                color: ink,
                                ..Default::default()
                            },
                        );
                        if !program.detail.is_empty() {
                            label.append(
                                &program.detail,
                                5.0,
                                egui::TextFormat {
                                    font_id: FontId::proportional(12.0),
                                    color: colors.muted.gamma_multiply(0.75),
                                    ..Default::default()
                                },
                            );
                        }
                        let galley = header.layout_job(label);
                        let name = egui::Rect::from_min_size(
                            egui::pos2(text_left, title.center().y - galley.size().y / 2.0),
                            galley.size(),
                        );
                        header.galley(name.min, galley, ink);
                        if pane.bell && name.right() + 13.0 <= text_right {
                            header.circle_filled(
                                name.right_center() + Vec2::new(10.0, 0.0),
                                3.0,
                                theme::p().accent,
                            );
                        }
                        let mut click = title;
                        if !button_list.is_empty() {
                            click.max.x = buttons_left;
                        }
                        if ui
                            .interact(
                                click,
                                egui::Id::new(("pane_title", pane.id)),
                                egui::Sense::click(),
                            )
                            .clicked()
                        {
                            tab.active = i;
                            focus_terminal = true;
                        }
                        if buttons {
                            // The last button sits as far from the card's right edge as
                            // from its top, so its hover nests in the card's corner.
                            let mut x = title.right() - PANE_BUTTON_INSET + PANE_BUTTON_GAP;
                            for (action, tip) in button_list {
                                x -= PANE_BUTTON + PANE_BUTTON_GAP;
                                let rect = egui::Rect::from_min_size(
                                    egui::pos2(x, title.top() + PANE_BUTTON_INSET),
                                    Vec2::splat(PANE_BUTTON),
                                );
                                let response = ui
                                    .interact(
                                        rect,
                                        egui::Id::new(("pane_button", pane.id, tip)),
                                        egui::Sense::click(),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(tip);
                                response.widget_info(|| {
                                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip)
                                });
                                if zoomed && action == Action::ZoomPane {
                                    ui.painter().rect_filled(
                                        rect,
                                        PANE_BUTTON_RADIUS,
                                        theme::p().accent.gamma_multiply(0.15),
                                    );
                                } else if response.hovered() {
                                    ui.painter().rect_filled(
                                        rect,
                                        PANE_BUTTON_RADIUS,
                                        colors.hover,
                                    );
                                }
                                pane_button_icon(
                                    ui.painter(),
                                    rect.center(),
                                    action,
                                    zoomed,
                                    if zoomed && action == Action::ZoomPane {
                                        theme::p().accent
                                    } else if response.hovered() {
                                        colors.text
                                    } else {
                                        colors.button
                                    },
                                );
                                if response.clicked() {
                                    pane_action = Some((i, action));
                                }
                            }
                        }
                        // The terminal is laid out at its final size at once, so the
                        // shell is resized only once, and the moving card reveals it.
                        let mut settled = target;
                        settled.min.y += PANE_TITLE;
                        settled.max.y -= PANE_RADIUS - 1.0;
                        let terminal = egui::Rect::from_min_size(r.min, settled.size());
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(terminal).id_salt(pane.id),
                            |ui| {
                                ui.set_clip_rect(r.intersect(ui.clip_rect()));
                                if pane.view.show(
                                    ui,
                                    &mut pane.session,
                                    self.settings.font_size,
                                    tab.active == i,
                                ) {
                                    tab.active = i;
                                    focus_terminal = true;
                                }
                            },
                        );
                        // Wash out the panes without focus, so the one you type into
                        // stands out.
                        if !focused && panes > 1 && tab.zoomed.is_none() {
                            let [r, g, b, _] = colors.background.to_array();
                            ui.painter().rect_filled(
                                card,
                                PANE_RADIUS,
                                egui::Color32::from_rgba_unmultiplied(r, g, b, UNFOCUSED_WASH),
                            );
                        }
                        ui.painter().rect_stroke(
                            card,
                            PANE_RADIUS,
                            egui::Stroke::new(1.0_f32, colors.line),
                            egui::StrokeKind::Inside,
                        );
                    }
                    // Register divider handles last so their generous hit areas win
                    // over terminal selection at the edges of adjacent panes.
                    let dividers = if tab.zoomed.is_some() {
                        Vec::new()
                    } else {
                        tab.layout.dividers(rect, PANE_GAP)
                    };
                    for divider in dividers {
                        let handle = divider.rect.intersect(rect);
                        let response = ui
                            .interact(
                                handle,
                                egui::Id::new(("split_resize", tab.id, divider.id)),
                                egui::Sense::drag(),
                            )
                            .on_hover_cursor(if divider.axis == Axis::Right {
                                egui::CursorIcon::ResizeHorizontal
                            } else {
                                egui::CursorIcon::ResizeVertical
                            });
                        if response.dragged()
                            && let Some(pointer) = response.interact_pointer_pos()
                        {
                            let position = if divider.axis == Axis::Right {
                                pointer.x
                            } else {
                                pointer.y
                            };
                            tab.layout
                                .move_divider(divider.id, position, rect, PANE_GAP);
                            ctx.request_repaint();
                        }
                    }
                } else {
                    ui.centered_and_justified(|ui| {
                        if ui.button("Open a terminal").clicked() {
                            focus_terminal = true;
                        }
                    });
                }
            });
        if let Some((index, action)) = pane_action {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.active = index;
            }
            self.act(action, ctx);
            focus_terminal = !self.tabs.is_empty();
        }
        if focus_terminal {
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
            if self.tabs.is_empty() {
                self.new_tab(ctx, None);
            }
        }
        self.terminal_input(ctx);
        self.file_drop(ctx);
        self.overlays(ctx);
        if !self.ime.is_empty() {
            egui::Area::new(egui::Id::new("ime"))
                .fixed_pos(egui::pos2(300.0, 80.0))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.label(&self.ime);
                    });
                });
        }
        self.save_workspace();
        if self.startup.elapsed() < Duration::from_millis(150) {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        if std::env::var_os("LYN_PROFILE").is_some() {
            // Opt-in diagnostics; no timer and no disk writes in normal operation.
            let frames = ctx.cumulative_frame_nr();
            if frames.is_multiple_of(120) {
                eprintln!(
                    "Lyn frames={frames} uptime={:.2}s",
                    self.startup.elapsed().as_secs_f64()
                );
            }
        }
    }
}
struct RectExt;
impl RectExt {
    fn top_strip(rect: &mut egui::Rect, height: f32) -> egui::Rect {
        let mut strip = *rect;
        strip.max.y = strip.min.y + height;
        rect.min.y += height;
        strip
    }
}
fn duration(d: Duration) -> String {
    if d.as_secs_f32() < 1.0 {
        format!("{} ms", d.as_millis())
    } else if d.as_secs() < 60 {
        format!("{:.1} s", d.as_secs_f32())
    } else {
        format!("{}m {}s", d.as_secs() / 60, d.as_secs() % 60)
    }
}
fn folder(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.into())
}
fn short_path(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if path == home {
            return "~".into();
        }
        if let Some(rest) = path.strip_prefix(&(home + "/")) {
            return format!("~/{rest}");
        }
    }
    path.into()
}
fn truncate(text: &str, max: usize) -> String {
    let mut chars = text.chars();
    let s: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{s}…")
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_pane_script_explains_a_missing_gitglance_in_every_shell() {
        for shell in ["/bin/zsh", "/bin/bash", "/bin/sh"] {
            let out = std::process::Command::new(shell)
                .args(["-c", GIT_PANE_SCRIPT])
                .env("PATH", "/usr/bin:/bin")
                // Keep the user's startup files (which may add ~/.cargo/bin) out of it.
                .env("HOME", std::env::temp_dir())
                .env("ZDOTDIR", std::env::temp_dir())
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(
                text.contains("gitglance, which isn't installed")
                    && text.contains(
                        "\n    cargo install --git https://github.com/theill/gitglance\n"
                    )
                    && text.contains("Press Return to close."),
                "{shell}: {text:?} {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }

    #[test]
    fn program_skips_environment_and_wrappers_and_drops_the_path() {
        assert_eq!(program("claude --resume"), Some("claude"));
        assert_eq!(program("FOO=1 sudo /usr/bin/vim x.txt"), Some("vim"));
        assert_eq!(program("   "), None);
    }
    #[test]
    fn repo_root_is_the_nearest_folder_with_git() {
        let dir = std::env::temp_dir().join(format!("lyn-repo-root-{}", std::process::id()));
        let nested = dir.join("app/src/deep");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(dir.join("app/.git")).unwrap();
        assert_eq!(repo_root(&nested), Some(dir.join("app")));
        // A linked worktree has a .git file instead of a folder.
        std::fs::create_dir_all(dir.join("app/src/wt")).unwrap();
        std::fs::write(dir.join("app/src/wt/.git"), "gitdir: x").unwrap();
        assert_eq!(
            repo_root(&dir.join("app/src/wt")),
            Some(dir.join("app/src/wt"))
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn resizing_shortcuts_handle_option_symbols_and_do_not_capture_text_zoom() {
        let modifiers = egui::Modifiers {
            mac_cmd: true,
            command: true,
            alt: true,
            ..Default::default()
        };
        assert!(matches!(
            Action::resize_shortcut(Key::Plus, None, modifiers),
            Some(Action::GrowPane)
        ));
        assert!(matches!(
            Action::resize_shortcut(Key::Equals, None, modifiers),
            Some(Action::GrowPane)
        ));
        assert!(matches!(
            Action::resize_shortcut(Key::Minus, None, modifiers),
            Some(Action::ShrinkPane)
        ));
        assert!(matches!(
            Action::resize_shortcut(Key::Num0, Some(Key::Equals), modifiers),
            Some(Action::GrowPane)
        ));
        assert!(
            Action::resize_shortcut(
                Key::Plus,
                None,
                egui::Modifiers {
                    alt: false,
                    ..modifiers
                }
            )
            .is_none()
        );
        assert!(
            Action::resize_shortcut(
                Key::Minus,
                None,
                egui::Modifiers {
                    mac_cmd: false,
                    command: false,
                    ..modifiers
                }
            )
            .is_none()
        );
    }

    #[test]
    fn tab_switching_accepts_brackets_and_braces_with_command_shift() {
        let command_shift = egui::Modifiers {
            mac_cmd: true,
            command: true,
            shift: true,
            ..Default::default()
        };
        for key in [Key::OpenBracket, Key::OpenCurlyBracket] {
            assert!(matches!(
                Action::tab_shortcut(key, command_shift),
                Some(Action::PreviousTab)
            ));
        }
        for key in [Key::CloseBracket, Key::CloseCurlyBracket] {
            assert!(matches!(
                Action::tab_shortcut(key, command_shift),
                Some(Action::NextTab)
            ));
        }
        for key in [
            Key::OpenBracket,
            Key::CloseBracket,
            Key::OpenCurlyBracket,
            Key::CloseCurlyBracket,
        ] {
            for modifiers in [
                egui::Modifiers::NONE,
                egui::Modifiers {
                    mac_cmd: true,
                    command: true,
                    alt: true,
                    ..Default::default()
                },
                egui::Modifiers {
                    shift: true,
                    ..Default::default()
                },
                egui::Modifiers {
                    ctrl: true,
                    ..command_shift
                },
            ] {
                assert!(Action::tab_shortcut(key, modifiers).is_none());
            }
        }
        assert!(matches!(
            Action::tab_shortcut(
                Key::OpenCurlyBracket,
                egui::Modifiers {
                    alt: true,
                    ..command_shift
                }
            ),
            Some(Action::PreviousTab)
        ));
    }

    #[test]
    fn pane_shortcuts_require_command_option_or_explicit_right_alias() {
        let command_option = egui::Modifiers {
            mac_cmd: true,
            command: true,
            alt: true,
            ..Default::default()
        };
        let command_shift = egui::Modifiers {
            shift: true,
            alt: false,
            ..command_option
        };
        for (key, direction) in [
            (Key::ArrowLeft, Direction::Left),
            (Key::ArrowRight, Direction::Right),
            (Key::ArrowUp, Direction::Up),
            (Key::ArrowDown, Direction::Down),
        ] {
            assert_eq!(Direction::shortcut(key, command_option), Some(direction));
            assert_eq!(
                Direction::shortcut(key, command_shift),
                (key == Key::ArrowRight).then_some(Direction::Right)
            );
            for modifiers in [
                egui::Modifiers::NONE,
                egui::Modifiers {
                    mac_cmd: false,
                    command: false,
                    ..command_option
                },
                egui::Modifiers {
                    alt: false,
                    ..command_option
                },
                egui::Modifiers {
                    ctrl: true,
                    ..command_option
                },
                egui::Modifiers {
                    shift: true,
                    ..command_option
                },
            ] {
                assert_eq!(Direction::shortcut(key, modifiers), None);
            }
        }
        assert_eq!(Direction::shortcut(Key::D, command_option), None);
    }
}
