//! More windows. Each extra window has its own tabs and is drawn with the same code as
//! the first: its tabs and their drawing state are swapped into `LynApp` while it is
//! drawn or while a command runs in it, and swapped back out afterwards.

use super::*;

#[derive(Default)]
pub(super) struct WindowState {
    pub(super) tabs: Vec<Tab>,
    pub(super) active: usize,
    pub(super) last_header_tab: Option<u64>,
    pub(super) tab_drag: Option<(u64, f32)>,
    pub(super) stacks: HashMap<u64, Stack>,
}

pub(super) struct Window {
    pub(super) number: u64,
    pub(super) state: WindowState,
}

impl LynApp {
    /// Exchanges the window state in `self` with `state`.
    pub(super) fn swap_window(&mut self, state: &mut WindowState) {
        std::mem::swap(&mut self.tabs, &mut state.tabs);
        std::mem::swap(&mut self.active, &mut state.active);
        std::mem::swap(&mut self.last_header_tab, &mut state.last_header_tab);
        std::mem::swap(&mut self.tab_drag, &mut state.tab_drag);
        std::mem::swap(&mut self.stacks, &mut state.stacks);
    }

    /// Opens a window with `tab` in it, or a fresh tab in the current folder.
    pub(super) fn new_window(&mut self, ctx: &egui::Context, tab: Option<Tab>) {
        let cwd = self.cwd();
        let mut state = WindowState::default();
        self.swap_window(&mut state);
        match tab {
            Some(tab) => self.tabs.push(tab),
            None => self.new_tab(ctx, Some(cwd)),
        }
        self.swap_window(&mut state);
        if state.tabs.is_empty() {
            return;
        }
        let number = self.next_window;
        self.next_window += 1;
        self.focused_window = Some(number);
        self.windows.push(Window { number, state });
    }

    /// Runs `action` in the window that has focus.
    pub(super) fn act_in_focused(&mut self, action: Action, ctx: &egui::Context) {
        let Some(index) = self
            .focused_window
            .and_then(|n| self.windows.iter().position(|w| w.number == n))
        else {
            self.act(action, ctx);
            return;
        };
        let mut window = self.windows.remove(index);
        self.swap_window(&mut window.state);
        self.act(action, ctx);
        self.swap_window(&mut window.state);
        if !window.state.tabs.is_empty() {
            self.windows.insert(index.min(self.windows.len()), window);
        } else {
            self.focused_window = None;
        }
    }

    /// Draws every extra window; one whose last tab closed, or whose close button was
    /// clicked, goes away with its shells.
    pub(super) fn draw_windows(&mut self, ctx: &egui::Context) {
        let mut windows = std::mem::take(&mut self.windows);
        windows.retain_mut(|window| {
            let mut keep = true;
            let id = egui::ViewportId::from_hash_of(("lyn-window", window.number));
            ctx.show_viewport_immediate(id, window_builder(), |ctx, _| {
                if ctx.input(|i| i.viewport().close_requested()) {
                    keep = false;
                    return;
                }
                self.swap_window(&mut window.state);
                self.window_frame(ctx, window.number);
                self.swap_window(&mut window.state);
            });
            if !keep && self.focused_window == Some(window.number) {
                self.focused_window = None;
            }
            keep && !window.state.tabs.is_empty()
        });
        // Windows opened while drawing (a tab moved out of an extra window).
        windows.append(&mut self.windows);
        self.windows = windows;
    }

    /// One frame of an extra window, with its state swapped in.
    fn window_frame(&mut self, ctx: &egui::Context, number: u64) {
        if ctx.input(|i| i.viewport().focused == Some(true)) {
            self.focused_window = Some(number);
        }
        let mut events = ctx.input(|i| i.events.clone());
        self.terminal_events = input::capture_terminal_events(&mut events);
        self.input_modifiers = ctx.input(|i| i.modifiers);
        self.bells(ctx);
        self.shortcuts(ctx);
        self.header(ctx);
        self.journal(ctx);
        self.find(ctx);
        let (mut focus_terminal, pane_action) = self.panes(ctx);
        if let Some((index, action)) = pane_action {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                tab.active = index;
            }
            self.act(action, ctx);
            focus_terminal = !self.tabs.is_empty();
        }
        if focus_terminal {
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
        self.terminal_input(ctx);
    }
}

/// Extra windows look like the first one.
pub(super) fn window_builder() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title("Lyn")
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([680.0, 400.0])
        .with_fullsize_content_view(true)
        .with_title_shown(false)
        .with_titlebar_shown(false)
}
