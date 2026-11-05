//! Cancellable scrollback search. No full-history copy, no work on the UI thread.
use crate::session::{Listener, Session};
use alacritty_terminal::{
    Term,
    event::EventListener,
    grid::Dimensions,
    index::{Column, Line, Point},
    term::cell::Flags,
};
use parking_lot::Mutex;
use std::{
    collections::VecDeque,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
};
pub type Match = (Point, Point);
pub struct SearchResult {
    pub pane: u64,
    pub epoch: u64,
    pub generation: u64,
    pub matches: Vec<Match>,
    pub changed: bool,
}
struct Job {
    pane: u64,
    epoch: u64,
    query: String,
    terminal: Arc<Mutex<Term<Listener>>>,
    generation: Arc<AtomicU64>,
}
pub struct SearchWorker {
    pending: Arc<Mutex<Option<Job>>>,
    result: Arc<Mutex<Option<SearchResult>>>,
    wake: mpsc::SyncSender<()>,
    epoch: Arc<AtomicU64>,
}
impl SearchWorker {
    pub fn new(ctx: eframe::egui::Context) -> Self {
        let pending: Arc<Mutex<Option<Job>>> = Arc::default();
        let result: Arc<Mutex<Option<SearchResult>>> = Arc::default();
        let epoch = Arc::new(AtomicU64::new(0));
        let (wake, rx) = mpsc::sync_channel(1);
        let (p, r, e) = (pending.clone(), result.clone(), epoch.clone());
        thread::Builder::new()
            .name("lyn-search".into())
            .spawn(move || {
                while rx.recv().is_ok() {
                    let Some(job) = p.lock().take() else {
                        continue;
                    };
                    let generation = job.generation.load(Ordering::Acquire);
                    let found = scan(&job.terminal, &job.query, || {
                        e.load(Ordering::Relaxed) != job.epoch
                            || job.generation.load(Ordering::Acquire) != generation
                    });
                    if e.load(Ordering::Relaxed) != job.epoch {
                        continue;
                    }
                    *r.lock() = Some(SearchResult {
                        pane: job.pane,
                        epoch: job.epoch,
                        generation,
                        changed: found.is_none(),
                        matches: found.unwrap_or_default(),
                    });
                    ctx.request_repaint();
                }
            })
            .expect("cannot start search worker");
        Self {
            pending,
            result,
            wake,
            epoch,
        }
    }
    pub fn request(&self, pane: u64, session: &Session, query: String) -> u64 {
        let epoch = self.epoch.fetch_add(1, Ordering::Relaxed) + 1;
        *self.pending.lock() = Some(Job {
            pane,
            epoch,
            query,
            terminal: session.terminal.clone(),
            generation: session.generation.clone(),
        });
        let _ = self.wake.try_send(());
        epoch
    }
    pub fn poll(&self) -> Option<SearchResult> {
        self.result.lock().take()
    }
    pub fn cancel(&self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
        self.pending.lock().take();
    }
}
impl Drop for SearchWorker {
    fn drop(&mut self) {
        self.cancel();
    }
}
/// KMP keeps only the query-length point map, even on enormous soft-wrapped lines.
fn scan<T: EventListener>(
    terminal: &Mutex<Term<T>>,
    query: &str,
    cancel: impl Fn() -> bool,
) -> Option<Vec<Match>> {
    let pattern: Vec<char> = query.chars().take(4096).collect();
    if pattern.is_empty() {
        return Some(Vec::new());
    }
    let mut prefix = vec![0; pattern.len()];
    let mut n = 0;
    for i in 1..pattern.len() {
        while n > 0 && pattern[i] != pattern[n] {
            n = prefix[n - 1];
        }
        if pattern[i] == pattern[n] {
            n += 1;
        }
        prefix[i] = n;
    }
    let (top, bottom, cols) = {
        let t = terminal.lock();
        (t.topmost_line().0, t.bottommost_line().0, t.columns())
    };
    let mut matched = 0;
    let mut points = VecDeque::with_capacity(pattern.len());
    let mut results = VecDeque::new();
    for chunk in (top..=bottom).step_by(64) {
        if cancel() {
            return None;
        }
        {
            let t = terminal.lock();
            if t.columns() != cols || t.topmost_line().0 != top || t.bottommost_line().0 != bottom {
                return None;
            }
            for line in chunk..=(chunk + 63).min(bottom) {
                for col in 0..cols {
                    let point = Point::new(Line(line), Column(col));
                    let cell = &t.grid()[point];
                    if cell
                        .flags
                        .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                    {
                        continue;
                    }
                    for ch in std::iter::once(cell.c)
                        .chain(cell.zerowidth().unwrap_or_default().iter().copied())
                    {
                        points.push_back(point);
                        if points.len() > pattern.len() {
                            points.pop_front();
                        }
                        while matched > 0 && ch != pattern[matched] {
                            matched = prefix[matched - 1];
                        }
                        if ch == pattern[matched] {
                            matched += 1;
                        }
                        if matched == pattern.len() {
                            if results.len() == 2000 {
                                results.pop_front();
                            }
                            results.push_back((*points.front().unwrap(), point));
                            matched = prefix[matched - 1];
                        }
                    }
                }
                if !t.grid()[Point::new(Line(line), Column(cols - 1))]
                    .flags
                    .contains(Flags::WRAPLINE)
                {
                    matched = 0;
                    points.clear();
                }
            }
        }
        thread::yield_now();
    }
    if cancel() {
        None
    } else {
        Some(results.into_iter().rev().collect())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::Size;
    use alacritty_terminal::{event::VoidListener, vte::ansi};
    fn search(text: &str, query: &str) -> Vec<Match> {
        let mut t = Term::new(
            Default::default(),
            &Size {
                columns: 5,
                rows: 5,
            },
            VoidListener,
        );
        let mut p: ansi::Processor = Default::default();
        p.advance(&mut t, text.as_bytes());
        scan(&Mutex::new(t), query, || false).unwrap()
    }
    #[test]
    fn finds_across_soft_wraps() {
        let m = search("abcdefghij", "defg");
        assert_eq!(
            m[0],
            (
                Point::new(Line(0), Column(3)),
                Point::new(Line(1), Column(1))
            )
        );
    }
    #[test]
    fn does_not_join_hard_newlines() {
        assert!(search("abcde\r\nfghij", "defg").is_empty());
    }
    #[test]
    fn overlapping_matches_and_wide_characters() {
        assert_eq!(search("ababa", "aba").len(), 2);
        assert_eq!(search("界abc", "界a")[0].1.column, Column(2));
    }
    #[test]
    fn cancellation_is_observed() {
        let t = Mutex::new(Term::new(
            Default::default(),
            &Size {
                columns: 5,
                rows: 5,
            },
            VoidListener,
        ));
        assert!(scan(&t, "a", || true).is_none());
    }
}
