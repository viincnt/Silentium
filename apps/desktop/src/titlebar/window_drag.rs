//! Moving the window by its title bar.
//!
//! On macOS the window is not movable by itself (see `main`): AppKit would
//! move it from the top of the content and swallow the drag of a tab. Here a
//! press on an empty part of the title bar hands the drag to the window
//! server (`performWindowDragWithEvent:`), the way a native title bar does:
//! the window keeps up with the mouse however fast it goes, and it can be
//! moved to another display. Elsewhere the platform's own drag area
//! (`WindowControlArea::Drag`) does the job and none of this runs.
//!
//! The drag starts on the next turn of the run loop, not in the handler of
//! the press. Moving the window to a display of another scale makes AppKit
//! report the new scale right away, and GPUI drops a report that comes in
//! while it is still handling an event: the window would go on drawing at
//! the old scale (a small corner of the picture, the rest black) until it
//! went back to the first display.

use gpui::{App, MouseDownEvent, Window};

/// A press on an empty part of the title bar: a double click zooms the
/// window, a single press starts a drag.
#[cfg(target_os = "macos")]
pub fn press(ev: &MouseDownEvent, window: &Window, cx: &App) {
    use objc::{class, msg_send, runtime::Object, sel, sel_impl};

    if ev.click_count == 2 {
        window.titlebar_double_click();
        return;
    }
    let Some(native) = native_window(window) else {
        return;
    };
    // SAFETY: plain AppKit calls on the main thread. The press is retained
    // until the drag has started, and the window outlives this run loop turn.
    #[allow(unexpected_cfgs)]
    unsafe {
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let event: *mut Object = msg_send![app, currentEvent];
        if event.is_null() {
            return;
        }
        let event: *mut Object = msg_send![event, retain];
        let native = native as usize;
        cx.foreground_executor()
            .spawn(async move {
                let native = native as *mut Object;
                let _: () = msg_send![native, performWindowDragWithEvent: event];
                let _: () = msg_send![event, release];
            })
            .detach();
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
pub fn press(_: &MouseDownEvent, _: &Window, _: &App) {}
