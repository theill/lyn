//! The active tab's panes: cards, headers, buttons, dividers and the layout animation.

use super::*;
use lyn::i18n::t;

impl LynApp {
    /// The panes of the active tab, as cards with headers, and the dividers between
    /// them. Returns whether a click asked for terminal focus, and a header button's
    /// action with the pane it belongs to.
    pub(super) fn panes(&mut self, ctx: &egui::Context) -> (bool, Option<(usize, Action)>) {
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
                        let icon = icon_texture(
                            &mut self.icons,
                            &mut self.project_icons,
                            ui.ctx(),
                            pane,
                            &program,
                        );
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
                                    &self.settings,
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
                        if ui.button(t("Open a terminal")).clicked() {
                            focus_terminal = true;
                        }
                    });
                }
            });
        (focus_terminal, pane_action)
    }
}
