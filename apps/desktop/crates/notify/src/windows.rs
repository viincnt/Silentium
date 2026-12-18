//! Toast notifications, and the sound of the system for them.

use std::ptr;

use tauri_winrt_notification::{Sound, Toast};
use windows_sys::{
    Win32::Media::Audio::{PlaySoundW, SND_ALIAS, SND_ASYNC, SND_NODEFAULT},
    w,
};

/// What Windows knows the app by. A toast needs one, with a name to show.
const APP_ID: &str = "com.viincnt.silentium";

/// Tells Windows the name of the app behind [`APP_ID`]. Without it the toast
/// is shown with the id for a name, or not at all.
fn register() {
    let key = format!(r"Software\Classes\AppUserModelId\{APP_ID}");
    if let Ok(key) = windows_registry::CURRENT_USER.create(key) {
        let _ = key.set_string("DisplayName", "Silentium");
    }
}

pub fn post(_tag: &str, title: &str, body: &str) {
    register();
    let _ = Toast::new(APP_ID)
        .title(title)
        .text1(body)
        .sound(Some(Sound::Default))
        .show();
}

pub fn chime() {
    // SAFETY: a static alias name, played without blocking.
    unsafe {
        PlaySoundW(
            w!("Notification.Default"),
            ptr::null_mut(),
            SND_ALIAS | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
