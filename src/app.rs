use crate::{
    layout::{
        Axis, Direction, Layout, MAX_PANES, drop_preview_rect, drop_zone, outer_drop_preview_rect,
        outer_drop_zone,
    },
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
use lyn::i18n::{t, tf};
use lyn::{input, session::Session, settings::Settings, theme};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

mod actions;
mod chrome;
mod dialog;
mod header;
mod icons;
mod journal;
mod panes;
mod project_icon;
mod search;
mod text;
mod windows;
pub(crate) use self::actions::Action;
use self::{actions::*, chrome::*, dialog::*, icons::*, search::*, text::*, windows::*};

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
    /// Mirror keyboard and paste input to every non-git pane in this tab.
    sync_input: bool,
    /// Where each pane was drawn last frame, and the layout animation in progress:
    /// when it started and where each pane set out from.
    shown: HashMap<u64, egui::Rect>,
    animation: Option<(Instant, HashMap<u64, egui::Rect>)>,
    /// When this tab was added to an existing window, for its subtle open animation.
    opening: Option<Instant>,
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
    /// Live non-git panes in this tab that participate in synced input.
    fn syncable_panes(&self) -> Vec<usize> {
        self.panes
            .iter()
            .enumerate()
            .filter(|(_, p)| p.git_repo.is_none() && !p.session.has_exited())
            .map(|(i, _)| i)
            .collect()
    }
    /// Live non-git panes other than `source` that can receive sent output.
    fn other_shell_panes(&self, source: usize) -> Vec<usize> {
        self.panes
            .iter()
            .enumerate()
            .filter(|&(i, p)| i != source && p.git_repo.is_none() && !p.session.has_exited())
            .map(|(i, _)| i)
            .collect()
    }
}

/// An interaction from a pane's header buttons.
pub(super) enum PaneCommand {
    Action(usize, Action),
    SendTo {
        source: usize,
        target: usize,
        with_prefix: bool,
    },
    CopyOutput(usize),
    ShowSendMenu {
        source: usize,
    },
}

fn format_cross_check(prefix: &str, answer: &str) -> String {
    let prefix = prefix.trim();
    if prefix.is_empty() {
        answer.to_owned()
    } else {
        format!("{prefix}\n\n{answer}")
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

pub struct LynApp {
    settings: Settings,
    workspace: Option<crate::workspace::Store>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u64,
    last_header_tab: Option<u64>,
    /// The tab being dragged along the track, and where in it the pointer grabbed it.
    tab_drag: Option<(u64, f32)>,
    /// The pane being dragged by its header: `(pane_id, press_pos, threshold_crossed)`.
    pane_drag: Option<(u64, egui::Pos2, bool)>,
    /// Windows beyond the first, and which window has focus (`None`: the first).
    windows: Vec<Window>,
    next_window: u64,
    focused_window: Option<u64>,
    /// A `LYN_DRIVE` script playing against this window, if one was given.
    driver: Option<crate::driver::Driver>,
    /// Real program icons by program name, looked up once each.
    icons: HashMap<String, Option<CachedIcon>>,
    /// Per-project and per-dev-server site icons, discovered locally or fetched asynchronously.
    project_icons: project_icon::ProjectIcons,
    /// Each tab's icon stack as drawn, so cards can move between places.
    stacks: HashMap<u64, Stack>,
    palette: bool,
    tab_editor: bool,
    output_viewer_open: bool,
    active_dialog: Option<String>,
    history_filter: String,
    search: Search,
    search_worker: lyn::search::SearchWorker,
    error: Option<String>,
    confirm_quit: bool,
    /// "Quit Lyn?" was answered with Quit: the window may close now.
    quit_confirmed: bool,
    /// Settings › Language › Restart Lyn: open Lyn again once it has quit.
    restart_after_exit: bool,
    /// Lyn › Check for Updates… in progress, and what it found.
    update: Update,
    /// True when the current update check was triggered from Settings (show status there,
    /// not in a sheet behind the Settings window).
    update_from_settings: bool,
    /// True after the user clicks "Hide" on the "Installing the update…" sheet.
    update_install_hidden: bool,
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
    /// Pane whose output was just copied via ⌥-click on ↗, for brief checkmark feedback.
    copied_pane: Option<(u64, Instant)>,
    /// Actions backing the open native macOS popup menu, with the window that opened it.
    pending_popup: Option<(Option<u64>, Vec<PaneCommand>)>,
    /// The hovered element's tooltip for the current frame, forwarded to native macOS.
    hovered_tooltip: Option<(String, egui::Rect)>,
}
impl LynApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cwd: Option<PathBuf>) -> Self {
        theme::install(&cc.egui_ctx);
        let (settings, error) = match Settings::load() {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(e)),
        };
        if !settings.font_family.is_empty()
            && !theme::set_terminal_font(&cc.egui_ctx, &settings.font_family)
        {
            eprintln!(
                "Lyn: the font {:?} isn't installed; using Menlo",
                settings.font_family
            );
        }
        crate::menu::set_notification_sound(settings.notification_sound);
        let mut project_icons = project_icon::ProjectIcons::default();
        project_icons.set_websites(settings.website_icons);
        let mut app = Self {
            settings,
            workspace: None,
            tabs: Vec::new(),
            active: 0,
            next_id: 1,
            last_header_tab: None,
            tab_drag: None,
            pane_drag: None,
            windows: Vec::new(),
            next_window: 1,
            focused_window: None,
            driver: crate::driver::Driver::from_env(),
            icons: HashMap::new(),
            project_icons,
            stacks: HashMap::new(),
            palette: false,
            tab_editor: false,
            output_viewer_open: false,
            active_dialog: None,
            history_filter: String::new(),
            search: Search::default(),
            search_worker: lyn::search::SearchWorker::new(cc.egui_ctx.clone()),
            error,
            confirm_quit: false,
            quit_confirmed: false,
            restart_after_exit: false,
            update: Update::Idle,
            update_from_settings: false,
            update_install_hidden: false,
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
            copied_pane: None,
            pending_popup: None,
            hovered_tooltip: None,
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
                    if let Some(saved) = saved.as_ref().filter(|_| restored) {
                        app.restore_windows(&cc.egui_ctx, saved);
                    }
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
            self.error = Some(tf(
                "Lyn opens .{extension} files; {name} isn't one.",
                &[("extension", EXTENSION), ("name", &name)],
            ));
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
                    self.error = Some(tf(
                        "The folder {folder} is unavailable; its pane opened in your home folder.",
                        &[("folder", &short_path(&folder.to_string_lossy()))],
                    ));
                }
                match Session::spawn_hosted(&self.settings, &cwd, ctx.clone(), &host_id(id)) {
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
                sync_input: false,
                shown: HashMap::new(),
                animation: None,
                opening: None,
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
                    self.error = Some(tf(
                        "The folder {folder} is unavailable; its pane reopened in your home folder.",
                        &[("folder", &pane.cwd)],
                    ));
                }
                // The shell this pane had may still be running in the host.
                let attached = pane.session.as_deref().and_then(|id| {
                    Session::attach(&self.settings, &pane.cwd, ctx.clone(), id).ok()
                });
                let session = match attached {
                    Some(session) => Ok(session),
                    None => {
                        Session::spawn_hosted(&self.settings, &cwd, ctx.clone(), &host_id(pane.id))
                    }
                };
                match session {
                    Ok(session) => panes.push(Pane {
                        id: pane.id,
                        session,
                        view: Default::default(),
                        git_repo: None,
                        bell: false,
                    }),
                    Err(error) => {
                        complete = false;
                        self.error = Some(tf(
                            "Could not restore a terminal: {error}. Your saved workspace has been kept.",
                            &[("error", &error.to_string())],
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
                    sync_input: false,
                    shown: HashMap::new(),
                    animation: None,
                    opening: None,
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
    /// Reopens the windows beyond the first that the saved workspace had.
    fn restore_windows(&mut self, ctx: &egui::Context, saved: &crate::workspace::Workspace) {
        for window in &saved.windows {
            if window.tabs.is_empty() {
                continue;
            }
            let mut state = WindowState::default();
            self.swap_window(&mut state);
            let single = crate::workspace::Workspace {
                version: saved.version,
                active: window.active.min(window.tabs.len() - 1),
                tabs: window.tabs.clone(),
                windows: Vec::new(),
            };
            self.restore_workspace(ctx, &single);
            self.swap_window(&mut state);
            if !state.tabs.is_empty() {
                let number = self.next_window;
                self.next_window += 1;
                self.windows.push(Window { number, state });
            }
        }
    }
    fn workspace_snapshot(&self) -> crate::workspace::Workspace {
        use crate::workspace::{SavedPane, SavedTab, Workspace};
        let saved_tabs = |tabs: &[Tab]| -> Vec<SavedTab> {
            tabs.iter()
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
                            session: p.session.host_id().map(str::to_owned),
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
                .collect()
        };
        Workspace {
            version: 1,
            active: self.active,
            tabs: saved_tabs(&self.tabs),
            windows: self
                .windows
                .iter()
                .map(|w| crate::workspace::SavedWindow {
                    active: w.state.active,
                    tabs: saved_tabs(&w.state.tabs),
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
        let id = self.next_id;
        match Session::spawn_hosted(&self.settings, &cwd, ctx.clone(), &host_id(id)) {
            Ok(session) => {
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
            let animate = !self.tabs.is_empty();
            self.tabs.push(Tab {
                id,
                style: TabStyle::default(),
                pane_bounds: None,
                zoomed: None,
                sync_input: false,
                shown: HashMap::new(),
                animation: None,
                opening: animate.then(Instant::now),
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
        if tab.syncable_panes().len() < 2 {
            tab.sync_input = false;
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
            self.error = Some(t("Can't tell which folder this pane's shell is in.").into());
            return;
        };
        let Some(repo) = repo_root(&cwd) else {
            self.error = Some(tf(
                "{folder} isn't in a git repository.",
                &[("folder", &short_path(&cwd.to_string_lossy()))],
            ));
            return;
        };
        if tab.panes.len() >= MAX_PANES {
            self.error = Some(tf(
                "Up to {max} panes per tab. Close one to open the git pane.",
                &[("max", &MAX_PANES.to_string())],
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
            Action::NewWindow => self.new_window(ctx, None),
            Action::CheckForUpdates => {
                if matches!(
                    self.update,
                    Update::Idle | Update::UpToDate | Update::Failed(_)
                ) {
                    self.update_from_settings = false;
                    self.update = Update::Checking(crate::updater::check());
                    crate::native_settings::sync_update_status("checking", None);
                }
            }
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
                    if t.zoomed.is_some() {
                        t.sync_input = false;
                    }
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
                    self.error = Some(tf(
                        "Up to {max} panes per tab. Open another tab with ⌘T.",
                        &[("max", &MAX_PANES.to_string())],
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
            Action::SyncPanes => {
                if let Some(t) = self.tabs.get_mut(self.active) {
                    if t.syncable_panes().len() > 1 {
                        t.sync_input = !t.sync_input;
                        if t.sync_input {
                            t.zoomed = None;
                        }
                    } else {
                        t.sync_input = false;
                    }
                }
            }
            Action::SendOutput | Action::SendOutputRaw => {
                let with_prefix = matches!(action, Action::SendOutput);
                if let Some(tab) = self.tabs.get(self.active) {
                    let source = tab.active;
                    let others = tab.other_shell_panes(source);
                    if let Some(&target) = others
                        .iter()
                        .find(|&&i| i > source)
                        .or_else(|| others.first())
                    {
                        self.send_pane_output(source, target, with_prefix);
                    }
                }
            }
            Action::CopyOutput => {
                if let Some(tab) = self.tabs.get(self.active) {
                    self.copy_pane_output(tab.active, ctx);
                }
            }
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
                    .unwrap_or_else(|| t("Workspace").into());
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
                    self.error = Some(tf("Could not open Commands: {error}", &[("error", &error)]));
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
    fn input_targets(&self) -> Vec<usize> {
        let Some(tab) = self.tabs.get(self.active) else {
            return Vec::new();
        };
        if tab.sync_input && tab.zoomed.is_none() {
            let synced = tab.syncable_panes();
            if synced.len() > 1 {
                return synced;
            }
        }
        (tab.active < tab.panes.len())
            .then_some(vec![tab.active])
            .unwrap_or_default()
    }
    fn send(&mut self, bytes: Vec<u8>) {
        let targets = self.input_targets();
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let text = std::str::from_utf8(&bytes).ok();
        let mut error = None;
        for i in targets {
            if let Some(p) = tab.panes.get(i) {
                if let Some(s) = text {
                    p.session.record_prompt_text(s);
                }
                if let Err(e) = p.session.write(bytes.clone()) {
                    if error.is_none() {
                        error = Some(e);
                    }
                } else {
                    p.session.scroll(Scroll::Bottom);
                }
            }
        }
        if let Some(e) = error {
            self.error = Some(e);
        }
    }
    fn send_key(&mut self, key: Key, m: egui::Modifiers) {
        let targets = self.input_targets();
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let is_submit = key == Key::Enter && !m.shift && !m.alt && !m.ctrl;
        let is_newline = key == Key::Enter && (m.shift || m.alt) && !m.ctrl;
        let is_backspace = key == Key::Backspace && !m.ctrl && !m.alt;
        let clears_draft = key == Key::Escape || (m.ctrl && matches!(key, Key::C | Key::U));
        let option_as_alt = self.settings.option_as_alt;
        let mut error = None;
        for i in targets {
            let Some(p) = tab.panes.get(i) else {
                continue;
            };
            let mode = *p.session.terminal.lock().mode();
            let Some(bytes) = input::key_bytes(key, m, mode, option_as_alt) else {
                continue;
            };
            if is_submit {
                p.session.mark_submit_line();
            } else if is_newline {
                p.session.record_prompt_text("\n");
            } else if is_backspace {
                p.session.record_prompt_backspace();
            } else if clears_draft {
                p.session.clear_prompt_draft();
            }
            if let Err(e) = p.session.write(bytes) {
                if error.is_none() {
                    error = Some(e);
                }
            } else {
                p.session.scroll(Scroll::Bottom);
            }
        }
        if let Some(e) = error {
            self.error = Some(e);
        }
    }
    fn send_paste_now(&mut self, text: &str) {
        let targets = self.input_targets();
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let mut error = None;
        for i in targets {
            let Some(p) = tab.panes.get(i) else {
                continue;
            };
            p.session.record_prompt_text(text);
            let mode = *p.session.terminal.lock().mode();
            if let Err(e) = p.session.write(input::paste_bytes(text, mode)) {
                if error.is_none() {
                    error = Some(e);
                }
            } else {
                p.session.scroll(Scroll::Bottom);
            }
        }
        if let Some(e) = error {
            self.error = Some(e);
        }
    }
    fn send_pane_output(&mut self, source: usize, target: usize, with_prefix: bool) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            return;
        };
        if source >= tab.panes.len() || target >= tab.panes.len() || source == target {
            return;
        }
        let Some(captured) = tab.panes[source].session.capture_output() else {
            self.error = Some(t("No output to send from this pane.").into());
            return;
        };
        let payload = if with_prefix {
            format_cross_check(&self.settings.cross_check_prefix, &captured)
        } else {
            captured
        };
        // Focus the target pane and turn Sync off so pressing Return only submits there.
        tab.sync_input = false;
        tab.zoomed = None;
        tab.active = target;
        self.paste(payload);
    }
    fn copy_pane_output(&mut self, source: usize, ctx: &egui::Context) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let Some(pane) = tab.panes.get(source) else {
            return;
        };
        let Some(captured) = pane.session.capture_output() else {
            self.error = Some(t("No output to copy from this pane.").into());
            return;
        };
        let id = pane.id;
        ctx.copy_text(captured);
        self.copied_pane = Some((id, Instant::now()));
        ctx.request_repaint();
    }
    fn open_send_menu(&mut self, source: usize, ctx: &egui::Context) {
        let Some(tab) = self.tabs.get(self.active) else {
            return;
        };
        let others = tab.other_shell_panes(source);
        if others.is_empty() {
            return;
        }
        let shell = folder(&self.settings.shell);
        let raw_labels: Vec<(usize, String, String)> = others
            .iter()
            .map(|&idx| {
                let label = pane_label(&tab.panes[idx], &shell);
                (idx, label.name, label.detail)
            })
            .collect();
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for (_, name, _) in &raw_labels {
            *counts.entry(name.as_str()).or_insert(0) += 1;
        }
        let targets: Vec<(usize, String)> = raw_labels
            .iter()
            .enumerate()
            .map(|(n, (idx, name, detail))| {
                let display = if counts.get(name.as_str()).copied().unwrap_or(0) > 1 {
                    if !detail.is_empty() {
                        format!("{name} — {detail}")
                    } else {
                        format!("{name} #{}", n + 1)
                    }
                } else {
                    name.clone()
                };
                (*idx, display)
            })
            .collect();

        let mut commands = Vec::new();
        let mut items = Vec::new();
        for (target, name) in &targets {
            let id = commands.len();
            commands.push(PaneCommand::SendTo {
                source,
                target: *target,
                with_prefix: true,
            });
            items.push(serde_json::json!({
                "id": id,
                "title": tf("Send to {pane}", &[("pane", name)]),
                "symbol": "arrow.up.right"
            }));
        }
        items.push(serde_json::json!({ "separator": true }));
        if targets.len() == 1 {
            let (target, name) = &targets[0];
            let id = commands.len();
            commands.push(PaneCommand::SendTo {
                source,
                target: *target,
                with_prefix: false,
            });
            items.push(serde_json::json!({
                "id": id,
                "title": tf("Send Without Prefix to {pane}", &[("pane", name)]),
                "symbol": "text.insert"
            }));
        } else {
            let mut sub = Vec::new();
            for (target, name) in &targets {
                let id = commands.len();
                commands.push(PaneCommand::SendTo {
                    source,
                    target: *target,
                    with_prefix: false,
                });
                sub.push(serde_json::json!({
                    "id": id,
                    "title": name,
                    "symbol": "arrow.up.right"
                }));
            }
            items.push(serde_json::json!({
                "title": t("Send Without Prefix"),
                "symbol": "text.insert",
                "submenu": sub
            }));
        }
        items.push(serde_json::json!({ "separator": true }));
        let copy_id = commands.len();
        commands.push(PaneCommand::CopyOutput(source));
        items.push(serde_json::json!({
            "id": copy_id,
            "title": t("Copy Answer"),
            "symbol": "doc.on.doc"
        }));

        let json = serde_json::Value::Array(items).to_string();
        if crate::menu::show_popup(&json, ctx) {
            self.pending_popup = Some((self.focused_window, commands));
        }
    }
    pub(super) fn run_pane_command(&mut self, cmd: PaneCommand, ctx: &egui::Context) -> bool {
        match cmd {
            PaneCommand::Action(index, action) => {
                if let Some(tab) = self.tabs.get_mut(self.active) {
                    tab.active = index;
                }
                self.act(action, ctx);
                !self.tabs.is_empty()
            }
            PaneCommand::SendTo {
                source,
                target,
                with_prefix,
            } => {
                self.send_pane_output(source, target, with_prefix);
                true
            }
            PaneCommand::CopyOutput(source) => {
                self.copy_pane_output(source, ctx);
                true
            }
            PaneCommand::ShowSendMenu { source } => {
                self.open_send_menu(source, ctx);
                false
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
        p.session.metadata.lock().images.clear();
        p.session.clear_submit_line();
        p.session.touch();
        if !busy {
            let _ = p.session.write(vec![12]);
        }
    }
    fn paste(&mut self, text: String) {
        if text.len() > 1_048_576 {
            self.error = Some(t("Paste exceeds 1 MiB. Use a file for larger input.").into());
            return;
        }
        let targets = self.input_targets();
        let unbracketed = self.tabs.get(self.active).is_some_and(|tab| {
            targets.iter().any(|&i| {
                tab.panes.get(i).is_some_and(|p| {
                    !p.session
                        .terminal
                        .lock()
                        .mode()
                        .contains(TermMode::BRACKETED_PASTE)
                })
            })
        });
        if text.contains(['\n', '\r']) && unbracketed {
            self.pending_paste = Some(text);
        } else {
            self.send_paste_now(&text);
        }
    }
    fn has_modal(&self) -> bool {
        self.palette
            || self.tab_editor
            || self.output_viewer_open
            || self.active_dialog.is_some()
            || self.confirm_quit
            || self.pending_paste.is_some()
            || self.output_preview.is_some()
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
        if self.has_modal() {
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
                t("Drop to insert path"),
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
        if self.tab_editor || self.output_viewer_open || self.active_dialog.is_some() {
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
                    Key::N if !m.shift && !m.alt && !m.ctrl => Some(Action::NewWindow),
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
                    Key::I if m.shift && !m.alt && !m.ctrl => Some(Action::SyncPanes),
                    Key::E if m.shift && !m.alt && !m.ctrl => Some(Action::SendOutput),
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
        if self.has_modal() || ctx.wants_keyboard_input() {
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
                    self.send_key(key, m);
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
                    if let Some(p) = self.active_pane() {
                        let _ = p
                            .session
                            .write(if focused { b"\x1b[I" } else { b"\x1b[O" }.to_vec());
                    }
                }
                _ => {}
            }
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
        if let Some(id) = crate::menu::take_popup_event()
            && let Some((window_num, mut commands)) = self.pending_popup.take()
            && let Ok(index) = usize::try_from(id)
            && index < commands.len()
        {
            let cmd = commands.swap_remove(index);
            if let Some(win_idx) =
                window_num.and_then(|n| self.windows.iter().position(|w| w.number == n))
            {
                let mut window = self.windows.remove(win_idx);
                self.swap_window(&mut window.state);
                self.run_pane_command(cmd, ctx);
                self.swap_window(&mut window.state);
                if !window.state.tabs.is_empty() {
                    self.windows.insert(win_idx.min(self.windows.len()), window);
                }
            } else {
                self.run_pane_command(cmd, ctx);
            }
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
                action => self.act_in_focused(action, ctx),
            }
        }
    }
    /// BEL from a program marks its pane and tab until you look at it, and bounces the
    /// Dock icon once per spell in the background, however often the bell rings.
    /// Bells, notifications programs ask for, and long commands that finish: each
    /// marks its pane with a dot until you look, and when it happens out of sight it
    /// becomes a macOS notification (and the Dock icon bounces once).
    fn bells(&mut self, ctx: &egui::Context) {
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        let active = self.active;
        let shell = folder(&self.settings.shell);
        let mut attention = false;
        let mut notifications = Vec::new();
        for (t, tab) in self.tabs.iter_mut().enumerate() {
            let focused_pane = tab.active;
            for (i, pane) in tab.panes.iter_mut().enumerate() {
                let (rang, notices, finished) = {
                    let mut meta = pane.session.metadata.lock();
                    (
                        std::mem::take(&mut meta.bell),
                        std::mem::take(&mut meta.notices),
                        meta.finished.take(),
                    )
                };
                let seen = focused && t == active && i == focused_pane;
                if seen {
                    pane.bell = false;
                    continue;
                }
                let program = pane_label(pane, &shell).name;
                for notice in notices {
                    // The dot shows either way; Settings decides about macOS notifications.
                    pane.bell = true;
                    if !self.settings.notify_programs {
                        continue;
                    }
                    let title = if notice.title.is_empty() {
                        program.clone()
                    } else {
                        notice.title
                    };
                    notifications.push((title, notice.body, pane.id));
                }
                if let Some(command) = finished
                    && self.settings.notify_finished
                    && command
                        .duration
                        .is_some_and(|d| d >= Duration::from_secs(self.settings.notify_after))
                {
                    let ok = command.exit_code.is_none_or(|code| code == 0);
                    notifications.push((
                        if ok {
                            lyn::i18n::t("Command finished").to_owned()
                        } else {
                            lyn::i18n::t("Command failed").to_owned()
                        },
                        format!(
                            "{} · {}",
                            truncate(&command.command, 80),
                            duration(command.duration.unwrap_or_default())
                        ),
                        pane.id,
                    ));
                    pane.bell = true;
                }
                if rang {
                    pane.bell = true;
                }
                attention |= (rang || pane.bell) && !focused;
            }
        }
        for (title, body, pane) in notifications {
            crate::menu::notify(&title, &body, pane);
        }
        // Clicking a notification shows its pane.
        if let Some(id) = crate::menu::take_notification_click()
            && let Some((t, i)) = self
                .tabs
                .iter()
                .enumerate()
                .find_map(|(t, tab)| tab.panes.iter().position(|p| p.id == id).map(|i| (t, i)))
        {
            self.active = t;
            self.tabs[t].active = i;
        }
        if focused {
            self.bell_bounced = false;
        } else if attention && !self.bell_bounced && self.settings.bounce_dock {
            self.bell_bounced = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
    }
    fn confirm_quit_now(&mut self, ctx: &egui::Context) {
        for pane in self.tabs.iter().flat_map(|t| &t.panes) {
            pane.session.detach();
        }
        self.save_workspace();
        if let Some(store) = &self.workspace {
            store.flush();
        }
        // Keep the tabs: on_exit saves the workspace once more, and an empty
        // tab list there would replace the one just saved.
        self.quit_confirmed = true;
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
    fn clear_error(&mut self) {
        self.error = None;
        for tab in &self.tabs {
            for pane in &tab.panes {
                pane.session.metadata.lock().error = None;
            }
        }
    }
    fn present_alert(&mut self, ctx: &egui::Context, spec: &AlertSpec<'_>) -> Option<bool> {
        if self.active_dialog.as_deref() == Some(spec.id) {
            return None;
        }
        if self.active_dialog.is_some() || self.tab_editor || self.output_viewer_open {
            return None;
        }
        if !self.menu_installed {
            ctx.request_repaint();
            return None;
        }
        if show_native_alert(ctx, spec) {
            self.active_dialog = Some(spec.id.to_owned());
            return None;
        }
        // Fallback if the native menu library failed to load.
        dialog(
            ctx,
            spec.id,
            spec.title,
            spec.message,
            spec.preview,
            spec.cancel,
            spec.confirm,
        )
    }
    fn handle_native_dialog_events(&mut self, ctx: &egui::Context) {
        if let Some((id, code)) = crate::menu::take_dialog_event() {
            if self.active_dialog.as_deref() == Some(id.as_str()) {
                self.active_dialog = None;
            }
            match id.as_str() {
                "quit" => {
                    if code == 1 {
                        self.confirm_quit_now(ctx);
                    } else if code == 0 {
                        // Keep working also calls off a restart for a new language.
                        self.restart_after_exit = false;
                    }
                    self.confirm_quit = false;
                }
                "paste" => {
                    if code == 1
                        && let Some(text) = self.pending_paste.take()
                    {
                        self.send_paste_now(&text);
                    } else {
                        self.pending_paste = None;
                    }
                }
                "update_available" => {
                    if code == 1
                        && let Update::Available(release) = &self.update
                    {
                        crate::native_settings::sync_update_status("installing", None);
                        self.update_install_hidden = false;
                        self.update = Update::Installing(crate::updater::install(release.clone()));
                    } else if code == 0 {
                        crate::native_settings::sync_update_status("idle", None);
                        self.update = Update::Idle;
                    }
                }
                "update_up_to_date" | "update_failed" => {
                    self.update = Update::Idle;
                }
                "update_installing" => {
                    if code >= 0 {
                        self.update_install_hidden = true;
                    }
                }
                "error" => {
                    self.clear_error();
                }
                _ => {}
            }
        }
        if crate::native_settings::take_output_viewer_closed() {
            self.output_viewer_open = false;
            self.output_preview = None;
            ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
        }
    }
    fn overlays(&mut self, ctx: &egui::Context) {
        self.handle_native_dialog_events(ctx);
        self.update_dialogs(ctx);
        if self.confirm_quit {
            let answer = self.present_alert(
                ctx,
                &AlertSpec {
                    id: "quit",
                    title: t("Quit Lyn?"),
                    message: t(
                        "A command is still running. Lyn keeps your shells for 10 minutes after it quits, so reopening it picks up where you left off; after that they end.",
                    ),
                    preview: None,
                    cancel: t("Keep working"),
                    confirm: t("Quit"),
                    warning: false,
                    progress: false,
                },
            );
            if answer == Some(true) {
                self.confirm_quit_now(ctx);
            } else if answer == Some(false) {
                self.restart_after_exit = false;
            }
            if answer.is_some() {
                self.confirm_quit = false;
            }
        }
        if let Some(text) = self.pending_paste.clone() {
            let preview = truncate(&text, 500);
            let answer = self.present_alert(
                ctx,
                &AlertSpec {
                    id: "paste",
                    title: t("Paste several lines?"),
                    message: t(
                        "This program hasn't turned on bracketed paste, so each line may run as soon as it arrives.",
                    ),
                    preview: Some(&preview),
                    cancel: t("Cancel"),
                    confirm: t("Paste"),
                    warning: true,
                    progress: false,
                },
            );
            if answer == Some(true) {
                self.send_paste_now(&text);
            }
            if answer.is_some() {
                self.pending_paste = None;
            }
        }
        if let Some((command, output, truncated)) = self.output_preview.clone()
            && !self.output_viewer_open
            && self.active_dialog.is_none()
            && !self.tab_editor
        {
            let payload = serde_json::json!({
                "title": t("Command output"),
                "command": truncate(&command, 180),
                "output": output,
                "emptyText": t("This command produced no output."),
                "truncatedText": truncated.then(|| t("Showing the first 32 KiB of output.")),
                "copyLabel": t("Copy output"),
                "doneLabel": t("Done"),
            });
            match crate::native_settings::show_output_viewer(&payload.to_string(), ctx) {
                Ok(true) => {
                    self.output_viewer_open = true;
                }
                _ => {
                    let mut close = false;
                    egui::Modal::new(egui::Id::new("command_output")).show(ctx, |ui| {
                        ui.set_width(650.0);
                        ui.heading(t("Command output"));
                        ui.add_space(8.0);
                        ui.monospace(truncate(&command, 180));
                        ui.separator();
                        egui::ScrollArea::both().max_height(380.0).show(ui, |ui| {
                            if output.is_empty() {
                                ui.label(
                                    RichText::new(t("This command produced no output."))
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
                                RichText::new(t("Showing the first 32 KiB of output."))
                                    .small()
                                    .color(theme::p().muted),
                            );
                        }
                        ui.horizontal(|ui| {
                            if ui.button(t("Copy output")).clicked() {
                                ctx.copy_text(output.clone());
                            }
                            if ui.button(t("Done")).clicked() {
                                close = true;
                            }
                        });
                        if ui.input(|i| i.key_pressed(Key::Escape)) {
                            close = true;
                        }
                    });
                    if close {
                        self.output_preview = None;
                        ctx.memory_mut(|m| {
                            m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL))
                        });
                    }
                }
            }
        }
        if let Some(error) = self.error.clone() {
            let answer = self.present_alert(
                ctx,
                &AlertSpec {
                    id: "error",
                    title: t("Lyn needs your attention"),
                    message: &error,
                    preview: None,
                    cancel: "",
                    confirm: t("Dismiss"),
                    warning: true,
                    progress: false,
                },
            );
            if answer.is_some() {
                self.clear_error();
            }
        }
    }
}
impl eframe::App for LynApp {
    fn on_exit(&mut self) {
        if self.restart_after_exit {
            crate::updater::restart_after_exit();
        }
        self.save_workspace();
        // Quitting lets go of the shells in the host; the next Lyn picks them up.
        for pane in self.tabs.iter().flat_map(|t| &t.panes) {
            pane.session.detach();
        }
        for pane in self
            .windows
            .iter()
            .flat_map(|w| &w.state.tabs)
            .flat_map(|t| &t.panes)
        {
            pane.session.detach();
        }
        if let Some(store) = &self.workspace {
            store.flush();
            if let Some(error) = store.error() {
                eprintln!("Lyn: {error}");
            }
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(driver) = &mut self.driver {
            driver.inject(raw);
        }
        self.terminal_events.clear();
        if !self.has_modal() && !ctx.wants_keyboard_input() {
            self.input_modifiers = raw.modifiers;
            self.terminal_events = input::capture_terminal_events(&mut raw.events);
            // Dispatch before layout/painting instead of adding a whole GUI frame
            // to the input path. Response output can reach this frame's snapshot.
            self.terminal_input(ctx);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(driver) = &mut self.driver {
            driver.update(ctx);
        }
        if let Some(event) = crate::native_settings::take_tab_edit() {
            self.tab_editor = false;
            if let Some(style) = event.style
                && let Some(tab) = self.tabs.iter_mut().find(|t| t.id == event.id)
            {
                tab.style = style;
            }
        }
        if let Some(settings) = crate::native_settings::take_update() {
            if settings.font_family != self.settings.font_family {
                theme::set_terminal_font(ctx, &settings.font_family);
            }
            if (settings.cursor_style, settings.cursor_blink)
                != (self.settings.cursor_style, self.settings.cursor_blink)
            {
                for pane in self
                    .tabs
                    .iter()
                    .chain(self.windows.iter().flat_map(|w| &w.state.tabs))
                    .flat_map(|t| &t.panes)
                {
                    pane.session.apply_settings(&settings);
                }
            }
            crate::menu::set_notification_sound(settings.notification_sound);
            self.project_icons.set_websites(settings.website_icons);
            self.settings = settings;
        }
        if crate::native_settings::take_check_updates()
            && matches!(
                self.update,
                Update::Idle | Update::UpToDate | Update::Failed(_)
            )
        {
            self.update_from_settings = true;
            self.update = Update::Checking(crate::updater::check());
            crate::native_settings::sync_update_status("checking", None);
        }
        if crate::native_settings::take_install_update()
            && let Update::Available(release) = &self.update
        {
            self.update_install_hidden = false;
            self.update = Update::Installing(crate::updater::install(release.clone()));
            crate::native_settings::sync_update_status("installing", None);
        }
        if crate::native_settings::take_dismiss_update() {
            self.update = Update::Idle;
            self.update_from_settings = false;
            crate::native_settings::sync_update_status("idle", None);
        }
        if crate::native_settings::take_restart() {
            // Quit the usual way ("Quit Lyn?" still asks while a command runs); on_exit
            // opens Lyn again in its new language, and the shells carry over.
            self.restart_after_exit = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(id) = crate::native_settings::take_palette_event() {
            self.palette = false;
            if id == -2 {
                self.error = Some(t("Could not read the command catalog.").into());
            } else if let Ok(index) = usize::try_from(id)
                && let Some((_, _, action)) = ACTIONS.get(index)
            {
                self.act(*action, ctx);
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !self.tabs.is_empty()
            && !self.quit_confirmed
            && !matches!(self.update, Update::Restarting)
        {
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
        if ctx.input(|i| i.viewport().focused == Some(true)) {
            self.focused_window = None;
        }
        self.hovered_tooltip = None;
        self.appearance(ctx);
        self.menu_events(ctx);
        self.tend_git_panes(ctx);
        self.bells(ctx);
        self.shortcuts(ctx);
        self.header(ctx);
        self.pane_errors();
        self.journal(ctx);
        self.find(ctx);
        let (mut focus_terminal, pane_action) = self.panes(ctx);
        if let Some(command) = pane_action {
            focus_terminal = self.run_pane_command(command, ctx);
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
        self.draw_windows(ctx);
        let dragging = self.tab_drag.is_some()
            || self.pane_drag.is_some()
            || self
                .windows
                .iter()
                .any(|w| w.state.tab_drag.is_some() || w.state.pane_drag.is_some());
        if self.has_modal()
            || dragging
            || self.pending_popup.is_some()
            || egui::Popup::is_any_open(ctx)
        {
            crate::menu::set_tooltip(None);
        } else {
            crate::menu::set_tooltip(
                self.hovered_tooltip
                    .as_ref()
                    .map(|(text, rect)| (text.as_str(), *rect)),
            );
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

/// Where Lyn › Check for Updates… stands.
enum Update {
    Idle,
    Checking(std::sync::mpsc::Receiver<Result<Option<crate::updater::Release>, String>>),
    Available(crate::updater::Release),
    UpToDate,
    Installing(std::sync::mpsc::Receiver<Result<(), String>>),
    /// The new copy is in place; Lyn is quitting so it can open.
    Restarting,
    Failed(String),
}

impl LynApp {
    /// The dialogs of Check for Updates…, and the work behind them.
    fn update_dialogs(&mut self, ctx: &egui::Context) {
        use std::sync::mpsc::TryRecvError;
        let current = env!("CARGO_PKG_VERSION");
        match &self.update {
            Update::Idle | Update::Restarting => {}
            Update::Checking(rx) => match rx.try_recv() {
                Ok(Ok(found)) => {
                    // Settings › General shows when Lyn last heard from GitHub.
                    self.settings.last_update_check = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs());
                    self.save();
                    self.update = match found {
                        Some(release) => {
                            crate::native_settings::sync_update_status(
                                "available",
                                Some(&release.version),
                            );
                            Update::Available(release)
                        }
                        None => {
                            crate::native_settings::sync_update_status("up_to_date", None);
                            Update::UpToDate
                        }
                    };
                }
                Ok(Err(error)) => {
                    crate::native_settings::sync_update_status("failed", Some(&error));
                    self.update = Update::Failed(error);
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
                Err(TryRecvError::Disconnected) => {
                    crate::native_settings::sync_update_status("idle", None);
                    self.update = Update::Idle;
                }
            },
            Update::Available(release) => {
                if self.update_from_settings {
                    return;
                }
                let release = release.clone();
                let title = tf(
                    "Lyn {version} is available",
                    &[("version", &release.version)],
                );
                let message = tf(
                    "You have {current}. Lyn downloads it from GitHub, checks it is signed by its developer, and restarts. Your shells keep running.",
                    &[("current", current)],
                );
                let answer = self.present_alert(
                    ctx,
                    &AlertSpec {
                        id: "update_available",
                        title: &title,
                        message: &message,
                        preview: None,
                        cancel: t("Later"),
                        confirm: t("Install and Restart"),
                        warning: false,
                        progress: false,
                    },
                );
                match answer {
                    Some(true) => {
                        crate::native_settings::sync_update_status("installing", None);
                        self.update_install_hidden = false;
                        self.update = Update::Installing(crate::updater::install(release));
                    }
                    Some(false) => {
                        crate::native_settings::sync_update_status("idle", None);
                        self.update = Update::Idle;
                    }
                    None => {}
                }
            }
            Update::UpToDate => {
                if self.update_from_settings {
                    return;
                }
                let message = tf(
                    "You have the newest version, {current}.",
                    &[("current", current)],
                );
                let answer = self.present_alert(
                    ctx,
                    &AlertSpec {
                        id: "update_up_to_date",
                        title: t("Lyn is up to date"),
                        message: &message,
                        preview: None,
                        cancel: "",
                        confirm: t("OK"),
                        warning: false,
                        progress: false,
                    },
                );
                if answer.is_some() {
                    self.update = Update::Idle;
                }
            }
            Update::Installing(rx) => match rx.try_recv() {
                Ok(Ok(())) => {
                    if self.active_dialog.as_deref() == Some("update_installing") {
                        crate::menu::dismiss_dialog(Some("update_installing"));
                        self.active_dialog = None;
                    }
                    self.update = Update::Restarting;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Ok(Err(error)) => {
                    if self.active_dialog.as_deref() == Some("update_installing") {
                        crate::menu::dismiss_dialog(Some("update_installing"));
                        self.active_dialog = None;
                    }
                    crate::native_settings::sync_update_status("failed", Some(&error));
                    self.update = Update::Failed(error);
                }
                Err(TryRecvError::Empty) => {
                    if !self.update_from_settings && !self.update_install_hidden {
                        let answer = self.present_alert(
                            ctx,
                            &AlertSpec {
                                id: "update_installing",
                                title: t("Installing the update…"),
                                message: t(
                                    "Downloading and checking the new Lyn. It restarts by itself when it's ready.",
                                ),
                                preview: None,
                                cancel: "",
                                confirm: t("Hide"),
                                warning: false,
                                progress: true,
                            },
                        );
                        if answer.is_some() {
                            self.update_install_hidden = true;
                        }
                    }
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
                Err(TryRecvError::Disconnected) => {
                    if self.active_dialog.as_deref() == Some("update_installing") {
                        crate::menu::dismiss_dialog(Some("update_installing"));
                        self.active_dialog = None;
                    }
                    crate::native_settings::sync_update_status("idle", None);
                    self.update = Update::Idle;
                }
            },
            Update::Failed(error) => {
                if self.update_from_settings {
                    return;
                }
                let error = error.clone();
                let answer = self.present_alert(
                    ctx,
                    &AlertSpec {
                        id: "update_failed",
                        title: t("Couldn't update Lyn"),
                        message: &error,
                        preview: None,
                        cancel: "",
                        confirm: t("OK"),
                        warning: true,
                        progress: false,
                    },
                );
                if answer.is_some() {
                    self.update = Update::Idle;
                }
            }
        }
    }
}

/// A name for a pane's shell in the host, unique across Lyn's runs.
fn host_id(pane: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    format!("{:x}-{pane}", now.as_nanos())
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
    fn project_icon_detects_dev_servers_localhost_and_local_files() {
        // Dev servers vs regular tools
        for cmd in [
            "bin/dev",
            "./bin/dev",
            "rails s",
            "bundle exec rails server -p 3000",
            "npm run dev",
            "bun dev",
            "npx vite",
            "next dev",
            "python3 manage.py runserver",
            "python3 -m http.server 8000",
            "uv run uvicorn main:app --reload",
            "hugo server -D",
            "mix phx.server",
            "foreman start",
            "make dev",
        ] {
            assert!(
                project_icon::is_dev_server(cmd),
                "expected dev server: {cmd}"
            );
        }
        for cmd in [
            "claude",
            "nvim src/main.rs",
            "git status",
            "cargo test",
            "python3 script.py",
            "rails console",
            "bundle install",
            "npm install",
        ] {
            assert!(
                !project_icon::is_dev_server(cmd),
                "unexpected dev server: {cmd}"
            );
        }

        // Localhost extraction including ANSI-colored banners
        assert_eq!(
            project_icon::detect_localhost_origin(b"Listening on http://127.0.0.1:3000"),
            Some("http://127.0.0.1:3000".into())
        );
        assert_eq!(
            project_icon::detect_localhost_origin(
                b"  \x1b[32mLocal:\x1b[0m   \x1b[36mhttp://localhost:\x1b[1m5173\x1b[22m/\x1b[39m"
            ),
            Some("http://localhost:5173".into())
        );
        assert_eq!(project_icon::detect_localhost_origin(b"no urls here"), None);

        // Local discovery priority + URL extraction
        let dir = std::env::temp_dir().join(format!("lyn-proj-icon-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("public")).unwrap();
        std::fs::write(
            dir.join("public/favicon.ico"),
            b"\x00\x00\x01\x00placeholder",
        )
        .unwrap();
        assert_eq!(
            project_icon::find_local_icon(&dir),
            Some(dir.join("public/favicon.ico"))
        );
        // High-res apple-touch-icon wins over favicon.ico.
        std::fs::write(
            dir.join("public/apple-touch-icon.png"),
            b"\x89PNG\r\n\x1a\nxxxx",
        )
        .unwrap();
        assert_eq!(
            project_icon::find_local_icon(&dir),
            Some(dir.join("public/apple-touch-icon.png"))
        );
        // Explicit .lyn/icon.png override wins over everything.
        std::fs::create_dir_all(dir.join(".lyn")).unwrap();
        std::fs::write(dir.join(".lyn/icon.png"), b"\x89PNG\r\n\x1a\nxxxx").unwrap();
        assert_eq!(
            project_icon::find_local_icon(&dir),
            Some(dir.join(".lyn/icon.png"))
        );

        // Domain discovery skips github.com and honors CNAME / homepage / .lyn-icon.
        std::fs::write(
            dir.join("package.json"),
            r#"{"homepage":"https://github.com/user/repo"}"#,
        )
        .unwrap();
        assert_eq!(project_icon::find_project_url(&dir), None);
        std::fs::write(dir.join("CNAME"), "knipsmig.dk\n").unwrap();
        assert_eq!(
            project_icon::find_project_url(&dir),
            Some("https://knipsmig.dk".into())
        );
        std::fs::write(
            dir.join(".lyn-icon"),
            "https://odiary.app/apple-touch-icon.png\n",
        )
        .unwrap();
        assert_eq!(
            project_icon::find_project_url(&dir),
            Some("https://odiary.app/apple-touch-icon.png".into())
        );

        // Backdrop classification for full-bleed vs transparent cutout icons
        let side = 64;
        let full_red: Vec<u8> = [200u8, 40, 40, 255].repeat(side * side);
        let (bg, uv) = project_icon::classify_project_icon(&full_red, side);
        assert_eq!(bg, egui::Color32::from_rgb(200, 40, 40));
        assert_eq!(uv.min, egui::pos2(0.0, 0.0));

        let mut white_cutout = vec![0u8; side * side * 4];
        for y in 24..40 {
            for x in 24..40 {
                let i = (y * side + x) * 4;
                white_cutout[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
        let (bg, _) = project_icon::classify_project_icon(&white_cutout, side);
        assert_eq!(bg, egui::Color32::from_rgb(30, 34, 42));

        // Shaped teal cutout (like a camera silhouette touching inner edges but with
        // transparent top corners): must NOT be mistaken for a squircle, and sits on white.
        let mut teal_camera = vec![0u8; side * side * 4];
        for y in 10..56 {
            for x in 8..56 {
                let in_top_corner = y < 18 && !(20..44).contains(&x);
                if !in_top_corner {
                    let i = (y * side + x) * 4;
                    teal_camera[i..i + 4].copy_from_slice(&[33, 158, 188, 255]);
                }
            }
        }
        let (bg, uv) = project_icon::classify_project_icon(&teal_camera, side);
        assert_eq!(bg, egui::Color32::from_rgb(248, 250, 252));
        assert_eq!(uv.min, egui::pos2(0.0, 0.0));

        // Real macOS squircle (opaque inner square with transparent 10% outer margin).
        let mut squircle = vec![0u8; side * side * 4];
        for y in 8..56 {
            for x in 8..56 {
                let i = (y * side + x) * 4;
                squircle[i..i + 4].copy_from_slice(&[34, 48, 66, 255]);
            }
        }
        let (bg, uv) = project_icon::classify_project_icon(&squircle, side);
        assert_eq!(bg, egui::Color32::from_rgb(34, 48, 66));
        assert_eq!(uv, ICON_BODY_UV);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn new_tab_animation_unfolds_smoothly_without_jumping_existing_tabs() {
        assert_eq!(header::tab_open_ease(0.0), 0.0);
        assert!((header::tab_open_ease(TAB_ANIMATION * 0.5) - 0.875).abs() < 1e-5);
        assert_eq!(header::tab_open_ease(TAB_ANIMATION), 1.0);

        // Spacious track (1 -> 2 tabs): existing tab stays at 200, new tab unfolds 1 -> 200.
        let (base_start, w_start) = header::tab_slot_widths(800.0, &[1.0, 0.0]);
        assert_eq!(base_start, 200.0);
        assert_eq!(w_start, vec![200.0, 1.0]);
        let (base_mid, w_mid) = header::tab_slot_widths(800.0, &[1.0, 0.5]);
        assert_eq!(base_mid, 200.0);
        assert_eq!(w_mid, vec![200.0, 100.0]);

        // Full track (5 -> 6 tabs): existing tabs start at exact 5-tab width (zero jump)
        // and compress in lockstep with the unfolding 6th tab.
        let (_, settled_5) = header::tab_slot_widths(800.0, &[1.0; 5]);
        let (_, opening_0) = header::tab_slot_widths(800.0, &[1.0, 1.0, 1.0, 1.0, 1.0, 0.0]);
        assert!((settled_5[0] - opening_0[0]).abs() < 1e-4);
        let (_, opening_half) = header::tab_slot_widths(800.0, &[1.0, 1.0, 1.0, 1.0, 1.0, 0.5]);
        assert!(opening_half[0] < settled_5[0]);
        assert!((opening_half[5] - opening_half[0] * 0.5).abs() < 1e-4);
        let (_, settled_6) = header::tab_slot_widths(800.0, &[1.0; 6]);
        assert!(settled_6[0] < opening_half[0]);
    }

    #[test]
    fn program_skips_environment_and_wrappers_and_drops_the_path() {
        assert_eq!(program("claude --resume"), Some("claude"));
        assert_eq!(program("FOO=1 sudo /usr/bin/vim x.txt"), Some("vim"));
        assert_eq!(
            program("sudo -E -u root /usr/bin/python3 app.py"),
            Some("python3")
        );
        assert_eq!(program("env -u FOO BAR=1 ruby server.rb"), Some("ruby"));
        assert_eq!(program("bundle exec rails s"), Some("rails"));
        assert_eq!(program("bundle install"), Some("bundle"));
        assert_eq!(program("uv run pytest -q"), Some("pytest"));
        assert_eq!(program("uv sync"), Some("uv"));
        assert_eq!(program("npx -y vite --port 3000"), Some("vite"));
        assert_eq!(program("rvm use 3.3"), Some("rvm"));
        assert_eq!(program("rvm do ruby app.rb"), Some("ruby"));
        assert_eq!(
            program("mise exec -- python3.12 main.py"),
            Some("python3.12")
        );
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

    #[test]
    fn format_cross_check_prepends_prefix_only_when_non_empty() {
        assert_eq!(
            format_cross_check("Another AI said:", "Use SQLite."),
            "Another AI said:\n\nUse SQLite."
        );
        assert_eq!(format_cross_check("   ", "Use SQLite."), "Use SQLite.");
        assert_eq!(format_cross_check("", "Use SQLite."), "Use SQLite.");
    }
}
