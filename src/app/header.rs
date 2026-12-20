//! The title bar: the tab track, the palette and new-tab buttons.

use super::*;
use lyn::i18n::t;

/// Cubic ease-out progress for a tab unfolding into the track (0.0 → 1.0).
pub(super) fn tab_open_ease(elapsed_secs: f32) -> f32 {
    let t = (elapsed_secs / TAB_ANIMATION).clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Target base width and each tab's animated slot width for the current `opening`
/// fractions (`1.0` for settled tabs, `0.0..1.0` for a tab unfolding open).
/// When the track is full, existing tabs smoothly compress in lockstep with the new tab.
pub(super) fn tab_slot_widths(available: f32, opening: &[f32]) -> (f32, Vec<f32>) {
    let effective = opening.iter().sum::<f32>().max(1.0);
    let base = ((available - 2.0 * TRACK_PAD - (effective - 1.0).max(0.0) * TAB_GAP) / effective)
        .clamp(112.0, 200.0);
    let widths = opening.iter().map(|&open| (base * open).max(1.0)).collect();
    (base, widths)
}

impl LynApp {
    pub(super) fn header(&mut self, ctx: &egui::Context) {
        let mut new_tab = false;
        let mut palette = false;
        let mut toggle_sync = false;
        let mut edit_tab = None;
        let mut move_tab = None;
        let mut close_tab = None;
        let mut move_out = None;
        let mut focus_terminal = false;
        let mut tooltip: Option<(String, egui::Rect)> = None;
        let active_tab = self.tabs.get(self.active).map(|tab| tab.id);
        let reveal_active = active_tab != self.last_header_tab;
        self.last_header_tab = active_tab;
        let dragged_id = self.tab_drag.map(|(id, _)| id);
        let mut opening = Vec::with_capacity(self.tabs.len());
        let mut animating_tabs = false;
        for tab in &mut self.tabs {
            if dragged_id == Some(tab.id) {
                tab.opening = None;
            }
            match tab.opening {
                Some(start) => {
                    let elapsed = start.elapsed().as_secs_f32();
                    if elapsed >= TAB_ANIMATION {
                        tab.opening = None;
                        opening.push(1.0);
                    } else {
                        animating_tabs = true;
                        opening.push(tab_open_ease(elapsed));
                    }
                }
                None => opening.push(1.0),
            }
        }
        if animating_tabs {
            ctx.request_repaint();
        }
        let shell = folder(&self.settings.shell);
        let (can_sync, is_synced) = self.tabs.get(self.active).map_or((false, false), |tab| {
            let can = tab.syncable_panes().len() > 1;
            (can, can && tab.sync_input && tab.zoomed.is_none())
        });
        let right_controls = if can_sync {
            if is_synced { 148.0 } else { 114.0 }
        } else {
            84.0
        };
        let drag_reserve = right_controls - 16.0;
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
                    // The sync, palette and new-tab buttons stay at the right edge.
                    let available = (ui.available_width() - right_controls).max(80.0);
                    // Tabs share the track equally, up to a comfortable width; a new tab
                    // unfolds smoothly while existing tabs gently glide to make room.
                    let (tab_width, slot_widths) = tab_slot_widths(available, &opening);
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
                                            let open = opening[i];
                                            let slot_width = slot_widths[i];
                                            let content_alpha = if open < 1.0 {
                                                ((open - 0.12) / 0.88).clamp(0.0, 1.0)
                                            } else {
                                                1.0
                                            };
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
                                                            &mut self.project_icons,
                                                            ui.ctx(),
                                                            card,
                                                            &label,
                                                        ),
                                                        depth,
                                                        lift: -2.5
                                                            * (target - depth).abs().min(1.0),
                                                        alpha: (3.0 - depth).clamp(0.0, 1.0)
                                                            * content_alpha,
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
                                                        color: color.gamma_multiply(content_alpha),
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
                                                    }
                                                    .gamma_multiply(content_alpha),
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
                                                            .gamma_multiply(0.75 * content_alpha),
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
                                                        color: theme::p()
                                                            .accent
                                                            .gamma_multiply(content_alpha),
                                                        valign: egui::Align::Center,
                                                        ..Default::default()
                                                    },
                                                );
                                            }
                                            let response = ui
                                                .push_id(tab.id, |ui| {
                                                    let galley = ui.painter().layout_job(label);
                                                    let (slot, response) = ui.allocate_exact_size(
                                                        Vec2::new(slot_width, TAB_HEIGHT),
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
                                                    let pill_alpha =
                                                        if open < 1.0 { open.sqrt() } else { 1.0 };
                                                    let drawn_fill = if open < 1.0 {
                                                        mix(theme::p().raised, fill, pill_alpha)
                                                    } else {
                                                        fill
                                                    };
                                                    let corner =
                                                        (TAB_HEIGHT / 2.0).min(rect.width() / 2.0);
                                                    painter.rect(
                                                        rect,
                                                        corner,
                                                        drawn_fill,
                                                        egui::Stroke::new(
                                                            1.0_f32,
                                                            if selected {
                                                                theme::p()
                                                                    .line
                                                                    .gamma_multiply(pill_alpha)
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
                                                    let content_painter = if open < 1.0 {
                                                        painter.with_clip_rect(rect)
                                                    } else {
                                                        painter.clone()
                                                    };
                                                    let slide_x = -6.0 * (1.0 - open);
                                                    let pop = 0.88 + 0.12 * open;
                                                    program_icon(
                                                        &content_painter,
                                                        rect.left_center()
                                                            + Vec2::new(TAB_PAD + slide_x, 0.0),
                                                        &cards,
                                                        1.0,
                                                        pop,
                                                        if selected {
                                                            theme::p().text
                                                        } else {
                                                            theme::p().muted
                                                        },
                                                        drawn_fill,
                                                    );
                                                    content_painter.galley(
                                                        egui::pos2(
                                                            rect.left()
                                                                + TAB_PAD
                                                                + slide_x
                                                                + icon
                                                                + TAB_ICON_GAP,
                                                            rect.center().y - galley.size().y / 2.0,
                                                        ),
                                                        galley,
                                                        theme::p()
                                                            .text
                                                            .gamma_multiply(content_alpha),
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
                                                });
                                            if response.hovered()
                                                && !response.is_pointer_button_down_on()
                                            {
                                                tooltip = Some((
                                                    format!(
                                                        "{name}\n{cwd}\n{}{}",
                                                        if bell {
                                                            format!(
                                                                "{}\n",
                                                                t("A program rang the bell")
                                                            )
                                                        } else {
                                                            String::new()
                                                        },
                                                        t("Double-click to rename · ⌘⇧R")
                                                    ),
                                                    response.rect,
                                                ));
                                            }
                                            if selected && (reveal_active || open < 1.0) {
                                                response.scroll_to_me(Some(egui::Align::Center));
                                            }
                                            response.context_menu(|ui| {
                                                if ui
                                                    .button(format!("{}    ⌘⇧R", t("Rename Tab…")))
                                                    .clicked()
                                                {
                                                    edit_tab = Some(i);
                                                    ui.close();
                                                }
                                                if ui.button(t("Tab Color…")).clicked() {
                                                    edit_tab = Some(i);
                                                    ui.close();
                                                }
                                                ui.separator();
                                                if ui
                                                    .add_enabled(
                                                        i > 0,
                                                        egui::Button::new(t("Move Tab Left")),
                                                    )
                                                    .clicked()
                                                {
                                                    move_tab = Some((i, i - 1));
                                                    ui.close();
                                                }
                                                if ui
                                                    .add_enabled(
                                                        i + 1 < tabs,
                                                        egui::Button::new(t("Move Tab Right")),
                                                    )
                                                    .clicked()
                                                {
                                                    move_tab = Some((i, i + 1));
                                                    ui.close();
                                                }
                                                ui.separator();
                                                if ui
                                                    .add_enabled(
                                                        tabs > 1,
                                                        egui::Button::new(t(
                                                            "Move Tab to New Window",
                                                        )),
                                                    )
                                                    .clicked()
                                                {
                                                    move_out = Some(i);
                                                    ui.close();
                                                }
                                                ui.separator();
                                                if ui.button(t("Close Tab")).clicked() {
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
                        Vec2::new((ui.available_width() - drag_reserve).max(0.0), 26.0),
                        egui::Sense::click_and_drag(),
                    );
                    if drag.double_clicked() {
                        crate::menu::title_bar_double_click();
                    } else if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if can_sync {
                        if is_synced {
                            let label = t("Synced");
                            let response = ui
                                .scope(|ui| {
                                    let widgets = &mut ui.visuals_mut().widgets;
                                    let fill = theme::p().accent.gamma_multiply(0.16);
                                    let hover = theme::p().accent.gamma_multiply(0.24);
                                    widgets.inactive.weak_bg_fill = fill;
                                    widgets.hovered.weak_bg_fill = hover;
                                    widgets.active.weak_bg_fill = hover;
                                    for state in [
                                        &mut widgets.inactive,
                                        &mut widgets.hovered,
                                        &mut widgets.active,
                                    ] {
                                        state.bg_stroke = egui::Stroke::new(
                                            1.0_f32,
                                            theme::p().accent.gamma_multiply(0.45),
                                        );
                                        state.expansion = 0.0;
                                    }
                                    ui.add_sized(
                                        [66.0, 26.0],
                                        egui::Button::new(
                                            RichText::new(format!("● {label}"))
                                                .size(11.5)
                                                .color(theme::p().accent),
                                        )
                                        .corner_radius(13.0),
                                    )
                                })
                                .inner
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            record_tooltip(
                                &mut tooltip,
                                &response,
                                t("Synced input is on · Click or ⌘⇧I to stop"),
                            );
                            toggle_sync = response.clicked();
                        } else {
                            let (response, color) = header_icon_button(ui, t("Sync panes"));
                            sync_panes_icon(ui.painter(), response.rect.center(), color);
                            record_tooltip(&mut tooltip, &response, t("Sync panes · ⌘⇧I"));
                            toggle_sync = response.clicked();
                        }
                    }
                    let (response, color) = header_icon_button(ui, t("Commands"));
                    ui.painter().text(
                        response.rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "⌘",
                        FontId::proportional(14.0),
                        color,
                    );
                    record_tooltip(&mut tooltip, &response, t("Commands · ⌘P"));
                    palette = response.clicked();
                    let (response, color) = header_icon_button(ui, t("New tab"));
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
                    record_tooltip(&mut tooltip, &response, t("New tab · ⌘T"));
                    new_tab = response.clicked();
                });
            });
        if tooltip.is_some() {
            self.hovered_tooltip = tooltip;
        }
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
        } else if let Some(index) = move_out.filter(|&i| i < self.tabs.len()) {
            // The tab and its running shells move as they are.
            let tab = self.tabs.remove(index);
            if self.active >= self.tabs.len() || self.active > index {
                self.active = self.active.saturating_sub(1);
            }
            self.new_window(ctx, Some(tab));
        } else if let Some(index) = close_tab {
            self.close_tab(index, ctx);
        } else if let Some(index) = edit_tab {
            self.active = index;
            self.act(Action::EditTab, ctx);
        } else if toggle_sync {
            self.act(Action::SyncPanes, ctx);
        } else if palette {
            self.act(Action::Palette, ctx);
        } else if new_tab {
            self.act(Action::NewTab, ctx);
        } else if focus_terminal {
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
    }
}
