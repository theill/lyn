//! Debug builds only: `LYN_OFFSCREEN=1` opens the window at x = -10000, off every
//! display, so a demo can be recorded with ScreenCaptureKit (which captures one window
//! wherever it is) without Lyn ever showing on the screen. AppKit keeps a titled window
//! partly on screen through `constrainFrameRect:toScreen:`; here it returns the rect
//! unchanged.
use std::ffi::{c_char, c_void};

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn class_getInstanceMethod(class: *mut c_void, selector: *mut c_void) -> *mut c_void;
    fn method_setImplementation(method: *mut c_void, imp: *const c_void) -> *const c_void;
}

extern "C" fn unconstrained(
    _window: *mut c_void,
    _selector: *mut c_void,
    rect: Rect,
    _screen: *mut c_void,
) -> Rect {
    rect
}

/// The window's top-left corner when `LYN_OFFSCREEN` is set, after making AppKit
/// leave it there.
pub fn position() -> Option<[f32; 2]> {
    std::env::var_os("LYN_OFFSCREEN")?;
    unsafe {
        let class = objc_getClass(c"NSWindow".as_ptr());
        let method = class_getInstanceMethod(
            class,
            sel_registerName(c"constrainFrameRect:toScreen:".as_ptr()),
        );
        if class.is_null() || method.is_null() {
            eprintln!("Lyn: LYN_OFFSCREEN: NSWindow constrainFrameRect not found");
            return None;
        }
        method_setImplementation(method, unconstrained as *const c_void);
    }
    Some([-10000.0, 200.0])
}
