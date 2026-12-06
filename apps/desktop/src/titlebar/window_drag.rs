//! Moving the window by its title bar.
//!
//! On macOS the window is not movable by itself (see `main`): AppKit would
//! move it from the top of the content and swallow the drag of a tab. Here a
//! press on an empty part of the title bar starts a drag instead, and the
//! window follows the mouse until it is released. Elsewhere the platform's own
//! drag area (`WindowControlArea::Drag`) does the job and none of this runs.

use gpui::{MouseDownEvent, Window};

/// Where the mouse and the window were when a drag began, in screen points.
#[derive(Clone, Copy)]
pub struct Drag {
    mouse: (f64, f64),
    origin: (f64, f64),
}

/// A press on an empty part of the title bar: a double click zooms the window
/// (`None`), a single press starts a drag.
#[cfg(target_os = "macos")]
pub fn press(ev: &MouseDownEvent, window: &Window) -> Option<Drag> {
    use cocoa::foundation::{NSPoint, NSRect};
    use objc::{class, msg_send, sel, sel_impl};

    if ev.click_count == 2 {
        window.titlebar_double_click();
        return None;
    }
    let native = native_window(window)?;
    // SAFETY: plain AppKit calls on the live window.
    #[allow(unexpected_cfgs)]
    unsafe {
        let mouse: NSPoint = msg_send![class!(NSEvent), mouseLocation];
        let frame: NSRect = msg_send![native, frame];
        Some(Drag {
            mouse: (mouse.x, mouse.y),
            origin: (frame.origin.x, frame.origin.y),
        })
    }
}

/// Moves the window to follow the mouse.
#[cfg(target_os = "macos")]
pub fn follow(drag: Drag, window: &Window) {
    use cocoa::foundation::NSPoint;
    use objc::{class, msg_send, sel, sel_impl};

    let Some(native) = native_window(window) else {
        return;
    };
    // SAFETY: plain AppKit calls on the live window.
    #[allow(unexpected_cfgs)]
    unsafe {
        let mouse: NSPoint = msg_send![class!(NSEvent), mouseLocation];
        let to = NSPoint::new(
            drag.origin.0 + mouse.x - drag.mouse.0,
            drag.origin.1 + mouse.y - drag.mouse.1,
        );
        let _: () = msg_send![native, setFrameOrigin: to];
    }
}

#[cfg(target_os = "macos")]
fn native_window(window: &Window) -> Option<*mut objc::runtime::Object> {
    use objc::{msg_send, runtime::Object, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
    else {
        return None;
    };
    let view: *mut Object = handle.ns_view.as_ptr().cast();
    // SAFETY: `view` is the window's live NSView.
    #[allow(unexpected_cfgs)]
    let native: *mut Object = unsafe { msg_send![view, window] };
    (!native.is_null()).then_some(native)
}

#[cfg(not(target_os = "macos"))]
pub fn press(_: &MouseDownEvent, _: &Window) -> Option<Drag> {
    None
}

#[cfg(not(target_os = "macos"))]
pub fn follow(_: Drag, _: &Window) {}
