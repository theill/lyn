//! Every command Lyn has, its shortcuts and the catalog the palette shows.

use super::*;
use lyn::i18n::t;

impl Direction {
    pub(super) fn shortcut(key: Key, modifiers: egui::Modifiers) -> Option<Self> {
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
    NewWindow,
    CheckForUpdates,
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
    SyncPanes,
    SendOutput,
    SendOutputRaw,
    CopyOutput,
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
    pub(super) fn resize_shortcut(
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

    pub(super) fn tab_shortcut(key: Key, modifiers: egui::Modifiers) -> Option<Self> {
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
pub(super) const ACTIONS: &[(&str, &str, Action)] = &[
    ("New tab", "⌘T", Action::NewTab),
    ("New window", "⌘N", Action::NewWindow),
    ("Check for updates…", "", Action::CheckForUpdates),
    ("Open workspace…", "⌘O", Action::OpenWorkspace),
    ("Save workspace as…", "⌘⇧S", Action::SaveWorkspace),
    ("Rename tab", "⌘⇧R", Action::EditTab),
    ("Split right", "⌘D", Action::SplitRight),
    ("Split below", "⌘⇧D", Action::SplitBelow),
    ("Close pane", "⌘W", Action::ClosePane),
    ("Toggle command journal", "⌘⇧H", Action::History),
    ("Find in scrollback", "⌘F", Action::Find),
    ("Git details", "⌘G", Action::GitPane),
    ("Sync panes in tab", "⌘⇧I", Action::SyncPanes),
    ("Send answer to other pane", "⌘⇧E", Action::SendOutput),
    ("Send output without prefix", "", Action::SendOutputRaw),
    ("Copy last output", "", Action::CopyOutput),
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
pub(super) fn command_catalog() -> Result<String, serde_json::Error> {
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
                Action::NewWindow => ("Workspace", "macwindow.badge.plus", "open another window"),
                Action::CheckForUpdates => (
                    "Lyn",
                    "arrow.down.circle",
                    "update upgrade new version release",
                ),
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
                Action::SyncPanes => (
                    "Panes",
                    "arrow.triangle.2.circlepath",
                    "sync broadcast input mirror type all panes dual ai compare",
                ),
                Action::SendOutput => (
                    "Panes",
                    "arrow.up.right.square",
                    "send answer output cross check compare handoff other pane ai",
                ),
                Action::SendOutputRaw => (
                    "Panes",
                    "arrow.up.right",
                    "send raw output without prefix paste other pane",
                ),
                Action::CopyOutput => (
                    "Tools",
                    "doc.on.doc",
                    "copy last output answer response clipboard",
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
            // The English title and keywords stay searchable in every language.
            serde_json::json!({"id":id, "title":t(title), "shortcut":shortcut,
            "category":t(category), "symbol":symbol, "keywords":format!("{keywords} {title}")})
        })
        .collect();
    serde_json::to_string(&commands)
}
