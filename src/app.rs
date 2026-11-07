use crate::{
    layout::{Axis, Direction, Layout},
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
    path::{Path, PathBuf},
    time::Duration,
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
    palette: bool,
    tab_editor: bool,
    history_filter: String,
    search: Search,
    search_worker: lyn::search::SearchWorker,
    error: Option<String>,
    confirm_close: bool,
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
            palette: false,
            tab_editor: false,
            history_filter: String::new(),
            search: Search::default(),
            search_worker: lyn::search::SearchWorker::new(cc.egui_ctx.clone()),
            error,
            confirm_close: false,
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
        if tab.panes.len() >= 4 {
            self.error = Some("Up to four panes per tab. Close one to open the git pane.".into());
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
            Action::SplitRight | Action::SplitBelow => {
                if self
                    .tabs
                    .get(self.active)
                    .is_some_and(|t| t.panes.len() >= 4)
                {
                    self.error = Some("Up to four panes per tab. Open another tab with ⌘T.".into());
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
                    tab.layout.split(tab.panes[tab.active].id, pane.id, axis);
                    tab.panes.push(pane);
                    tab.active = tab.panes.len() - 1;
                }
            }
            Action::ClosePane => {
                if self.busy() {
                    self.confirm_close = true;
                } else {
                    self.close_pane(ctx);
                }
            }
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
                    tab.layout
                        .resize_focused(tab.panes[tab.active].id, delta, bounds, 1.0);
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
            || self.confirm_close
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
        tab.layout
            .panes(bounds, 1.0)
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
            || self.confirm_close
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
        let mut edit_tab = None;
        let mut focus_terminal = false;
        let active_tab = self.tabs.get(self.active).map(|tab| tab.id);
        let reveal_active = active_tab != self.last_header_tab;
        self.last_header_tab = active_tab;
        egui::TopBottomPanel::top("titlebar")
            .exact_height(36.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().header)
                    .inner_margin(egui::Margin::symmetric(12, 4)),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 26.0;
                ui.spacing_mut().button_padding.y = 5.0;
                ui.horizontal_centered(|ui| {
                    // Leave room for the native macOS window controls.
                    ui.add_space(72.0);
                    let available = (ui.available_width() - 88.0).max(80.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("header_tabs")
                        .max_width(available)
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                for (i, tab) in self.tabs.iter().enumerate() {
                                    if i > 0 {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(1.0, 14.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().vline(
                                            rect.center().x,
                                            rect.y_range(),
                                            egui::Stroke::new(1.0_f32, theme::p().line),
                                        );
                                    }
                                    let cwd =
                                        tab.panes[tab.active].session.metadata.lock().cwd.clone();
                                    let automatic = folder(&cwd);
                                    let name = tab.style.name.as_deref().unwrap_or(&automatic);
                                    let title = truncate(name, 24);
                                    let mut label = egui::text::LayoutJob::default();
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
                                    let selected = i == self.active;
                                    label.append(
                                        &title,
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
                                            header_button_style(ui, selected);
                                            ui.add(
                                                egui::Button::new(label)
                                                    .min_size(Vec2::new(110.0, 26.0))
                                                    .corner_radius(5.0),
                                            )
                                        })
                                        .inner
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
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
                                        if ui.button("Rename tab…    ⌘⇧R").clicked() {
                                            edit_tab = Some(i);
                                            ui.close();
                                        }
                                        if ui.button("Tab color…").clicked() {
                                            edit_tab = Some(i);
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
                            });
                        });
                    // Give the add button its own breathing room after the tab strip.
                    ui.add_space(8.0);
                    let (divider, _) =
                        ui.allocate_exact_size(Vec2::new(1.0, 14.0), egui::Sense::hover());
                    ui.painter().vline(
                        divider.center().x,
                        divider.y_range(),
                        egui::Stroke::new(1.0_f32, theme::p().line),
                    );
                    let response = ui
                        .scope(|ui| {
                            header_button_style(ui, false);
                            ui.add_sized([26.0, 26.0], egui::Button::new("").corner_radius(5.0))
                        })
                        .inner;
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "New tab")
                    });
                    // A geometric plus stays optically centered regardless of font metrics.
                    let center = response.rect.center();
                    let stroke = egui::Stroke::new(
                        1.5_f32,
                        if response.hovered() || response.has_focus() {
                            theme::p().text
                        } else {
                            theme::p().muted
                        },
                    );
                    ui.painter().line_segment(
                        [center - Vec2::new(4.0, 0.0), center + Vec2::new(4.0, 0.0)],
                        stroke,
                    );
                    ui.painter().line_segment(
                        [center - Vec2::new(0.0, 4.0), center + Vec2::new(0.0, 4.0)],
                        stroke,
                    );
                    new_tab = response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("New tab · ⌘T")
                        .clicked();
                    // The empty rest of the bar acts as the title bar: drag it to move
                    // the window, double-click it to zoom like any Mac window.
                    let drag = ui.allocate_response(
                        Vec2::new(ui.available_width().max(0.0), 26.0),
                        egui::Sense::click_and_drag(),
                    );
                    if drag.double_clicked() {
                        crate::menu::title_bar_double_click();
                    } else if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                });
            });
        if let Some(index) = edit_tab {
            self.active = index;
            self.act(Action::EditTab, ctx);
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
    fn status(&mut self, ctx: &egui::Context) {
        let Some(p) = self.active_pane() else {
            return;
        };
        let m = p.session.metadata.lock();
        let cwd = short_path(&m.cwd);
        let exited = p.session.has_exited();
        let error = m.error.clone();
        drop(m);
        if error.is_some() {
            self.error = error;
        }
        egui::TopBottomPanel::bottom("status")
            .exact_height(29.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::p().panel)
                    .inner_margin(egui::Margin::symmetric(18, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if exited { "○" } else { "●" })
                            .size(9.0)
                            .color(if exited {
                                theme::p().muted
                            } else {
                                theme::p().green
                            }),
                    );
                    ui.label(RichText::new(cwd).size(11.0).color(theme::p().muted));
                });
            });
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
        if self.confirm_close || self.confirm_quit {
            let mut close = false;
            let mut cancel = false;
            egui::Modal::new(egui::Id::new("close")).show(ctx, |ui| {
                ui.set_width(360.0);
                ui.heading(if self.confirm_quit {
                    "Quit Lyn?"
                } else {
                    "Close this running session?"
                });
                ui.label("Closing ends the shell and may interrupt running commands.");
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui.button("Keep working").clicked() {
                        cancel = true;
                    }
                    if ui.button("Close session").clicked() {
                        close = true;
                    }
                });
            });
            if close {
                if self.confirm_quit {
                    self.tabs.clear();
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                } else {
                    self.close_pane(ctx);
                }
            }
            if cancel || close {
                self.confirm_close = false;
                self.confirm_quit = false;
            }
        }
        if let Some(text) = self.pending_paste.clone() {
            let mut paste = false;
            let mut cancel = false;
            egui::Modal::new(egui::Id::new("paste")).show(ctx,|ui|{
                ui.set_width(450.0);ui.heading("Paste multiple lines?");ui.label("This program has not enabled bracketed paste. Newlines may execute commands immediately.");ui.add_space(8.0);
                ui.monospace(truncate(&text,500));ui.add_space(12.0);ui.horizontal(|ui|{if ui.button("Cancel").clicked(){cancel=true;}
if ui.button("Paste").clicked(){paste=true;}});
            });
            if paste {
                let mode = self
                    .active_pane()
                    .map(|p| *p.session.terminal.lock().mode())
                    .unwrap_or_default();
                self.send(input::paste_bytes(&text, mode));
            }
            if paste || cancel {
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
            && !self.confirm_close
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
        self.status(ctx);
        self.journal(ctx);
        self.find(ctx);
        let mut focus_terminal = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::p().background))
            .show(ctx, |ui| {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    let rect = ui.available_rect_before_wrap();
                    let count = tab.panes.len();
                    tab.pane_bounds = Some(rect);
                    ui.painter().rect_filled(rect, 0.0, theme::p().line);
                    for (id, mut r) in tab.layout.panes(rect, 1.0) {
                        let Some(i) = tab.panes.iter().position(|p| p.id == id) else {
                            continue;
                        };
                        let pane = &mut tab.panes[i];
                        if count > 1 {
                            let title = RectExt::top_strip(&mut r, 28.0);
                            ui.painter().rect_filled(
                                title,
                                0.0,
                                if tab.active == i {
                                    theme::p().raised
                                } else {
                                    theme::p().panel
                                },
                            );
                            ui.painter().text(
                                title.left_center() + Vec2::new(14.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                format!(
                                    "{}  {}",
                                    if tab.active == i { "●" } else { "○" },
                                    folder(&pane.session.metadata.lock().cwd)
                                ),
                                FontId::proportional(11.0),
                                if tab.active == i {
                                    theme::p().accent
                                } else {
                                    theme::p().muted
                                },
                            );
                            if pane.bell {
                                ui.painter().circle_filled(
                                    title.right_center() - Vec2::new(14.0, 0.0),
                                    3.0,
                                    theme::p().accent,
                                );
                            }
                            if ui
                                .interact(
                                    title,
                                    egui::Id::new(("pane_title", pane.id)),
                                    egui::Sense::click(),
                                )
                                .clicked()
                            {
                                tab.active = i;
                                focus_terminal = true;
                            }
                        }
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(r).id_salt(pane.id),
                            |ui| {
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
                    }
                    // Register divider handles last so their generous hit areas win
                    // over terminal selection at the edges of adjacent panes.
                    for divider in tab.layout.dividers(rect, 1.0) {
                        let handle = divider.rect.expand(3.0).intersect(rect);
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
                        if response.hovered() || response.dragged() {
                            ui.painter().rect_filled(
                                divider.rect.expand(0.5),
                                0.0,
                                theme::p().accent,
                            );
                        }
                        if response.dragged()
                            && let Some(pointer) = response.interact_pointer_pos()
                        {
                            let position = if divider.axis == Axis::Right {
                                pointer.x
                            } else {
                                pointer.y
                            };
                            tab.layout.move_divider(divider.id, position, rect, 1.0);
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
