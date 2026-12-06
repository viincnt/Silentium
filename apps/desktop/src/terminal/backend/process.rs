//! Which program is running in the foreground of the PTY: the shell at its
//! prompt, or whatever command was started from it.

use std::fs::File;

/// The name of the foreground program of the terminal behind `master`.
#[cfg(unix)]
pub fn foreground_name(master: &File) -> Option<String> {
    use std::os::fd::AsRawFd;

    // SAFETY: `tcgetpgrp` only reads from a file descriptor that is open for
    // as long as `master` is.
    let group = unsafe { libc::tcgetpgrp(master.as_raw_fd()) };
    if group <= 0 {
        return None;
    }
    clean(&name_of(group)?)
}

#[cfg(not(unix))]
pub fn foreground_name(_: &File) -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn name_of(pid: i32) -> Option<String> {
    let mut buf = [0u8; 64];
    // SAFETY: `buf` is valid for the `buf.len()` bytes `proc_name` may write.
    let len = unsafe { libc::proc_name(pid, buf.as_mut_ptr().cast(), buf.len() as u32) };
    let len = usize::try_from(len).ok().filter(|len| *len > 0)?;
    Some(String::from_utf8_lossy(&buf[..len]).into_owned())
}

#[cfg(all(unix, not(target_os = "macos")))]
fn name_of(pid: i32) -> Option<String> {
    std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()
}

/// A login shell may be named `-zsh`; the dash is not part of the name.
#[cfg(unix)]
fn clean(name: &str) -> Option<String> {
    let name = name.trim().trim_start_matches('-');
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(all(test, unix))]
mod tests;
