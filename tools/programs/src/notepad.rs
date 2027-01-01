//! Opens Notepad with a file of our own, and reads what stands in it.

use crate::keys;
use crate::run::Done;
use std::path::PathBuf;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};
use uiautomation::UIAutomation;
use uiautomation::patterns::{UITextPattern, UIValuePattern};
use uiautomation::types::{ControlType, Handle};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW, TH32CS_SNAPMODULE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsWindow, PostMessageW,
    SetForegroundWindow, WM_CLOSE,
};
use windows::core::w;

const PATIENCE: Duration = Duration::from_secs(15);

pub struct Notepad {
    window: HWND,
    file: PathBuf,
    automation: UIAutomation,
}

fn until(ready: impl Fn() -> bool) -> bool {
    let end = Instant::now() + PATIENCE;
    while !ready() {
        if Instant::now() > end {
            return false;
        }
        sleep(Duration::from_millis(50));
    }
    true
}

/// Every open Notepad window.
fn windows() -> Vec<HWND> {
    // SAFETY: only looks for the next window.
    let next = |last: &Option<HWND>| unsafe { FindWindowExW(None, *last, w!("Notepad"), None) }.ok();
    std::iter::successors(next(&None), |window| next(&Some(*window))).collect()
}

fn title(window: HWND) -> String {
    let mut text = [0; 512];
    // SAFETY: the buffer is passed with its length.
    let length = unsafe { GetWindowTextW(window, &mut text) };
    String::from_utf16_lossy(&text[..length as usize])
}

impl Notepad {
    /// Never uses a window that was open already, because that may hold somebody's own text. To press keys
    /// `in_front`, no other Notepad may be open at all.
    pub fn open(text: &str, in_front: bool) -> Done<Self> {
        if in_front {
            Self::must_be_closed()?;
        }
        let others = windows();
        // Notepad corrects by itself in `.txt` files on Windows 11, but not in `.log` files.
        let name = format!("lexidrift-test-{}", std::process::id());
        let file = std::env::temp_dir().join(format!("{name}.log"));
        std::fs::write(&file, text)?;
        Command::new("notepad.exe").arg(&file).spawn()?;
        let ours = || windows().into_iter().find(|window| title(*window).contains(&name));
        if !until(|| ours().is_some()) {
            return Err("Notepad did not open".into());
        }
        let window = ours().ok_or("Notepad closed again")?;
        if others.contains(&window) {
            return Err("Notepad put the test in a tab beside your own text. Close both and try again".into());
        }
        // The thread is set up for COM by `Keyboards`.
        let notepad = Self { window, file, automation: UIAutomation::new_direct()? };
        if in_front {
            // SAFETY: only asks. Windows may say no, and then the person has to click.
            let _ = unsafe { SetForegroundWindow(window) };
            if !notepad.is_in_front() {
                println!("Please click in Notepad.");
            }
            if !until(|| notepad.is_in_front()) {
                return Err("Notepad did not come to the front".into());
            }
        }
        Ok(notepad)
    }

    pub fn must_be_closed() -> Done {
        if windows().is_empty() {
            return Ok(());
        }
        Err("Notepad is open. Close it first, so the test cannot touch your own text".into())
    }

    pub fn window(&self) -> HWND {
        self.window
    }

    pub fn is_in_front(&self) -> bool {
        // SAFETY: only asks.
        unsafe { GetForegroundWindow() == self.window }
    }

    /// With `\n` between lines, whatever this version of Notepad uses.
    pub fn text(&self) -> Done<String> {
        let window = self.automation.element_from_handle(Handle::from(self.window.0 as isize))?;
        let is_box = |element: &uiautomation::UIElement| {
            let kind = element.get_control_type()?;
            Ok(kind == ControlType::Document || kind == ControlType::Edit)
        };
        let text_box = self
            .automation
            .create_matcher()
            .from(window)
            .filter_fn(Box::new(is_box))
            .timeout(5000)
            .find_first()?;
        let text = match text_box.get_pattern::<UITextPattern>() {
            Ok(pattern) => pattern.get_document_range()?.get_text(-1)?,
            Err(_) => text_box.get_pattern::<UIValuePattern>()?.get_value()?,
        };
        Ok(text.replace("\r\n", "\n").replace('\r', "\n"))
    }

    /// Whether Windows has loaded our keyboard into it.
    pub fn has_lexidrift(&self) -> bool {
        let mut process = 0;
        let mut module = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
        // SAFETY: the entry knows its size and outlives the calls, and the list is closed once.
        unsafe {
            GetWindowThreadProcessId(self.window, Some(&mut process));
            let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, process) else { return false };
            let mut more = Module32FirstW(list, &mut module).is_ok();
            let mut found = false;
            while more && !found {
                let name = String::from_utf16_lossy(&module.szModule);
                found = name.trim_end_matches('\0').eq_ignore_ascii_case("lexidrift_keyboard.dll");
                more = Module32NextW(list, &mut module).is_ok();
            }
            let _ = CloseHandle(list);
            found
        }
    }

    /// Otherwise it asks whether to save when it closes.
    pub fn save(&self) -> Done {
        keys::save(self)?;
        sleep(Duration::from_millis(500));
        Ok(())
    }

    pub fn close(self) -> Done {
        // SAFETY: asks our own Notepad to close, as its cross does.
        unsafe { PostMessageW(Some(self.window), WM_CLOSE, WPARAM(0), LPARAM(0))? };
        // SAFETY: only asks.
        if !until(|| unsafe { !IsWindow(Some(self.window)).as_bool() }) {
            return Err("Notepad did not close. Its test file can be thrown away".into());
        }
        let _ = std::fs::remove_file(&self.file);
        Ok(())
    }
}
