//! The active tab's panes: cards, headers, buttons, dividers and the layout animation.

use super::*;
use lyn::i18n::{t, tf};

impl LynApp {
    /// The panes of the active tab, as cards with headers, and the dividers between
    /// them. Returns whether a click asked for terminal focus, and a header button's
    /// command.
    pub(super) fn panes(&mut self, ctx: &egui::Context) -> (bool, Option<PaneCommand>) {
        let mut focus_terminal = false;
        let mut pane_action = None;
        let mut tooltip: Option<(String, egui::Rect)> = None;
        let shell = folder(&self.settings.shell);
        if let Some((_, at)) = self.copied_pane {
            if at.elapsed() >= Duration::from_millis(1200) {
                self.copied_pane = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::p().background))
            .show(ctx, |ui| {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    // Panes are cards on the window chrome, with a gap between them.
                    let panes = tab.panes.len();
                    let can_drag_panes = panes > 1 && tab.zoomed.is_none();
                    if !can_drag_panes
                        || ctx.input(|i| i.key_pressed(Key::Escape))
                        || self
                            .pane_drag
                            .is_some_and(|(id, _, _)| !tab.panes.iter().any(|p| p.id == id))
                    {
                        self.pane_drag = None;
                    }
                    let pointer_pos = ctx
                        .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()));
                    let pointer_down = ctx.input(|i| i.pointer.any_down());
                    if let Some((_, origin, active)) = &mut self.pane_drag
                        && pointer_down
                        && !*active
                        && pointer_pos.is_some_and(|p| p.distance(*origin) >= 6.0)
                    {
                        *active = true;
                    }
                    let active_drag_id = self
                        .pane_drag
                        .and_then(|(id, _, active)| active.then_some(id));
                    let tab_synced = tab.sync_input
                        && tab.zoomed.is_none()
                        && tab.syncable_panes().len() > 1;
                    let pane_names: Vec<(usize, String, bool)> = tab
                        .panes
                        .iter()
                        .enumerate()
                        .map(|(idx, p)| {
                            (
                                idx,
                                pane_label(p, &shell).name,
                                p.git_repo.is_none() && !p.session.has_exited(),
                            )
                        })
                        .collect();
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
                    for &(id, target, mut r) in &placed {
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
                        let pane_synced = tab_synced
                            && pane.git_repo.is_none()
                            && !pane.session.has_exited();
                        let other_targets: Vec<(usize, String)> = pane_names
                            .iter()
                            .filter(|&&(idx, _, ok)| idx != i && ok)
                            .map(|(idx, label, _)| (*idx, label.clone()))
                            .collect();
                        let can_send = pane.git_repo.is_none()
                            && !pane.session.has_exited()
                            && !other_targets.is_empty();
                        let just_copied = self
                            .copied_pane
                            .is_some_and(|(copied_id, _)| copied_id == pane.id);
                        let program = pane_label(pane, &shell);
                        let icon = icon_texture(
                            &mut self.icons,
                            &mut self.project_icons,
                            ui.ctx(),
                            pane,
                            &program,
                        );
                        let ink = if focused || pane_synced {
                            colors.text
                        } else {
                            colors.muted
                        };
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
                        let buttons = focused || pointer_inside || just_copied;
                        let zoomed = tab.zoomed == Some(pane.id);
                        let mut button_list = pane_buttons(panes, zoomed, can_send);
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
                        let mut title_response = ui.interact(
                            click,
                            egui::Id::new(("pane_title", pane.id)),
                            if can_drag_panes {
                                egui::Sense::click_and_drag()
                            } else {
                                egui::Sense::click()
                            },
                        );
                        if can_drag_panes {
                            title_response = title_response.on_hover_cursor(
                                if active_drag_id == Some(pane.id) {
                                    egui::CursorIcon::Grabbing
                                } else {
                                    egui::CursorIcon::Grab
                                },
                            );
                            if title_response.drag_started()
                                && let Some(origin) = title_response.interact_pointer_pos()
                            {
                                self.pane_drag = Some((pane.id, origin, false));
                            }
                        }
                        if title_response.clicked() {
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
                                let send_tip = if action == Action::SendOutput {
                                    if other_targets.len() == 1 {
                                        Some(tf(
                                            "Send answer to {pane} · ⌘⇧E\n⇧-click: without prefix · ⌥-click: copy answer",
                                            &[("pane", &other_targets[0].1)],
                                        ))
                                    } else {
                                        Some(
                                            t("Send answer to another pane · ⌘⇧E\nClick to pick pane · ⌥-click: copy answer")
                                                .to_owned(),
                                        )
                                    }
                                } else {
                                    None
                                };
                                let hover_text = send_tip.as_deref().unwrap_or(tip);
                                let response = ui
                                    .interact(
                                        rect,
                                        egui::Id::new(("pane_button", pane.id, tip)),
                                        egui::Sense::click(),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                record_tooltip(&mut tooltip, &response, hover_text);
                                response.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::WidgetType::Button,
                                        true,
                                        hover_text,
                                    )
                                });
                                let highlighted = (zoomed && action == Action::ZoomPane)
                                    || (just_copied && action == Action::SendOutput);
                                if highlighted {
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
                                    just_copied && action == Action::SendOutput,
                                    if highlighted {
                                        theme::p().accent
                                    } else if response.hovered() {
                                        colors.text
                                    } else {
                                        colors.button
                                    },
                                );
                                if action == Action::SendOutput {
                                    let mods = ui.ctx().input(|input| input.modifiers);
                                    if response.secondary_clicked() {
                                        pane_action = Some(PaneCommand::ShowSendMenu { source: i });
                                    } else if response.clicked() {
                                        if mods.alt {
                                            pane_action = Some(PaneCommand::CopyOutput(i));
                                        } else if other_targets.len() == 1 {
                                            pane_action = Some(PaneCommand::SendTo {
                                                source: i,
                                                target: other_targets[0].0,
                                                with_prefix: !mods.shift,
                                            });
                                        } else {
                                            pane_action =
                                                Some(PaneCommand::ShowSendMenu { source: i });
                                        }
                                    }
                                } else if response.clicked() {
                                    pane_action = Some(PaneCommand::Action(i, action));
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
                                    &self.settings,
                                    tab.active == i,
                                ) {
                                    tab.active = i;
                                    focus_terminal = true;
                                }
                            },
                        );
                        // Wash out the panes without focus, so the one you type into
                        // stands out. Synced panes all receive input, so they stay clear.
                        let is_dragged = active_drag_id == Some(pane.id);
                        if is_dragged
                            || (!focused && !pane_synced && panes > 1 && tab.zoomed.is_none())
                        {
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
                            if pane_synced {
                                egui::Stroke::new(1.5_f32, theme::p().accent.gamma_multiply(0.75))
                            } else {
                                egui::Stroke::new(1.0_f32, colors.line)
                            },
                            egui::StrokeKind::Inside,
                        );
                    }
                    // Pane drag preview and drop handling.
                    if let Some((drag_id, _, active)) = self.pane_drag {
                        let outer_zone = pointer_pos.and_then(|ptr| {
                            outer_drop_zone(rect, ptr)
                                .filter(|&zone| !tab.layout.is_outer_edge(drag_id, zone))
                        });
                        if pointer_down {
                            if active {
                                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                                let fg = ctx.layer_painter(egui::LayerId::new(
                                    egui::Order::Foreground,
                                    egui::Id::new("pane_drag"),
                                ));
                                if let Some(ptr) = pointer_pos {
                                    let preview = if let Some(zone) = outer_zone {
                                        Some(outer_drop_preview_rect(rect, zone).shrink(3.0))
                                    } else if let Some(&(_, target_rect, _)) = placed
                                        .iter()
                                        .find(|&&(id, r, _)| id != drag_id && r.contains(ptr))
                                    {
                                        let zone = drop_zone(target_rect, ptr);
                                        Some(drop_preview_rect(target_rect, zone).shrink(3.0))
                                    } else {
                                        None
                                    };
                                    if let Some(preview) = preview {
                                        fg.rect_filled(
                                            preview,
                                            PANE_RADIUS,
                                            theme::p().accent.gamma_multiply(0.16),
                                        );
                                        fg.rect_stroke(
                                            preview,
                                            PANE_RADIUS,
                                            egui::Stroke::new(2.0_f32, theme::p().accent),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    if let Some((_, name, _)) = tab
                                        .panes
                                        .iter()
                                        .position(|p| p.id == drag_id)
                                        .and_then(|idx| pane_names.get(idx))
                                    {
                                        let galley = fg.layout_no_wrap(
                                            name.clone(),
                                            FontId::proportional(12.0),
                                            theme::p().text,
                                        );
                                        let pill_size = galley.size() + Vec2::new(18.0, 10.0);
                                        let pill = egui::Rect::from_min_size(
                                            ptr + Vec2::new(12.0, 12.0),
                                            pill_size,
                                        );
                                        fg.rect_filled(pill, 6.0, theme::p().raised);
                                        fg.rect_stroke(
                                            pill,
                                            6.0,
                                            egui::Stroke::new(1.0_f32, theme::p().line),
                                            egui::StrokeKind::Inside,
                                        );
                                        fg.galley(
                                            pill.min + Vec2::new(9.0, 5.0),
                                            galley,
                                            theme::p().text,
                                        );
                                    }
                                }
                                ctx.request_repaint();
                            }
                        } else {
                            self.pane_drag = None;
                            if active {
                                let moved = if let Some(zone) = outer_zone {
                                    tab.animate();
                                    tab.layout.dock_outer(drag_id, zone)
                                } else if let Some(ptr) = pointer_pos
                                    && let Some(&(target_id, target_rect, _)) = placed
                                        .iter()
                                        .find(|&&(id, r, _)| id != drag_id && r.contains(ptr))
                                {
                                    let zone = drop_zone(target_rect, ptr);
                                    tab.animate();
                                    tab.layout.move_pane(drag_id, target_id, zone)
                                } else {
                                    false
                                };
                                if moved {
                                    if let Some(idx) =
                                        tab.panes.iter().position(|p| p.id == drag_id)
                                    {
                                        tab.active = idx;
                                    }
                                    focus_terminal = true;
                                    ctx.request_repaint();
                                }
                            }
                        }
                    }
                    // Register divider handles last so their generous hit areas win
                    // over terminal selection at the edges of adjacent panes.
                    let dividers = if tab.zoomed.is_some() || active_drag_id.is_some() {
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
                        if ui.button(t("Open a terminal")).clicked() {
                            focus_terminal = true;
                        }
                    });
                }
            });
        if tooltip.is_some() {
            self.hovered_tooltip = tooltip;
        }
        (focus_terminal, pane_action)
    }
}
