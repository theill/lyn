//! Lazy native UI bridge. SwiftUI loads only when Settings or Commands first opens.
use crate::tab_style::TabStyle;
use eframe::egui;
use lyn::settings::{Appearance, Settings};
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    sync::OnceLock,
};

type Save = extern "C" fn(f64, u64, *const c_char, i32, i32, i32) -> i32;
type Show = unsafe extern "C" fn(f64, u64, *const c_char, i32, i32, i32, Save);
type Sync = unsafe extern "C" fn(f64, u64, *const c_char, i32, i32, i32);
type Palette = unsafe extern "C" fn(*const c_char, extern "C" fn(i32));
type TabEditor = unsafe extern "C" fn(*const c_char, extern "C" fn(u64, *const c_char, i32));
type OnRestart = unsafe extern "C" fn(extern "C" fn());
pub struct TabEdit {
    pub id: u64,
    pub style: Option<TabStyle>,
}
struct Library {
    tab_editor: TabEditor,
    palette: Palette,
    show: Show,
    sync: Sync,
}
struct Bridge {
    pending: Option<Settings>,
    palette_event: Option<i32>,
    tab_edit: Option<TabEdit>,
    /// Settings › Language › Restart Lyn was pressed.
    restart: bool,
    ctx: Option<egui::Context>,
}
static BRIDGE: Mutex<Bridge> = Mutex::new(Bridge {
    pending: None,
    palette_event: None,
    tab_edit: None,
    restart: false,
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
                if show.is_null() || sync.is_null() || palette.is_null() || tab_editor.is_null() {
                    return Err("Native Settings is missing its interface".into());
                }
                let on_restart = libc::dlsym(handle, c"lyn_settings_on_restart".as_ptr());
                if !on_restart.is_null() {
                    std::mem::transmute::<*mut c_void, OnRestart>(on_restart)(restart_requested);
                }
                Ok(Library {
                    tab_editor: std::mem::transmute::<*mut c_void, TabEditor>(tab_editor),
                    palette: std::mem::transmute::<*mut c_void, Palette>(palette),
                    show: std::mem::transmute::<*mut c_void, Show>(show),
                    sync: std::mem::transmute::<*mut c_void, Sync>(sync),
                })
            }
        })
        .as_ref()
        .map_err(Clone::clone)
}

pub fn show(settings: &Settings, ctx: &egui::Context) -> Result<(), String> {
    let library = library()?;
    let shell =
        CString::new(settings.shell.as_str()).map_err(|_| "Shell path contains a null byte")?;
    BRIDGE.lock().ctx = Some(ctx.clone());
    // SAFETY: Called by the main-thread UI; Swift copies the string before returning.
    unsafe {
        (library.show)(
            settings.font_size as f64,
            settings.scrollback as u64,
            shell.as_ptr(),
            i32::from(settings.show_history),
            i32::from(settings.option_as_alt),
            settings.appearance.code(),
            save,
        );
    }
    Ok(())
}

pub fn sync(settings: &Settings) {
    let Some(Ok(library)) = LIBRARY.get() else {
        return;
    };
    let Ok(shell) = CString::new(settings.shell.as_str()) else {
        return;
    };
    // SAFETY: Same main-thread, synchronous string-copy contract as show().
    unsafe {
        (library.sync)(
            settings.font_size as f64,
            settings.scrollback as u64,
            shell.as_ptr(),
            i32::from(settings.show_history),
            i32::from(settings.option_as_alt),
            settings.appearance.code(),
        );
    }
}

extern "C" fn save(
    size: f64,
    lines: u64,
    shell: *const c_char,
    history: i32,
    alt: i32,
    appearance: i32,
) -> i32 {
    let Some(appearance) = Appearance::from_code(appearance) else {
        return 0;
    };
    if shell.is_null()
        || !size.is_finite()
        || !(10.0..=28.0).contains(&size)
        || !(100..=100_000).contains(&lines)
    {
        return 0;
    }
    // SAFETY: Swift's withCString keeps this valid for the entire synchronous callback.
    let Ok(shell) = (unsafe { CStr::from_ptr(shell) }).to_str() else {
        return 0;
    };
    let settings = Settings {
        font_size: size as f32,
        scrollback: lines as usize,
        shell: shell.into(),
        show_history: history != 0,
        option_as_alt: alt != 0,
        appearance,
        // Not in the Settings window yet: keep what config.toml says.
        font_family: Settings::load().map(|s| s.font_family).unwrap_or_default(),
    };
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

extern "C" fn restart_requested() {
    let mut bridge = BRIDGE.lock();
    bridge.restart = true;
    if let Some(ctx) = &bridge.ctx {
        ctx.request_repaint();
    }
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
