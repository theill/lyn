//! Lazy native UI bridge. SwiftUI loads only when Settings or Commands first opens.
use crate::tab_style::TabStyle;
use eframe::egui;
use lyn::settings::Settings;
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::OnceLock,
};

// Settings cross as config.toml's fields in JSON (lyn::settings::Settings).
type Save = extern "C" fn(*const c_char) -> i32;
type Act = extern "C" fn(i32);
type Show = unsafe extern "C" fn(*const c_char, Save, Act);
type Sync = unsafe extern "C" fn(*const c_char);
type Palette = unsafe extern "C" fn(*const c_char, extern "C" fn(i32));
type TabEditor = unsafe extern "C" fn(*const c_char, extern "C" fn(u64, *const c_char, i32));
type OutputViewer = unsafe extern "C" fn(*const c_char, extern "C" fn()) -> i32;
pub struct TabEdit {
    pub id: u64,
    pub style: Option<TabStyle>,
}
struct Library {
    tab_editor: TabEditor,
    output_viewer: Option<OutputViewer>,
    palette: Palette,
    show: Show,
    sync: Sync,
    update_status: Option<Sync>,
}
struct Bridge {
    pending: Option<Settings>,
    palette_event: Option<i32>,
    tab_edit: Option<TabEdit>,
    output_viewer_closed: bool,
    /// Settings › Language › Restart Lyn was pressed.
    restart: bool,
    /// Settings › General › Check for Updates was pressed.
    check_updates: bool,
    /// Settings › General › Install and Restart was pressed.
    install_update: bool,
    /// Settings › General › Later was pressed.
    dismiss_update: bool,
    ctx: Option<egui::Context>,
}
static BRIDGE: Mutex<Bridge> = Mutex::new(Bridge {
    pending: None,
    palette_event: None,
    tab_edit: None,
    output_viewer_closed: false,
    restart: false,
    check_updates: false,
    install_update: false,
    dismiss_update: false,
    ctx: None,
});
static LIBRARY: OnceLock<Result<Library, String>> = OnceLock::new();

/// Opens one of Lyn's native libraries: from the app bundle's Frameworks folder, or
/// from the Cargo build output for `cargo run`. The handle stays loaded for the process
/// lifetime because AppKit and SwiftUI retain its objects.
pub fn open_library(file: &str, build_path: &str) -> Result<*mut c_void, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let directory = executable
        .parent()
        .ok_or("Cannot locate Lyn's executable")?;
    let path = if directory.file_name().is_some_and(|name| name == "MacOS") {
        directory.join("../Frameworks").join(file)
    } else {
        std::path::PathBuf::from(build_path)
    };
    let path = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: Loads our own bundled library; dlerror is read on the same thread.
    unsafe {
        let handle = libc::dlopen(path.as_ptr(), libc::RTLD_LOCAL | libc::RTLD_LAZY);
        if handle.is_null() {
            let error = libc::dlerror();
            return Err(if error.is_null() {
                format!("Could not load {file}")
            } else {
                CStr::from_ptr(error).to_string_lossy().into_owned()
            });
        }
        Ok(handle)
    }
}

fn library() -> Result<&'static Library, String> {
    LIBRARY
        .get_or_init(|| {
            let handle = open_library("libLynSettings.dylib", env!("LYN_SETTINGS_LIBRARY"))?;
            // SAFETY: The C ABI is defined in native/Settings.swift and friends.
            unsafe {
                let show = libc::dlsym(handle, c"lyn_settings_show".as_ptr());
                let sync = libc::dlsym(handle, c"lyn_settings_sync".as_ptr());
                let palette = libc::dlsym(handle, c"lyn_palette_show".as_ptr());
                let tab_editor = libc::dlsym(handle, c"lyn_tab_editor_show".as_ptr());
                let output_viewer = libc::dlsym(handle, c"lyn_output_viewer_show".as_ptr());
                let update_status = libc::dlsym(handle, c"lyn_settings_update_status".as_ptr());
                if show.is_null() || sync.is_null() || palette.is_null() || tab_editor.is_null() {
                    return Err("Native Settings is missing its interface".into());
                }

                Ok(Library {
                    tab_editor: std::mem::transmute::<*mut c_void, TabEditor>(tab_editor),
                    output_viewer: (!output_viewer.is_null())
                        .then(|| std::mem::transmute::<*mut c_void, OutputViewer>(output_viewer)),
                    palette: std::mem::transmute::<*mut c_void, Palette>(palette),
                    show: std::mem::transmute::<*mut c_void, Show>(show),
                    sync: std::mem::transmute::<*mut c_void, Sync>(sync),
                    update_status: (!update_status.is_null())
                        .then(|| std::mem::transmute::<*mut c_void, Sync>(update_status)),
                })
            }
        })
        .as_ref()
        .map_err(Clone::clone)
}

fn to_json(settings: &Settings) -> Result<CString, String> {
    let text = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    CString::new(text).map_err(|_| "Settings contain a null byte".into())
}

pub fn show(settings: &Settings, ctx: &egui::Context) -> Result<(), String> {
    let library = library()?;
    let json = to_json(settings)?;
    BRIDGE.lock().ctx = Some(ctx.clone());
    // SAFETY: Called by the main-thread UI; Swift copies the string before returning.
    unsafe { (library.show)(json.as_ptr(), save, act) }
    Ok(())
}

pub fn sync(settings: &Settings) {
    let Some(Ok(library)) = LIBRARY.get() else {
        return;
    };
    let Ok(json) = to_json(settings) else {
        return;
    };
    // SAFETY: Same main-thread, synchronous string-copy contract as show().
    unsafe { (library.sync)(json.as_ptr()) }
}

/// Pushes live update-check status into the native Settings window if it is loaded.
pub fn sync_update_status(state: &str, detail: Option<&str>) {
    let Some(Ok(library)) = LIBRARY.get() else {
        return;
    };
    let Some(update_status) = library.update_status else {
        return;
    };
    let json = serde_json::json!({ "state": state, "detail": detail }).to_string();
    let Ok(json) = CString::new(json) else {
        return;
    };
    // SAFETY: Same main-thread, synchronous string-copy contract as sync().
    unsafe { update_status(json.as_ptr()) }
}

extern "C" fn save(json: *const c_char) -> i32 {
    if json.is_null() {
        return 0;
    }
    // SAFETY: Swift's withCString keeps this valid for the entire synchronous callback.
    let Ok(json) = (unsafe { CStr::from_ptr(json) }).to_str() else {
        return 0;
    };
    // Fields Swift doesn't know (a newer config.toml) keep their saved values.
    let saved = Settings::load().unwrap_or_default();
    let Ok(serde_json::Value::Object(mut fields)) = serde_json::to_value(&saved) else {
        return 0;
    };
    let Ok(serde_json::Value::Object(changes)) = serde_json::from_str::<serde_json::Value>(json)
    else {
        return 0;
    };
    fields.extend(changes);
    let Ok(mut settings) = serde_json::from_value::<Settings>(serde_json::Value::Object(fields))
    else {
        return 0;
    };
    if settings.shell.trim().is_empty()
        || !settings.font_size.is_finite()
        || !(10.0..=28.0).contains(&settings.font_size)
        || !(100..=100_000).contains(&settings.scrollback)
    {
        return 0;
    }
    settings = settings.clamped();
    // Lyn writes the update time itself; Settings only shows it.
    settings.last_update_check = saved.last_update_check;
    if settings.save().is_err() {
        return 0;
    }
    let mut bridge = BRIDGE.lock();
    bridge.pending = Some(settings);
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
    1
}

pub fn take_update() -> Option<Settings> {
    BRIDGE.lock().pending.take()
}

pub fn show_palette(catalog: &str, ctx: &egui::Context) -> Result<(), String> {
    let library = library()?;
    let catalog = CString::new(catalog).map_err(|e| e.to_string())?;
    {
        let mut bridge = BRIDGE.lock();
        bridge.ctx = Some(ctx.clone());
        bridge.palette_event = None;
    }
    // SAFETY: The main-thread Swift entry point copies the catalog synchronously.
    unsafe {
        (library.palette)(catalog.as_ptr(), palette_event);
    }
    Ok(())
}

extern "C" fn palette_event(id: i32) {
    let mut bridge = BRIDGE.lock();
    bridge.palette_event = Some(id);
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
}

/// A button in Settings: 1 is Restart Lyn (Language), 2 is Check for Updates (General),
/// 3 is Install and Restart (General), 4 is Later (General).
extern "C" fn act(action: i32) {
    let mut bridge = BRIDGE.lock();
    match action {
        1 => bridge.restart = true,
        2 => bridge.check_updates = true,
        3 => bridge.install_update = true,
        4 => bridge.dismiss_update = true,
        _ => return,
    }
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
}

/// Whether Settings asked for an update check since the last call.
pub fn take_check_updates() -> bool {
    std::mem::take(&mut BRIDGE.lock().check_updates)
}

/// Whether Settings asked to install the available update since the last call.
pub fn take_install_update() -> bool {
    std::mem::take(&mut BRIDGE.lock().install_update)
}

/// Whether Settings dismissed the available-update banner since the last call.
pub fn take_dismiss_update() -> bool {
    std::mem::take(&mut BRIDGE.lock().dismiss_update)
}

/// Whether Settings asked Lyn to restart (to switch language) since the last call.
pub fn take_restart() -> bool {
    std::mem::take(&mut BRIDGE.lock().restart)
}

pub fn take_palette_event() -> Option<i32> {
    BRIDGE.lock().palette_event.take()
}

pub fn show_tab_editor(data: &str, ctx: &egui::Context) -> Result<(), String> {
    let library = library()?;
    let data = CString::new(data).map_err(|e| e.to_string())?;
    {
        let mut bridge = BRIDGE.lock();
        bridge.ctx = Some(ctx.clone());
        bridge.tab_edit = None;
    }
    // SAFETY: Main-thread Swift entry point copies the JSON before returning.
    unsafe {
        (library.tab_editor)(data.as_ptr(), tab_edit);
    }
    Ok(())
}
extern "C" fn tab_edit(id: u64, name: *const c_char, color: i32) {
    let style = if name.is_null() {
        None
    } else {
        // SAFETY: Swift's withCString keeps the name alive during this callback.
        Some(TabStyle::new(
            &unsafe { CStr::from_ptr(name) }.to_string_lossy(),
            color,
        ))
    };
    let mut bridge = BRIDGE.lock();
    bridge.tab_edit = Some(TabEdit { id, style });
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
}
pub fn take_tab_edit() -> Option<TabEdit> {
    BRIDGE.lock().tab_edit.take()
}

pub fn show_output_viewer(data: &str, ctx: &egui::Context) -> Result<bool, String> {
    let library = library()?;
    let Some(show) = library.output_viewer else {
        return Ok(false);
    };
    let data = CString::new(data).map_err(|e| e.to_string())?;
    {
        let mut bridge = BRIDGE.lock();
        bridge.ctx = Some(ctx.clone());
        bridge.output_viewer_closed = false;
    }
    // SAFETY: Main-thread Swift entry point copies the JSON before returning.
    Ok(unsafe { show(data.as_ptr(), output_viewer_closed) != 0 })
}

extern "C" fn output_viewer_closed() {
    let mut bridge = BRIDGE.lock();
    bridge.output_viewer_closed = true;
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
}

pub fn take_output_viewer_closed() -> bool {
    std::mem::take(&mut BRIDGE.lock().output_viewer_closed)
}
