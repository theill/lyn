//! The macOS menu bar. native/Menu.swift builds it from the layout below and sends
//! chosen items back here; the actions run through the app's dispatcher. The library
//! links AppKit only, and loads after the first frame so startup isn't delayed.
use crate::{app::Action, layout::Direction};
use eframe::egui;
use lyn::i18n::t;
use lyn::settings::Appearance;
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::OnceLock,
};

#[derive(Clone, Copy)]
enum Item {
    /// A Lyn action. `role` is "copy" or "paste" for the Edit items.
    Run {
        title: &'static str,
        key: &'static str,
        mods: &'static [&'static str],
        action: Action,
        role: Option<&'static str>,
    },
    /// An AppKit action sent along the responder chain.
    Native {
        title: &'static str,
        selector: &'static str,
        key: &'static str,
        mods: &'static [&'static str],
    },
    Separator,
    Services,
}
const CMD: &[&str] = &["cmd"];
const CMD_SHIFT: &[&str] = &["cmd", "shift"];
const CMD_ALT: &[&str] = &["cmd", "alt"];
const NONE: &[&str] = &[];
const fn run(
    title: &'static str,
    key: &'static str,
    mods: &'static [&'static str],
    action: Action,
) -> Item {
    Item::Run {
        title,
        key,
        mods,
        action,
        role: None,
    }
}
const fn native(
    title: &'static str,
    selector: &'static str,
    key: &'static str,
    mods: &'static [&'static str],
) -> Item {
    Item::Native {
        title,
        selector,
        key,
        mods,
    }
}
struct Menu {
    title: &'static str,
    role: Option<&'static str>,
    items: &'static [Item],
}
const MENUS: &[Menu] = &[
    Menu {
        title: "Lyn",
        role: None,
        items: &[
            native("About Lyn", "orderFrontStandardAboutPanel:", "", NONE),
            run("Check for Updates…", "", NONE, Action::CheckForUpdates),
            Item::Separator,
            run("Settings…", ",", CMD, Action::Preferences),
            Item::Separator,
            Item::Services,
            Item::Separator,
            native("Hide Lyn", "hide:", "h", CMD),
            native("Hide Others", "hideOtherApplications:", "h", CMD_ALT),
            native("Show All", "unhideAllApplications:", "", NONE),
            Item::Separator,
            run("Quit Lyn", "q", CMD, Action::Quit),
        ],
    },
    Menu {
        title: "Shell",
        role: None,
        items: &[
            run("New Tab", "t", CMD, Action::NewTab),
            run("New Window", "n", CMD, Action::NewWindow),
            Item::Separator,
            run("Open Workspace…", "o", CMD, Action::OpenWorkspace),
            run("Save Workspace As…", "s", CMD_SHIFT, Action::SaveWorkspace),
            Item::Separator,
            run("Split Right", "d", CMD, Action::SplitRight),
            run("Split Below", "d", CMD_SHIFT, Action::SplitBelow),
            Item::Separator,
            run("Sync Panes", "i", CMD_SHIFT, Action::SyncPanes),
            run(
                "Send Answer to Other Pane",
                "e",
                CMD_SHIFT,
                Action::SendOutput,
            ),
            run("Copy Last Output", "", NONE, Action::CopyOutput),
            Item::Separator,
            run("Close Pane", "w", CMD, Action::ClosePane),
        ],
    },
    Menu {
        title: "Edit",
        role: None,
        items: &[
            Item::Run {
                title: "Copy",
                key: "c",
                mods: CMD,
                action: Action::Copy,
                role: Some("copy"),
            },
            Item::Run {
                title: "Paste",
                key: "v",
                mods: CMD,
                action: Action::Paste,
                role: Some("paste"),
            },
            Item::Separator,
            run("Find…", "f", CMD, Action::Find),
            Item::Separator,
            run("Clear Screen", "k", CMD, Action::Clear),
        ],
    },
    Menu {
        title: "View",
        role: None,
        items: &[
            run("Command Palette…", "p", CMD, Action::Palette),
            Item::Separator,
            run("Command Journal", "h", CMD_SHIFT, Action::History),
            run("Git Pane", "g", CMD, Action::GitPane),
            Item::Separator,
            run("Bigger Text", "+", CMD, Action::ZoomIn),
            run("Smaller Text", "-", CMD, Action::ZoomOut),
            run("Actual Size", "0", CMD, Action::ResetZoom),
            Item::Separator,
            native(
                "Enter Full Screen",
                "toggleFullScreen:",
                "f",
                &["cmd", "ctrl"],
            ),
        ],
    },
    Menu {
        title: "Window",
        role: Some("window"),
        items: &[
            native("Minimize", "performMiniaturize:", "m", CMD),
            native("Zoom", "performZoom:", "", NONE),
            Item::Separator,
            run("Rename Tab…", "r", CMD_SHIFT, Action::EditTab),
            run("Previous Tab", "[", CMD_SHIFT, Action::PreviousTab),
            run("Next Tab", "]", CMD_SHIFT, Action::NextTab),
            Item::Separator,
            run(
                "Focus Pane Left",
                "left",
                CMD_ALT,
                Action::FocusPane(Direction::Left),
            ),
            run(
                "Focus Pane Right",
                "right",
                CMD_ALT,
                Action::FocusPane(Direction::Right),
            ),
            run(
                "Focus Pane Above",
                "up",
                CMD_ALT,
                Action::FocusPane(Direction::Up),
            ),
            run(
                "Focus Pane Below",
                "down",
                CMD_ALT,
                Action::FocusPane(Direction::Down),
            ),
            run("Grow Pane", "+", CMD_ALT, Action::GrowPane),
            run("Shrink Pane", "-", CMD_ALT, Action::ShrinkPane),
            run("Zoom Pane", "\r", CMD_SHIFT, Action::ZoomPane),
            Item::Separator,
            native("Bring All to Front", "arrangeInFront:", "", NONE),
        ],
    },
];

/// The menu layout as JSON for Swift, and the action behind each item's id.
fn layout() -> (serde_json::Value, Vec<Action>) {
    let mut actions = Vec::new();
    let menus = MENUS
        .iter()
        .map(|menu| {
            let items: Vec<_> = menu
                .items
                .iter()
                .map(|item| match *item {
                    Item::Run {
                        title,
                        key,
                        mods,
                        action,
                        role,
                    } => {
                        actions.push(action);
                        serde_json::json!({"title": t(title), "action": actions.len() - 1,
                            "key": key, "modifiers": mods, "role": role})
                    }
                    Item::Native {
                        title,
                        selector,
                        key,
                        mods,
                    } => serde_json::json!({"title": t(title), "selector": selector,
                        "key": key, "modifiers": mods}),
                    Item::Separator => serde_json::json!({"role": "separator"}),
                    Item::Services => {
                        serde_json::json!({"title": t("Services"), "role": "services"})
                    }
                })
                .collect();
            serde_json::json!({"title": t(menu.title), "role": menu.role, "items": items})
        })
        .collect();
    (serde_json::Value::Array(menus), actions)
}

type Install = unsafe extern "C" fn(*const c_char, extern "C" fn(i32, *const c_char)) -> i32;
type SetAppearance = unsafe extern "C" fn(i32);
type TitleBarDoubleClick = unsafe extern "C" fn();
type ProgramIcon = unsafe extern "C" fn(*const c_char, *const c_char, i32, *mut u8, *mut u8) -> i32;
type Notify = unsafe extern "C" fn(*const c_char, *const c_char, u64);
type TakeClick = unsafe extern "C" fn() -> u64;
type RenderEmoji = unsafe extern "C" fn(*const c_char, i32, i32, *mut u8) -> i32;
type DecodeImage = unsafe extern "C" fn(*const u8, usize, i32, i32, *mut u8) -> i32;
type PopupMenu = unsafe extern "C" fn(*const c_char, extern "C" fn(i32)) -> i32;
type SetTooltip = unsafe extern "C" fn(*const c_char, f64, f64, f64, f64);
type ShowDialog = unsafe extern "C" fn(*const c_char, extern "C" fn(*const c_char, i32)) -> i32;
type DismissDialog = unsafe extern "C" fn(*const c_char);
struct Library {
    set_appearance: SetAppearance,
    title_bar_double_click: TitleBarDoubleClick,
    program_icon: ProgramIcon,
    notify: Notify,
    take_click: TakeClick,
    render_emoji: RenderEmoji,
    decode_image: DecodeImage,
    popup_menu: Option<PopupMenu>,
    set_tooltip: Option<SetTooltip>,
    dialog_show: Option<ShowDialog>,
    dialog_dismiss: Option<DismissDialog>,
    /// Whether notifications play their sound (Settings › Notifications).
    notify_sound: Option<unsafe extern "C" fn(i32)>,
}
static NOTIFY_SOUND: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static LAST_TOOLTIP: Mutex<Option<(String, [i32; 4])>> = Mutex::new(None);
static LIBRARY: OnceLock<Library> = OnceLock::new();
static ACTIONS: OnceLock<Vec<Action>> = OnceLock::new();
struct Queue {
    events: Vec<(i32, Option<String>)>,
    popup: Option<i32>,
    dialog: Option<(String, i32)>,
    ctx: Option<egui::Context>,
}
static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    events: Vec::new(),
    popup: None,
    dialog: None,
    ctx: None,
});

/// Replaces winit's basic application menu with Lyn's. Call once, on the main thread.
pub fn install(ctx: &egui::Context) -> Result<(), String> {
    if LIBRARY.get().is_some() {
        return Ok(());
    }
    let handle =
        crate::native_settings::open_library("libLynMenu.dylib", env!("LYN_MENU_LIBRARY"))?;
    // SAFETY: Symbols from our bundled library, whose C ABI is defined in native/Menu.swift.
    let (
        install,
        set_appearance,
        title_bar_double_click,
        program_icon,
        notify,
        take_click,
        render_emoji,
        decode_image,
    ) = unsafe {
        let install = libc::dlsym(handle, c"lyn_menu_install".as_ptr());
        let appearance = libc::dlsym(handle, c"lyn_set_appearance".as_ptr());
        let double_click = libc::dlsym(handle, c"lyn_title_bar_double_click".as_ptr());
        let icon = libc::dlsym(handle, c"lyn_program_icon".as_ptr());
        let notify = libc::dlsym(handle, c"lyn_notify".as_ptr());
        let take_click = libc::dlsym(handle, c"lyn_take_notification_click".as_ptr());
        let emoji = libc::dlsym(handle, c"lyn_render_emoji".as_ptr());
        let decode = libc::dlsym(handle, c"lyn_decode_image".as_ptr());
        if install.is_null()
            || appearance.is_null()
            || double_click.is_null()
            || icon.is_null()
            || notify.is_null()
            || take_click.is_null()
            || emoji.is_null()
            || decode.is_null()
        {
            return Err("The menu library is missing its interface".into());
        }
        (
            std::mem::transmute::<*mut c_void, Install>(install),
            std::mem::transmute::<*mut c_void, SetAppearance>(appearance),
            std::mem::transmute::<*mut c_void, TitleBarDoubleClick>(double_click),
            std::mem::transmute::<*mut c_void, ProgramIcon>(icon),
            std::mem::transmute::<*mut c_void, Notify>(notify),
            std::mem::transmute::<*mut c_void, TakeClick>(take_click),
            std::mem::transmute::<*mut c_void, RenderEmoji>(emoji),
            std::mem::transmute::<*mut c_void, DecodeImage>(decode),
        )
    };
    let (json, actions) = layout();
    let json = CString::new(json.to_string()).map_err(|e| e.to_string())?;
    QUEUE.lock().ctx = Some(ctx.clone());
    let _ = ACTIONS.set(actions);
    // SAFETY: Main thread; Swift decodes the JSON before returning.
    if unsafe { install(json.as_ptr(), menu_event) } == 0 {
        return Err("The menu layout was rejected".into());
    }
    // SAFETY: Optional symbols from our own library; checked for null before use.
    let (notify_sound, popup_menu, set_tooltip, dialog_show, dialog_dismiss) = unsafe {
        let sound = libc::dlsym(handle, c"lyn_notify_sound".as_ptr());
        let popup = libc::dlsym(handle, c"lyn_popup_menu".as_ptr());
        let tooltip = libc::dlsym(handle, c"lyn_tooltip_set".as_ptr());
        let dialog_show = libc::dlsym(handle, c"lyn_dialog_show".as_ptr());
        let dialog_dismiss = libc::dlsym(handle, c"lyn_dialog_dismiss".as_ptr());
        (
            (!sound.is_null())
                .then(|| std::mem::transmute::<*mut c_void, unsafe extern "C" fn(i32)>(sound)),
            (!popup.is_null()).then(|| std::mem::transmute::<*mut c_void, PopupMenu>(popup)),
            (!tooltip.is_null()).then(|| std::mem::transmute::<*mut c_void, SetTooltip>(tooltip)),
            (!dialog_show.is_null())
                .then(|| std::mem::transmute::<*mut c_void, ShowDialog>(dialog_show)),
            (!dialog_dismiss.is_null())
                .then(|| std::mem::transmute::<*mut c_void, DismissDialog>(dialog_dismiss)),
        )
    };
    let _ = LIBRARY.set(Library {
        notify_sound,
        popup_menu,
        set_tooltip,
        dialog_show,
        dialog_dismiss,
        set_appearance,
        title_bar_double_click,
        program_icon,
        notify,
        take_click,
        render_emoji,
        decode_image,
    });
    Ok(())
}

extern "C" fn menu_event(id: i32, text: *const c_char) {
    let text = (!text.is_null())
        // SAFETY: Swift's withCString keeps the text alive during this callback.
        .then(|| {
            unsafe { CStr::from_ptr(text) }
                .to_string_lossy()
                .into_owned()
        });
    let mut queue = QUEUE.lock();
    queue.events.push((id, text));
    if let Some(ctx) = &queue.ctx {
        ctx.request_repaint();
    }
}

extern "C" fn popup_event(id: i32) {
    let mut queue = QUEUE.lock();
    queue.popup = Some(id);
    if let Some(ctx) = &queue.ctx {
        ctx.request_repaint();
    }
}

extern "C" fn dialog_event(id: *const c_char, result: i32) {
    let id = if id.is_null() {
        String::new()
    } else {
        // SAFETY: Swift's withCString keeps `id` valid during this callback.
        unsafe { CStr::from_ptr(id) }.to_string_lossy().into_owned()
    };
    let mut queue = QUEUE.lock();
    queue.dialog = Some((id, result));
    if let Some(ctx) = &queue.ctx {
        ctx.request_repaint();
    }
}

/// Shows a native macOS NSAlert sheet described by JSON. Returns true when scheduled.
pub fn show_dialog(json: &str, ctx: &egui::Context) -> bool {
    let Some(show) = LIBRARY.get().and_then(|l| l.dialog_show) else {
        return false;
    };
    let Ok(json) = CString::new(json) else {
        return false;
    };
    {
        let mut queue = QUEUE.lock();
        queue.ctx = Some(ctx.clone());
        queue.dialog = None;
    }
    // SAFETY: Main thread; Swift decodes the JSON synchronously before returning.
    unsafe { show(json.as_ptr(), dialog_event) != 0 }
}

/// Programmatically dismisses the active native dialog if its id matches (or any when `None`).
pub fn dismiss_dialog(id: Option<&str>) {
    let Some(dismiss) = LIBRARY.get().and_then(|l| l.dialog_dismiss) else {
        return;
    };
    let c_id = id.and_then(|s| CString::new(s).ok());
    // SAFETY: Main thread; pointer is null or a valid C string for the call.
    unsafe { dismiss(c_id.as_ref().map_or(std::ptr::null(), |s| s.as_ptr())) }
}

/// The result of the last native dialog: `(id, code)` where `1` = confirmed, `0` = cancelled,
/// `-1` = dismissed programmatically.
pub fn take_dialog_event() -> Option<(String, i32)> {
    QUEUE.lock().dialog.take()
}

/// Shows a native macOS popup menu described by JSON at the mouse location.
pub fn show_popup(json: &str, ctx: &egui::Context) -> bool {
    let Some(popup) = LIBRARY.get().and_then(|l| l.popup_menu) else {
        return false;
    };
    let Ok(json) = CString::new(json) else {
        return false;
    };
    {
        let mut queue = QUEUE.lock();
        queue.ctx = Some(ctx.clone());
        queue.popup = None;
    }
    // SAFETY: Main thread; Swift decodes the JSON synchronously before returning.
    unsafe { popup(json.as_ptr(), popup_event) != 0 }
}

/// The item id chosen from the last native popup menu (`-1` if dismissed).
pub fn take_popup_event() -> Option<i32> {
    QUEUE.lock().popup.take()
}

/// Updates the native macOS tooltip for the hovered element (or clears it with `None`).
/// Only crosses FFI when the text or rounded anchor rectangle changes.
pub fn set_tooltip(tip: Option<(&str, egui::Rect)>) {
    let Some(set) = LIBRARY.get().and_then(|l| l.set_tooltip) else {
        return;
    };
    let next = tip.and_then(|(text, rect)| {
        (!text.is_empty()).then(|| {
            (
                text.to_owned(),
                [
                    rect.min.x.round() as i32,
                    rect.min.y.round() as i32,
                    rect.width().round() as i32,
                    rect.height().round() as i32,
                ],
            )
        })
    });
    let mut last = LAST_TOOLTIP.lock();
    if *last == next {
        return;
    }
    *last = next.clone();
    drop(last);
    match next {
        Some((text, [x, y, w, h])) => {
            if let Ok(c_text) = CString::new(text) {
                // SAFETY: Main thread; Swift copies the string before returning.
                unsafe { set(c_text.as_ptr(), x as f64, y as f64, w as f64, h as f64) }
            }
        }
        None => {
            // SAFETY: Main thread; null clears any active or scheduled tooltip.
            unsafe { set(std::ptr::null(), 0.0, 0.0, 0.0, 0.0) }
        }
    }
}

/// Menu items chosen since the last frame, with the pasteboard text for Paste.
pub fn take_events() -> Vec<(Action, Option<String>)> {
    let events = std::mem::take(&mut QUEUE.lock().events);
    let Some(actions) = ACTIONS.get() else {
        return Vec::new();
    };
    events
        .into_iter()
        .filter_map(|(id, text)| Some((*actions.get(usize::try_from(id).ok()?)?, text)))
        .collect()
}

/// Gives native windows and panels the same appearance as the terminal.
pub fn set_appearance(appearance: Appearance) {
    if let Some(library) = LIBRARY.get() {
        // SAFETY: Main thread, plain integer argument.
        unsafe { (library.set_appearance)(appearance.code()) }
    }
}

/// Zooms, fills or minimizes the window, as macOS is set to do when you double-click
/// a title bar.
/// Whether the native library that looks up program icons has loaded; it loads just
/// after the first frame.
pub fn icons_ready() -> bool {
    LIBRARY.get().is_some()
}

/// A resolved program icon ready for texture upload.
pub enum ProgramIconData {
    /// An opaque macOS `.app` or user image icon: sample its background and crop margins.
    Image(Vec<u8>),
    /// A built-in transparent vector badge with its curated tile background RGB.
    Badge {
        pixels: Vec<u8>,
        background: [u8; 3],
    },
}

/// The real icon of the program `name` (its executable at `path`, if known) as
/// `size`×`size` premultiplied RGBA pixels, or `None` when it has none.
pub fn program_icon(name: &str, path: &str, size: usize) -> Option<ProgramIconData> {
    let library = LIBRARY.get()?;
    let (name, path) = (CString::new(name).ok()?, CString::new(path).ok()?);
    let mut pixels = vec![0u8; size * size * 4];
    let mut bg = [0u8; 3];
    // SAFETY: Main thread; Swift writes exactly size × size × 4 bytes into `pixels`
    // and (when returning 2) 3 RGB bytes into `bg`.
    let kind = unsafe {
        (library.program_icon)(
            name.as_ptr(),
            path.as_ptr(),
            size as i32,
            pixels.as_mut_ptr(),
            bg.as_mut_ptr(),
        )
    };
    match kind {
        1 => Some(ProgramIconData::Image(pixels)),
        2 => Some(ProgramIconData::Badge {
            pixels,
            background: bg,
        }),
        _ => None,
    }
}

/// Whether the notifications Lyn posts from now on play a sound.
pub fn set_notification_sound(on: bool) {
    NOTIFY_SOUND.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Posts a macOS notification for `pane`; clicking it brings Lyn forward on that pane.
pub fn notify(title: &str, body: &str, pane: u64) {
    let Some(library) = LIBRARY.get() else {
        return;
    };
    let (Ok(title), Ok(body)) = (CString::new(title), CString::new(body)) else {
        return;
    };
    let sound = NOTIFY_SOUND.load(std::sync::atomic::Ordering::Relaxed);
    // SAFETY: Main thread; Swift copies both strings before returning.
    unsafe {
        if let Some(set_sound) = library.notify_sound {
            set_sound(i32::from(sound));
        }
        (library.notify)(title.as_ptr(), body.as_ptr(), pane)
    }
}

/// `text` drawn in colour by Apple Color Emoji, `width`×`height` premultiplied RGBA.
pub fn render_emoji(text: &str, width: usize, height: usize) -> Option<Vec<u8>> {
    let library = LIBRARY.get()?;
    let text = CString::new(text).ok()?;
    let mut pixels = vec![0u8; width * height * 4];
    // SAFETY: Main thread; Swift writes exactly width × height × 4 bytes into `pixels`.
    let drawn = unsafe {
        (library.render_emoji)(
            text.as_ptr(),
            width as i32,
            height as i32,
            pixels.as_mut_ptr(),
        )
    };
    (drawn != 0).then_some(pixels)
}

/// An image's bytes decoded by macOS into `width`×`height` premultiplied RGBA.
pub fn decode_image(bytes: &[u8], width: usize, height: usize) -> Option<Vec<u8>> {
    let library = LIBRARY.get()?;
    let mut pixels = vec![0u8; width * height * 4];
    // SAFETY: Main thread; Swift reads `bytes` and writes exactly width × height × 4.
    let drawn = unsafe {
        (library.decode_image)(
            bytes.as_ptr(),
            bytes.len(),
            width as i32,
            height as i32,
            pixels.as_mut_ptr(),
        )
    };
    (drawn != 0).then_some(pixels)
}

/// The pane of a notification you clicked since the last call.
pub fn take_notification_click() -> Option<u64> {
    let library = LIBRARY.get()?;
    // SAFETY: Main thread, no arguments.
    let pane = unsafe { (library.take_click)() };
    (pane != 0).then_some(pane)
}

pub fn title_bar_double_click() {
    if let Some(library) = LIBRARY.get() {
        // SAFETY: Main thread, no arguments.
        unsafe { (library.title_bar_double_click)() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_menu_action_has_an_id_and_keys_are_unique() {
        let (json, actions) = layout();
        let mut ids = Vec::new();
        let mut shortcuts = std::collections::HashSet::new();
        for menu in json.as_array().unwrap() {
            for item in menu["items"].as_array().unwrap() {
                if let Some(id) = item["action"].as_u64() {
                    ids.push(id as usize);
                }
                if let Some(key) = item["key"].as_str().filter(|k| !k.is_empty()) {
                    let mods = item["modifiers"].to_string();
                    assert!(
                        shortcuts.insert((key.to_owned(), mods)),
                        "{key} is used twice in the menu bar"
                    );
                }
            }
        }
        assert_eq!(ids, (0..actions.len()).collect::<Vec<_>>());
    }
}
