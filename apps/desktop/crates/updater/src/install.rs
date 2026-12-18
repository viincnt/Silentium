//! Putting a downloaded release in place of the running app.
//!
//! macOS: the zip holds `Silentium.app`. It is unpacked with `ditto` (which
//! keeps the signature), and replaces the bundle the app runs from, the old
//! one kept aside until the new one is in place.
//!
//! Windows: the zip holds `silentium.exe`. A running exe cannot be
//! overwritten but can be renamed, so the old one is renamed to
//! `silentium.exe.old` and the new one takes its name; the next start removes
//! the old one ([`cleanup`]).
//!
//! Both then start the new app. The caller quits the old one; on macOS the
//! new app is started only after that, so it takes the old one's Dock icon.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::Error;

fn fail(e: impl std::fmt::Display) -> Error {
    Error::Install(e.to_string())
}

fn run(command: &mut Command) -> Result<(), Error> {
    let output = command.output().map_err(fail)?;
    if output.status.success() {
        Ok(())
    } else {
        Err(Error::Install(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

/// The `.app` bundle a macOS executable at `exe` runs from, if it is in one.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|p| p.extension().is_some_and(|e| e == "app"))
        .map(Path::to_path_buf)
}

/// Unpacks `archive` into a new folder next to it, and returns the folder.
fn unpack(archive: &Path) -> Result<PathBuf, Error> {
    let out = archive.with_extension("unpacked");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).map_err(fail)?;
    if cfg!(windows) {
        // `tar` has come with Windows since 10, and reads zip files.
        run(Command::new("tar")
            .arg("-xf")
            .arg(archive)
            .arg("-C")
            .arg(&out))?;
    } else {
        run(Command::new("ditto")
            .arg("-x")
            .arg("-k")
            .arg(archive)
            .arg(&out))?;
    }
    Ok(out)
}

/// Replaces the running app with the one in `archive`, and starts it.
pub fn install(archive: &Path) -> Result<(), Error> {
    let exe = std::env::current_exe().map_err(fail)?;
    if cfg!(windows) {
        install_windows(archive, &exe)
    } else if cfg!(target_os = "macos") {
        install_macos(archive, &exe)
    } else {
        Err(Error::NoBuild)
    }
}

fn install_macos(archive: &Path, exe: &Path) -> Result<(), Error> {
    let target = replace_bundle(archive, exe)?;
    relaunch_after_exit(OPEN, std::process::id(), &target)
}

/// The system's way of starting an app.
const OPEN: &str = "/usr/bin/open";

/// Waits for `pid` to be gone, for at most half a minute, then runs
/// `opener target`.
const RELAUNCH: &str = r#"i=0
while kill -0 "$1" 2>/dev/null && [ "$i" -lt 150 ]; do sleep 0.2; i=$((i + 1)); done
exec "$3" "$2""#;

/// Starts the app at `target` once the process `pid` (this one) has quit,
/// with `opener`. Not before: while the old copy runs, the system treats a
/// second launch as another app and gives it a Dock icon of its own, and the
/// one the user pinned stays behind. Started after the old copy is gone, the
/// new one takes that icon.
pub(crate) fn relaunch_after_exit(opener: &str, pid: u32, target: &Path) -> Result<(), Error> {
    Command::new("/bin/sh")
        .arg("-c")
        .arg(RELAUNCH)
        .arg("silentium-relaunch")
        .arg(pid.to_string())
        .arg(target)
        .arg(opener)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(fail)
}

/// Puts the app in `archive` where the bundle `exe` runs from is, and returns
/// that place. The old bundle is kept aside until the new one is in.
pub(crate) fn replace_bundle(archive: &Path, exe: &Path) -> Result<PathBuf, Error> {
    let target = bundle_of(exe).ok_or(Error::NotInstalled)?;
    let parent = target.parent().ok_or(Error::NotInstalled)?;
    let unpacked = unpack(archive)?;
    let new = unpacked.join("Silentium.app");
    if !new.join("Contents/MacOS/silentium").exists() {
        return Err(Error::Install("the download holds no Silentium.app".into()));
    }
    let aside = parent.join(".Silentium.app.old");
    let _ = fs::remove_dir_all(&aside);
    fs::rename(&target, &aside)
        .map_err(|e| Error::Install(format!("{} is not writable: {e}", parent.display())))?;
    if let Err(e) = run(Command::new("ditto").arg(&new).arg(&target)) {
        // Put the old one back: the app must never be left half installed.
        let _ = fs::remove_dir_all(&target);
        let _ = fs::rename(&aside, &target);
        return Err(e);
    }
    let _ = fs::remove_dir_all(&aside);
    let _ = fs::remove_dir_all(&unpacked);
    let _ = fs::remove_file(archive);
    Ok(target)
}

fn install_windows(archive: &Path, exe: &Path) -> Result<(), Error> {
    let unpacked = unpack(archive)?;
    let new = unpacked.join("silentium.exe");
    if !new.exists() {
        return Err(Error::Install("the download holds no silentium.exe".into()));
    }
    let old = old_name(exe);
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).map_err(fail)?;
    if let Err(e) = fs::copy(&new, exe) {
        let _ = fs::rename(&old, exe);
        return Err(fail(e));
    }
    let _ = fs::remove_dir_all(&unpacked);
    let _ = fs::remove_file(archive);
    Command::new(exe).spawn().map(drop).map_err(fail)
}

fn old_name(exe: &Path) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(".old");
    PathBuf::from(name)
}

/// Removes what an earlier update left behind. Called when the app starts.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = fs::remove_file(old_name(&exe));
        if let Some(bundle) = bundle_of(&exe).and_then(|b| b.parent().map(Path::to_path_buf)) {
            let _ = fs::remove_dir_all(bundle.join(".Silentium.app.old"));
        }
    }
}

/// Where downloads go: a folder of our own in the system's temp directory.
pub fn download_dir() -> PathBuf {
    std::env::temp_dir().join("silentium-update")
}
