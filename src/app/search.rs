//! Scrollback search.

use super::*;
use lyn::i18n::t;

#[derive(Default)]
pub(super) struct Search {
    pub(super) open: bool,
    pub(super) query: String,
    pub(super) last_query: String,
    pub(super) matches: Vec<(Point, Point)>,
    pub(super) selected: usize,
    pub(super) focus: bool,
    pub(super) pane_id: u64,
    pub(super) epoch: u64,
    pub(super) generation: u64,
    pub(super) pending: bool,
    pub(super) refresh_after: Option<std::time::Instant>,
}

impl LynApp {
    pub(super) fn find(&mut self, ctx: &egui::Context) {
        if !self.search.open {
            return;
        }
        let mut navigate = 0;
        egui::TopBottomPanel::top("find")
            .frame(egui::Frame::new().fill(theme::p().raised).inner_margin(10))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(t("Find"));
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.search.query)
                            .hint_text(t("Search scrollback (case-sensitive)"))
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
                            t("Searching…").into()
                        } else if self.search.matches.is_empty() {
                            t("No matches").into()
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
                    if ui.button(t("Done")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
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
    pub(super) fn select_match(&self) {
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
}
