//! Mouse reporting: how a click, drag or wheel turn into the bytes a program
//! (`vim` with `mouse=a`, `tmux`, `htop`) asked for with DECSET 1000/1002/1003.

use alacritty_terminal::term::TermMode;

/// Added to a button code when the event is a motion.
pub const MOTION: u8 = 32;
pub const WHEEL_UP: u8 = 64;
pub const WHEEL_DOWN: u8 = 65;
/// "No button": used for motion with nothing held, and for legacy releases.
pub const NO_BUTTON: u8 = 3;

/// Whether the program asked for mouse events at all.
pub fn is_reporting(mode: TermMode) -> bool {
    mode.intersects(TermMode::MOUSE_MODE)
}

/// Whether a motion with this button state is wanted: every motion for 1003,
/// motion with a button held for 1002, none for 1000.
pub fn wants_motion(mode: TermMode, button_held: bool) -> bool {
    mode.contains(TermMode::MOUSE_MOTION) || (mode.contains(TermMode::MOUSE_DRAG) && button_held)
}

/// The modifier bits of a button code: Alt is 8 and Ctrl is 16. Shift (4) is
/// left out because Shift bypasses reporting and selects text instead.
pub fn modifier_bits(alt: bool, control: bool) -> u8 {
    (if alt { 8 } else { 0 }) | (if control { 16 } else { 0 })
}

/// Encodes one event. `code` is the button (0 left, 1 middle, 2 right, or a
/// wheel code) with modifier and motion bits added; `col` and `row` count from
/// zero. `None` when the position does not fit the active encoding.
pub fn encode(mode: TermMode, code: u8, col: usize, row: usize, release: bool) -> Option<Vec<u8>> {
    let (x, y) = (col + 1, row + 1);
    if mode.contains(TermMode::SGR_MOUSE) {
        let end = if release { 'm' } else { 'M' };
        return Some(format!("\x1b[<{code};{x};{y}{end}").into_bytes());
    }
    // The legacy encodings cannot say which button was released.
    let code = if release {
        (code & !3) | NO_BUTTON
    } else {
        code
    };
    let mut out = b"\x1b[M".to_vec();
    for value in [32 + code as usize, 32 + x, 32 + y] {
        if mode.contains(TermMode::UTF8_MOUSE) {
            let c = char::from_u32(value as u32).filter(|_| value <= 2047)?;
            let mut buf = [0; 4];
            out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
        } else {
            out.push(u8::try_from(value).ok()?);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
