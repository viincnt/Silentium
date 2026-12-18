//! Telling the user something while they are elsewhere: a notification of the
//! system, with the system's own sound, and the sound alone for when the app
//! is the window in front.
//!
//! - `macos`: the notification center
//! - `windows`: toast notifications
//!
//! Other systems get nothing: both calls do nothing there.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
use macos as system;
#[cfg(target_os = "windows")]
use windows as system;

/// Shows a notification with `title` and `body`, with the system's sound.
/// `tag` names it: a second one with the same tag replaces the first.
///
/// A system that does not allow it, or an app that is not installed the way
/// the system needs (macOS wants a bundle), shows nothing, and says nothing.
pub fn post(tag: &str, title: &str, body: &str) {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    system::post(tag, title, body);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = (tag, title, body);
}

/// Plays the sound the system uses for a notification. A notification plays
/// it itself, but only while the app is in the background.
pub fn chime() {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    system::chime();
}
