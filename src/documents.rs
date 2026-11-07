//! Workspace files macOS asks Lyn to open (a double-click in Finder, a drop on the Dock
//! icon, `open -a Lyn`, the Open panel) and the Save panel. The handlers live in
//! native/Menu.swift; the library is loaded before the event loop starts, because the
//! file a launch was for arrives while the app is still finishing launching.
use eframe::egui;
use parking_lot::Mutex;
use std::{
    ffi::{CStr, CString, c_char, c_void},
    path::{Path, PathBuf},
    sync::OnceLock,
};

type Listen = unsafe extern "C" fn(extern "C" fn(*const c_char));
type OpenPanel = unsafe extern "C" fn(*const c_char);
type SavePanel = unsafe extern "C" fn(*const c_char, *const c_char, extern "C" fn(*const c_char));
struct Library {
    open_panel: OpenPanel,
    save_panel: SavePanel,
}
static LIBRARY: OnceLock<Library> = OnceLock::new();

struct Queue {
    opened: Vec<PathBuf>,
    saved: Vec<PathBuf>,
    ctx: Option<egui::Context>,
}
static QUEUE: Mutex<Queue> = Mutex::new(Queue {
    opened: Vec::new(),
    saved: Vec::new(),
    ctx: None,
});

/// Starts receiving open requests. Call on the main thread before the event loop runs.
pub fn listen() -> Result<(), String> {
    let handle =
        crate::native_settings::open_library("libLynMenu.dylib", env!("LYN_MENU_LIBRARY"))?;
    // SAFETY: Symbols from our bundled library, whose C ABI is defined in native/Menu.swift.
    unsafe {
        let listen = libc::dlsym(handle, c"lyn_documents_listen".as_ptr());
        let open_panel = libc::dlsym(handle, c"lyn_open_workspace_panel".as_ptr());
        let save_panel = libc::dlsym(handle, c"lyn_save_workspace_panel".as_ptr());
        if listen.is_null() || open_panel.is_null() || save_panel.is_null() {
            return Err("The menu library is missing its document interface".into());
        }
        std::mem::transmute::<*mut c_void, Listen>(listen)(opened);
        let _ = LIBRARY.set(Library {
            open_panel: std::mem::transmute::<*mut c_void, OpenPanel>(open_panel),
            save_panel: std::mem::transmute::<*mut c_void, SavePanel>(save_panel),
        });
    }
    Ok(())
}

fn path_from(path: *const c_char) -> Option<PathBuf> {
    if path.is_null() {
        return None;
    }
    // SAFETY: Swift's withCString keeps the path alive during the callback.
    let bytes = unsafe { CStr::from_ptr(path) }.to_bytes();
    use std::os::unix::ffi::OsStrExt;
    Some(PathBuf::from(std::ffi::OsStr::from_bytes(bytes)))
}

fn push(path: *const c_char, saved: bool) {
    let Some(path) = path_from(path) else {
        return;
    };
    let mut queue = QUEUE.lock();
    if saved {
        queue.saved.push(path);
    } else {
        queue.opened.push(path);
    }
    if let Some(ctx) = &queue.ctx {
        ctx.request_repaint();
    }
}
extern "C" fn opened(path: *const c_char) {
    push(path, false);
}
extern "C" fn saved(path: *const c_char) {
    push(path, true);
}

/// A workspace file named on the command line.
pub fn enqueue(path: PathBuf) {
    let path = std::path::absolute(&path).unwrap_or(path);
    QUEUE.lock().opened.push(path);
}

/// Wakes the app when a file arrives.
pub fn set_context(ctx: &egui::Context) {
    QUEUE.lock().ctx = Some(ctx.clone());
}

/// Files to open since the last call.
pub fn take_opened() -> Vec<PathBuf> {
    std::mem::take(&mut QUEUE.lock().opened)
}

/// Places chosen in the Save panel since the last call.
pub fn take_saved() -> Vec<PathBuf> {
    std::mem::take(&mut QUEUE.lock().saved)
}

fn c_path(path: &Path) -> Option<CString> {
    use std::os::unix::ffi::OsStrExt;
    CString::new(path.as_os_str().as_bytes()).ok()
}

pub fn open_panel(folder: &Path) -> Result<(), String> {
    let library = LIBRARY.get().ok_or("Workspace files are unavailable")?;
    let folder = c_path(folder);
    // SAFETY: Main thread; Swift copies the string before returning.
    unsafe { (library.open_panel)(folder.as_ref().map_or(std::ptr::null(), |f| f.as_ptr())) };
    Ok(())
}

pub fn save_panel(folder: &Path, name: &str) -> Result<(), String> {
    let library = LIBRARY.get().ok_or("Workspace files are unavailable")?;
    let folder = c_path(folder);
    let name = CString::new(name).map_err(|e| e.to_string())?;
    // SAFETY: Main thread; Swift copies the strings before returning.
    unsafe {
        (library.save_panel)(
            folder.as_ref().map_or(std::ptr::null(), |f| f.as_ptr()),
            name.as_ptr(),
            saved,
        )
    };
    Ok(())
}
