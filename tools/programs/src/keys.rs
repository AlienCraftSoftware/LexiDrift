//! Presses keys the way a real keyboard does: by their place on it. Most test tools send finished letters or put
//! the text straight into the box, and then the keyboard under test never hears of it.

use crate::keyboard::plain;
use crate::notepad::Notepad;
use crate::run::Done;
use std::thread::sleep;
use std::time::Duration;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    MAPVK_VK_TO_VSC, MapVirtualKeyExW, SendInput, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_RETURN, VK_SPACE,
};

/// About 110 letters in 10 seconds.
const BETWEEN_KEYS: Duration = Duration::from_millis(90);

/// Small letters, space, Enter and Backspace.
fn key(letter: char) -> Option<VIRTUAL_KEY> {
    match letter {
        'a'..='z' => Some(VIRTUAL_KEY(letter.to_ascii_uppercase() as u16)),
        ' ' => Some(VK_SPACE),
        '\n' => Some(VK_RETURN),
        '\u{8}' => Some(VK_BACK),
        _ => None,
    }
}

fn event(key: VIRTUAL_KEY, released: bool) -> Option<INPUT> {
    // SAFETY: only looks up a number.
    let place = unsafe { MapVirtualKeyExW(key.0.into(), MAPVK_VK_TO_VSC, Some(plain())) } as u16;
    let up = if released { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS::default() };
    let ki = KEYBDINPUT { wScan: place, dwFlags: KEYEVENTF_SCANCODE | up, ..Default::default() };
    (place != 0).then_some(INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } })
}

fn send(events: &[INPUT], notepad: &Notepad) -> Done {
    // Before each key, so that nothing is ever typed into another window.
    if !notepad.is_in_front() {
        return Err("another window came to the front, so the typing stopped".into());
    }
    // SAFETY: the events are passed with their size.
    let sent = unsafe { SendInput(events, size_of::<INPUT>() as i32) };
    if sent as usize != events.len() {
        return Err("Windows refused the keys. Is the screen locked?".into());
    }
    sleep(BETWEEN_KEYS);
    Ok(())
}

pub fn write(text: &str, notepad: &Notepad) -> Done {
    for letter in text.chars() {
        let press = || Some([event(key(letter)?, false)?, event(key(letter)?, true)?]);
        send(&press().ok_or_else(|| format!("no key for {letter:?}"))?, notepad)?;
    }
    Ok(())
}

pub fn save(notepad: &Notepad) -> Done {
    let s = VIRTUAL_KEY(u16::from(b'S'));
    let press =
        || Some([event(VK_CONTROL, false)?, event(s, false)?, event(s, true)?, event(VK_CONTROL, true)?]);
    send(&press().ok_or("no key for saving")?, notepad)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `KEYEVENTF_UNICODE` would go around the keyboard.
    #[test]
    fn keys_are_sent_by_their_place() {
        let places = [('b', 0x30), ('e', 0x12), (' ', 0x39), ('\n', 0x1c), ('\u{8}', 0x0e)];
        for (letter, place) in places {
            for released in [false, true] {
                let sent = unsafe { event(key(letter).unwrap(), released).unwrap().Anonymous.ki };
                assert_eq!(sent.wScan, place, "{letter:?}");
                assert_eq!(sent.dwFlags.contains(KEYEVENTF_KEYUP), released);
                assert!(sent.dwFlags.contains(KEYEVENTF_SCANCODE));
                assert_eq!(sent.wVk.0, 0);
            }
        }
        assert!(key('é').is_none());
    }
}
