//! The notification center, through its own framework (`UserNotifications`).

use block2::RcBlock;
use objc2::runtime::Bool;
use objc2_app_kit::NSSound;
use objc2_foundation::{NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationSound, UNUserNotificationCenter,
};

/// Whether the app runs from a bundle. The framework aborts the process when
/// it does not (a `cargo run`, for one).
fn in_bundle() -> bool {
    std::env::current_exe()
        .map(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"))
        .unwrap_or(false)
}

pub fn post(tag: &str, title: &str, body: &str) {
    if !in_bundle() {
        return;
    }
    let (tag, title, body) = (tag.to_owned(), title.to_owned(), body.to_owned());
    // Asks the user's leave the first time, and answers at once after that.
    let add = RcBlock::new(move |granted: Bool, _: *mut NSError| {
        if !granted.as_bool() {
            return;
        }
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&title));
        content.setBody(&NSString::from_str(&body));
        content.setSound(Some(&UNNotificationSound::defaultSound()));
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&tag),
            &content,
            None,
        );
        UNUserNotificationCenter::currentNotificationCenter()
            .addNotificationRequest_withCompletionHandler(&request, None);
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &add,
        );
}

pub fn chime() {
    if let Some(sound) = NSSound::soundNamed(&NSString::from_str("Glass")) {
        sound.play();
    }
}
