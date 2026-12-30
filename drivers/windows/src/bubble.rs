//! The small box under a word that offers a fix. It never takes the keyboard or the mouse.

use lexidrift_core::theme::{Accent, Mode, Rgb, Theme};
use std::cell::RefCell;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DT_CENTER, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DeleteObject, DrawTextW, EndPaint, FONT_CHARSET, FONT_CLIP_PRECISION, FONT_OUTPUT_PRECISION,
    FONT_QUALITY, FillRect, FrameRect, GetDC, GetTextExtentPoint32W, HDC, HFONT, InvalidateRect, PAINTSTRUCT,
    ReleaseDC, SelectObject, SetBkMode, SetTextColor, TRANSPARENT,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect, HWND_TOPMOST, IsWindowVisible, KillTimer,
    RegisterClassW, SW_HIDE, SWP_NOACTIVATE, SWP_SHOWWINDOW, SetTimer, SetWindowPos, ShowWindow, WM_PAINT,
    WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};
use windows::core::{HSTRING, w};

/// Long enough to read, short enough not to be in the way.
const SHOWN_MS: u32 = 8000;

thread_local! {
    static TEXT: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
}

#[derive(Default)]
pub struct Bubble(Option<HWND>);

impl Bubble {
    /// Shows `text` under `place`, a part of the screen.
    pub fn show(&mut self, text: &str, place: RECT) -> bool {
        let window = match self.0 {
            Some(window) => window,
            None => match create() {
                Some(window) => *self.0.insert(window),
                None => return false,
            },
        };
        let text: Vec<u16> = text.encode_utf16().collect();
        // SAFETY: plain window calls on this thread's own window; the drawing surface is given back.
        unsafe {
            let dpi = dpi(window);
            let surface = GetDC(Some(window));
            let font = font(dpi);
            let old = SelectObject(surface, font.into());
            let mut size = SIZE::default();
            let measured = GetTextExtentPoint32W(surface, &text, &mut size);
            SelectObject(surface, old);
            let _ = DeleteObject(font.into());
            ReleaseDC(Some(window), surface);
            if !measured.as_bool() {
                return false;
            }
            TEXT.set(text);
            let space = scaled(10, dpi);
            let (wide, high) = (size.cx + 2 * space, size.cy + space);
            let (x, y) = (place.left, place.bottom + scaled(4, dpi));
            let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
            let _ = SetWindowPos(window, Some(HWND_TOPMOST), x, y, wide, high, flags);
            let _ = InvalidateRect(Some(window), None, true);
            SetTimer(Some(window), 1, SHOWN_MS, None);
        }
        self.is_shown()
    }

    pub fn is_shown(&self) -> bool {
        // SAFETY: only asks.
        self.0.is_some_and(|window| unsafe { IsWindowVisible(window) }.as_bool())
    }

    pub fn hide(&self) {
        if self.is_shown() {
            self.0.into_iter().for_each(hide);
        }
    }
}

impl Drop for Bubble {
    fn drop(&mut self) {
        if let Some(window) = self.0.take() {
            // SAFETY: this thread made the window.
            let _ = unsafe { DestroyWindow(window) };
        }
    }
}

fn hide(window: HWND) {
    // SAFETY: plain window calls.
    unsafe {
        let _ = KillTimer(Some(window), 1);
        let _ = ShowWindow(window, SW_HIDE);
    }
}

fn create() -> Option<HWND> {
    let module = HINSTANCE(crate::setup::module().0);
    let name = w!("LexiDriftBubble");
    // SAFETY: the class name is a constant, and the function that answers lives as long as this file,
    // which stays loaded.
    unsafe {
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            hInstance: module,
            lpszClassName: name,
            ..WNDCLASSW::default()
        };
        // Fails when an earlier thread did it already, which is fine.
        RegisterClassW(&class);
        let quiet = WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_TRANSPARENT;
        CreateWindowExW(quiet, name, None, WS_POPUP, 0, 0, 1, 1, None, None, Some(module), None).ok()
    }
}

extern "system" fn answer(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_PAINT => paint(window),
        WM_TIMER => hide(window),
        // SAFETY: passes on what Windows sent.
        _ => return unsafe { DefWindowProcW(window, message, w, l) },
    }
    LRESULT(0)
}

fn paint(window: HWND) {
    let colours = Theme { mode: Mode::Light, accent: Accent::default() }.tokens();
    // SAFETY: draws on this window between begin and end, and gives every tool back.
    unsafe {
        let mut job = PAINTSTRUCT::default();
        let surface = BeginPaint(window, &mut job);
        let mut area = RECT::default();
        let _ = GetClientRect(window, &mut area);
        let (page, edge) = (brush(colours.page), brush(colours.accent));
        FillRect(surface, &area, page);
        FrameRect(surface, &area, edge);
        let font = font(dpi(window));
        let old = SelectObject(surface, font.into());
        SetBkMode(surface, TRANSPARENT);
        SetTextColor(surface, colour(colours.text));
        let style = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
        TEXT.with_borrow_mut(|text| write(surface, text, &mut area, style));
        SelectObject(surface, old);
        let _ = DeleteObject(font.into());
        let _ = DeleteObject(page.into());
        let _ = DeleteObject(edge.into());
        let _ = EndPaint(window, &job);
    }
}

fn write(
    surface: HDC,
    text: &mut [u16],
    area: &mut RECT,
    style: windows::Win32::Graphics::Gdi::DRAW_TEXT_FORMAT,
) {
    // SAFETY: the text is passed with its length.
    unsafe { DrawTextW(surface, text, area, style) };
}

fn colour(Rgb(r, g, b): Rgb) -> COLORREF {
    COLORREF(u32::from_le_bytes([r, g, b, 0]))
}

fn brush(rgb: Rgb) -> windows::Win32::Graphics::Gdi::HBRUSH {
    // SAFETY: makes a tool that `paint` gives back.
    unsafe { CreateSolidBrush(colour(rgb)) }
}

/// Verdana, as in the app: its b, d, p and q are not plain mirror images.
fn font(dpi: i32) -> HFONT {
    let (set, out, clip, quality) =
        (FONT_CHARSET(1), FONT_OUTPUT_PRECISION(0), FONT_CLIP_PRECISION(0), FONT_QUALITY(5));
    let name = HSTRING::from("Verdana");
    // SAFETY: the name outlives the call, and the caller gives the font back.
    unsafe { CreateFontW(-scaled(18, dpi), 0, 0, 0, 400, 0, 0, 0, set, out, clip, quality, 0, &name) }
}

/// The size of the program someone types in, because Windows scales this window with it.
fn dpi(window: HWND) -> i32 {
    // SAFETY: only asks.
    let dpi = unsafe {
        let typing_in = GetFocus();
        GetDpiForWindow(if typing_in.is_invalid() { window } else { typing_in })
    };
    if dpi == 0 { 96 } else { dpi as i32 }
}

fn scaled(size: i32, dpi: i32) -> i32 {
    size * dpi / 96
}

/// Where the cursor of an old text box is on the screen.
pub fn caret_place(window: HWND) -> Option<RECT> {
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{GUITHREADINFO, GetGUIThreadInfo};
    let mut info = GUITHREADINFO { cbSize: size_of::<GUITHREADINFO>() as u32, ..GUITHREADINFO::default() };
    // SAFETY: asks about this thread, with a structure of the size it says.
    unsafe {
        GetGUIThreadInfo(windows::Win32::System::Threading::GetCurrentThreadId(), &mut info).ok()?;
        if info.hwndCaret != window {
            return None;
        }
        let caret = info.rcCaret;
        let mut top = POINT { x: caret.left, y: caret.top };
        ClientToScreen(window, &mut top).ok().ok()?;
        let (wide, high) = (caret.right - caret.left, caret.bottom - caret.top);
        Some(RECT { left: top.x, top: top.y, right: top.x + wide, bottom: top.y + high })
    }
}
