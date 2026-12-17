//! The look of the see-through material behind the window.
//!
//! The blur is drawn by the system in the window's own appearance: a dark
//! theme on a light system would be blurred into a pale grey. So when the
//! theme is chosen (light or dark, not "follow the system") the window takes
//! that appearance too; following the system gives it back.

use gpui::Window;

/// `Some(dark)` makes the window light or dark whatever the system is;
/// `None` follows the system. Call it outside of a GPUI event (see
/// `window_drag` for why).
#[cfg(target_os = "macos")]
pub fn force_appearance(window: &Window, dark: Option<bool>) {
    use objc::{class, msg_send, runtime::Object, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view: *mut Object = handle.ns_view.as_ptr().cast();
    // SAFETY: plain AppKit calls on the main thread, on the window's live view.
    #[allow(unexpected_cfgs)]
    unsafe {
        let native: *mut Object = msg_send![view, window];
        if native.is_null() {
            return;
        }
        let appearance: *mut Object = match dark {
            None => std::ptr::null_mut(),
            Some(dark) => {
                let name = if dark {
                    "NSAppearanceNameDarkAqua"
                } else {
                    "NSAppearanceNameAqua"
                };
                let name: *mut Object =
                    msg_send![class!(NSString), stringWithUTF8String: format!("{name}\0").as_ptr()];
                msg_send![class!(NSAppearance), appearanceNamed: name]
            }
        };
        let _: () = msg_send![native, setAppearance: appearance];
    }
}

#[cfg(not(target_os = "macos"))]
pub fn force_appearance(_: &Window, _: Option<bool>) {}

/// Gives the blur behind the window a material that blurs a lot.
///
/// GPUI adds the blur as an `NSVisualEffectView` with the `Selection`
/// material, which on current macOS shows next to nothing of what is behind
/// the window. The view is found among the window's own and given the
/// `HUDWindow` material (a strong blur) instead. Call it after the window was
/// made blurred.
#[cfg(target_os = "macos")]
pub fn strengthen_blur(window: &Window) {
    use objc::{msg_send, runtime::Object, sel, sel_impl};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const HUD_WINDOW: isize = 13;

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return;
    };
    let view: *mut Object = handle.ns_view.as_ptr().cast();
    // SAFETY: plain AppKit calls on the main thread, on the window's live views.
    #[allow(unexpected_cfgs)]
    unsafe {
        let native: *mut Object = msg_send![view, window];
        if native.is_null() {
            return;
        }
        let content: *mut Object = msg_send![native, contentView];
        let subviews: *mut Object = msg_send![content, subviews];
        let count: usize = msg_send![subviews, count];
        for ix in 0..count {
            let sub: *mut Object = msg_send![subviews, objectAtIndex: ix];
            let class: *mut Object = msg_send![sub, className];
            let is_blur: bool = msg_send![class, isEqualToString: objc_string("BlurredView")];
            if is_blur {
                let _: () = msg_send![sub, setMaterial: HUD_WINDOW];
            }
        }
    }
}

#[cfg(target_os = "macos")]
unsafe fn objc_string(s: &str) -> *mut objc::runtime::Object {
    use objc::{class, msg_send, sel, sel_impl};
    let s = std::ffi::CString::new(s).expect("no NUL in the name");
    #[allow(unexpected_cfgs)]
    unsafe {
        msg_send![class!(NSString), stringWithUTF8String: s.as_ptr()]
    }
}

#[cfg(not(target_os = "macos"))]
pub fn strengthen_blur(_: &Window) {}
