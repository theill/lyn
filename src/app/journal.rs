//! The command journal panel.

use super::*;
use lyn::i18n::{t, tf};

impl LynApp {
    pub(super) fn journal(&mut self, ctx: &egui::Context) {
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
        let mut tooltip: Option<(String, egui::Rect)> = None;
        egui::SidePanel::left("journal").resizable(true).default_width(248.0).width_range(210.0..=380.0)
            .frame(egui::Frame::new().fill(theme::p().panel).inner_margin(16)).show(ctx, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Command journal")).size(14.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(records.len().to_string()).small().color(theme::p().muted)); });
            });
            ui.add_space(3.0);
            ui.label(RichText::new(t("This session, at a glance.")).size(11.0).color(theme::p().muted));
            ui.add_space(12.0);
            ui.add(egui::TextEdit::singleline(&mut self.history_filter).hint_text(t("Filter commands…")).desired_width(f32::INFINITY));
            ui.add_space(14.0);
            let filter = self.history_filter.to_lowercase();
            let visible: Vec<_> = records.iter().rev().filter(|r| r.command.to_lowercase().contains(&filter)).collect();
            if records.is_empty() {
                ui.add_space(20.0);
                ui.label(RichText::new(if integrated { t("Your next command starts here.") } else { t("Waiting for shell integration…") }).size(13.0));
                ui.add_space(8.0);
                ui.label(RichText::new(if integrated { t("Run a command below. Its result and duration will appear here.") } else { t("The journal works with zsh and fish by themselves, and with bash once it sources lyn.bash (see the README).") }).color(theme::p().muted).size(12.0));
            } else if visible.is_empty() {
                ui.label(RichText::new(t("No matching commands.")).color(theme::p().muted));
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
                                        ui.label(RichText::new(record.duration.map(duration).unwrap_or_else(||t("Running").into())).small().color(theme::p().muted));
                                        if let Some(code)=record.exit_code.filter(|c|*c!=0) { ui.label(RichText::new(tf("exit {code}", &[("code", &code.to_string())])).small().color(theme::p().red)); }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui| {
                                            let insert_btn = ui.small_button("↗");
                                            insert_btn.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t("Insert into prompt for editing")));
                                            record_tooltip(&mut tooltip, &insert_btn, t("Insert into prompt for editing"));
                                            if insert_btn.clicked() { insert=Some(record.command.clone()); }
                                            let copy_btn = ui.small_button("⧉");
                                            copy_btn.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t("Copy command")));
                                            record_tooltip(&mut tooltip, &copy_btn, t("Copy command"));
                                            if copy_btn.clicked() { ctx.copy_text(record.command.clone()); }
                                        });
                                    });
                                    let mut job=egui::text::LayoutJob::simple(record.command.clone(),FontId::monospace(11.0),theme::p().text,ui.available_width());
                                    job.wrap.max_rows=2;
                                    let galley=ui.fonts_mut(|f|f.layout_job(job));
                                    let cmd_label = ui.add(egui::Label::new(galley));
                                    record_tooltip(&mut tooltip, &cmd_label, &record.command);
                                    ui.horizontal(|ui| {
                                        ui.add(egui::Label::new(RichText::new(truncate(&folder(&record.cwd),15)).size(10.0).color(theme::p().muted)).truncate());
                                        if record.duration.is_some() && ui.add(egui::Button::new(RichText::new(t("View output")).size(10.0).color(theme::p().accent)).frame(false)).clicked() {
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
                ui.label(RichText::new(t("Kept in memory. Never uploaded.")).size(10.0).color(theme::p().muted));
                ui.add(egui::Label::new(RichText::new(short_path(&cwd)).size(11.0).color(theme::p().muted)).truncate());
            });
        });
        if tooltip.is_some() {
            self.hovered_tooltip = tooltip;
        }
        if preview.is_some() {
            self.output_preview = preview;
        }
        if let Some(text) = insert {
            self.paste(text);
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
    }
}
