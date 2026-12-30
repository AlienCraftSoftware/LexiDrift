//! Reading and changing the text around the cursor, in the box someone is typing in.
//!
//! Old text boxes ("Edit") answer window messages. Newer programs share their text through the Text
//! Services Framework. A program that does neither is left alone.

use crate::bubble::caret_place;
use lexidrift_core::live::{Change, LOOK_BACK};
use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Controls::{
    EM_GETLINE, EM_GETSEL, EM_LINEFROMCHAR, EM_LINEINDEX, EM_LINELENGTH, EM_REPLACESEL, EM_SETSEL,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::TextServices::{
    GUID_PROP_INPUTSCOPE, IS_EMAIL_SMTPEMAILADDRESS, IS_EMAIL_USERNAME, IS_EMAILNAME_OR_ADDRESS,
    IS_LOGINNAME, IS_NUMERIC_PASSWORD, IS_NUMERIC_PIN, IS_PASSWORD, IS_PRIVATE, IS_URL, ITfContext,
    ITfEditSession, ITfEditSession_Impl, ITfInputScope, ITfRange, InputScope, TF_AE_NONE, TF_ANCHOR_END,
    TF_ANCHOR_START, TF_CONTEXT_EDIT_CONTEXT_FLAGS, TF_DEFAULT_SELECTION, TF_ES_READ, TF_ES_READWRITE,
    TF_ES_SYNC, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ES_PASSWORD, ES_READONLY, GWL_STYLE, GetClassNameW, GetWindowLongW, IsWindowUnicode, SendMessageW,
};
use windows::core::{IUnknown, Interface, Result, implement};

/// Boxes where a word is not a word: passwords, names to log in with, and addresses.
const LEAVE_ALONE: [InputScope; 9] = [
    IS_PASSWORD,
    IS_NUMERIC_PASSWORD,
    IS_NUMERIC_PIN,
    IS_LOGINNAME,
    IS_PRIVATE,
    IS_URL,
    IS_EMAIL_USERNAME,
    IS_EMAIL_SMTPEMAILADDRESS,
    IS_EMAILNAME_OR_ADDRESS,
];
/// Longer lines do not fit the message that reads them.
const LONGEST_LINE: usize = 0xffff;

/// The text around a cursor with nothing selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Around {
    /// At most [`LOOK_BACK`] characters.
    pub before: String,
    pub after: Option<char>,
}

pub enum TextBox<'a> {
    Edit(HWND),
    Document { context: &'a ITfContext, client: u32 },
}

impl<'a> TextBox<'a> {
    /// The box with the cursor in it.
    pub fn focused(context: Option<&'a ITfContext>, client: u32) -> Option<Self> {
        // SAFETY: only asks about a window of this thread.
        let window = unsafe { GetFocus() };
        if is_edit(window) {
            return Some(Self::Edit(window));
        }
        Some(Self::Document { context: context?, client })
    }

    /// `None` when there is a selection, or when this box must be left alone.
    pub fn around(&self) -> Option<Around> {
        match self {
            Self::Edit(window) => edit_around(*window),
            Self::Document { context, client } => {
                in_session(context, *client, TF_ES_READ, document_around).flatten()
            }
        }
    }

    /// Where the cursor is on the screen.
    pub fn place(&self) -> Option<RECT> {
        match self {
            Self::Edit(window) => caret_place(*window),
            Self::Document { context, client } => {
                in_session(context, *client, TF_ES_READ, document_place).flatten()
            }
        }
    }

    /// Whether the change was made.
    pub fn apply(&self, change: &Change) -> bool {
        match self {
            Self::Edit(window) => edit_apply(*window, change).is_some(),
            Self::Document { context, client } => {
                let change = change.clone();
                let work = move |context: &ITfContext, cookie| document_apply(context, cookie, &change);
                in_session(context, *client, TF_ES_READWRITE, work).flatten().is_some()
            }
        }
    }
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn last_characters(text: &str) -> String {
    let start = text.char_indices().rev().nth(LOOK_BACK - 1).map_or(0, |(i, _)| i);
    text[start..].to_owned()
}

// ---- Old text boxes ----

fn send(window: HWND, message: u32, w: usize, l: isize) -> isize {
    // SAFETY: every caller passes what its message asks for, and buffers outlive the call.
    unsafe { SendMessageW(window, message, Some(WPARAM(w)), Some(LPARAM(l))).0 }
}

fn is_edit(window: HWND) -> bool {
    if window.is_invalid() {
        return false;
    }
    let mut name = [0; 128];
    // SAFETY: the buffer is passed with its length.
    let length = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    let name = String::from_utf16_lossy(&name[..length]).to_ascii_lowercase();
    // Windows Forms wraps the same box: `WindowsForms10.EDIT.app.0...`
    name == "edit" || name.starts_with("windowsforms10.edit.")
}

/// Start and end of the selection.
fn selection(window: HWND) -> (usize, usize) {
    let (mut start, mut end) = (0_u32, 0_u32);
    send(window, EM_GETSEL, &raw mut start as usize, &raw mut end as isize);
    (start as usize, end as usize)
}

fn edit_around(window: HWND) -> Option<Around> {
    // SAFETY: only asks about the window.
    let (style, unicode) = unsafe { (GetWindowLongW(window, GWL_STYLE), IsWindowUnicode(window)) };
    let (start, end) = selection(window);
    if style & (ES_PASSWORD | ES_READONLY) != 0 || !unicode.as_bool() || start != end {
        return None;
    }
    let line = send(window, EM_LINEFROMCHAR, start, 0) as usize;
    let first = usize::try_from(send(window, EM_LINEINDEX, line, 0)).ok()?;
    let length = send(window, EM_LINELENGTH, first, 0) as usize;
    let cursor = start.checked_sub(first).filter(|&c| c <= length && length < LONGEST_LINE)?;
    // The first unit tells the box how much room there is.
    let mut text = vec![0_u16; length + 1];
    text[0] = text.len() as u16;
    let copied = send(window, EM_GETLINE, line, text.as_mut_ptr() as isize) as usize;
    text.truncate(copied);
    let (before, after) = text.split_at_checked(cursor)?;
    Some(Around {
        before: last_characters(&String::from_utf16_lossy(before)),
        after: String::from_utf16_lossy(after).chars().next(),
    })
}

fn edit_apply(window: HWND, change: &Change) -> Option<()> {
    if !edit_around(window)?.before.ends_with(&change.remove) {
        return None;
    }
    let (cursor, _) = selection(window);
    let start = cursor.checked_sub(units(&change.remove).len())?;
    let mut text = units(&change.insert);
    text.push(0);
    send(window, EM_SETSEL, start, cursor as isize);
    // 1: Ctrl+Z can take it back.
    send(window, EM_REPLACESEL, 1, text.as_ptr() as isize);
    Some(())
}

// ---- Text Services Framework ----

type Work = Box<dyn Fn(u32) -> Result<()>>;

/// Windows only gives access to a document inside a session.
#[implement(ITfEditSession)]
struct Session(Work);

impl ITfEditSession_Impl for Session_Impl {
    fn DoEditSession(&self, cookie: u32) -> Result<()> {
        (self.0)(cookie)
    }
}

/// `None` when the program does not give access right away.
fn in_session<T: 'static>(
    context: &ITfContext,
    client: u32,
    access: TF_CONTEXT_EDIT_CONTEXT_FLAGS,
    work: impl Fn(&ITfContext, u32) -> Result<T> + 'static,
) -> Option<T> {
    let result = Rc::new(RefCell::new(None));
    let (slot, document) = (result.clone(), context.clone());
    let session: ITfEditSession = Session(Box::new(move |cookie| {
        *slot.borrow_mut() = Some(work(&document, cookie)?);
        Ok(())
    }))
    .into();
    // SAFETY: TF_ES_SYNC makes Windows run the session before this returns, or refuse it.
    unsafe { context.RequestEditSession(client, &session, access | TF_ES_SYNC) }.ok()?.ok().ok()?;
    result.take()
}

/// The place of the cursor, or `None` when something is selected.
fn cursor(context: &ITfContext, cookie: u32) -> Result<Option<ITfRange>> {
    let mut selection = [TF_SELECTION::default()];
    let mut count = 0;
    // SAFETY: Windows fills one selection, and its range is taken out and released once.
    unsafe {
        context.GetSelection(cookie, TF_DEFAULT_SELECTION, &mut selection, &mut count)?;
        let [selection] = selection;
        let Some(range) = ManuallyDrop::into_inner(selection.range) else { return Ok(None) };
        Ok((count == 1 && range.IsEmpty(cookie)?.as_bool()).then_some(range))
    }
}

fn read(range: &ITfRange, cookie: u32) -> Result<String> {
    let mut text = [0; LOOK_BACK * 2];
    let mut length = 0;
    // SAFETY: the buffer is passed with its length.
    unsafe { range.GetText(cookie, 0, &mut text, &mut length)? };
    Ok(String::from_utf16_lossy(&text[..length as usize]))
}

/// The text of `units` before the cursor, or fewer when there are no more.
fn back(cursor: &ITfRange, cookie: u32, units: usize) -> Result<ITfRange> {
    let mut moved = 0;
    // SAFETY: plain calls on a live range.
    unsafe {
        let range = cursor.Clone()?;
        range.ShiftStart(cookie, -(units as i32), &mut moved, std::ptr::null())?;
        Ok(range)
    }
}

fn document_around(context: &ITfContext, cookie: u32) -> Result<Option<Around>> {
    let Some(cursor) = cursor(context, cookie)? else { return Ok(None) };
    if is_private(context, cookie, &cursor) {
        return Ok(None);
    }
    let before = read(&back(&cursor, cookie, LOOK_BACK * 2)?, cookie)?;
    let mut moved = 0;
    // SAFETY: plain calls on a live range.
    let next = unsafe {
        let next = cursor.Clone()?;
        next.ShiftEnd(cookie, 2, &mut moved, std::ptr::null())?;
        next
    };
    Ok(Some(Around { before: last_characters(&before), after: read(&next, cookie)?.chars().next() }))
}

fn document_place(context: &ITfContext, cookie: u32) -> Result<Option<RECT>> {
    let Some(cursor) = cursor(context, cookie)? else { return Ok(None) };
    let (mut place, mut clipped) = (RECT::default(), false.into());
    // SAFETY: both results outlive the call.
    unsafe { context.GetActiveView()?.GetTextExt(cookie, &cursor, &mut place, &mut clipped)? };
    Ok((place.bottom > place.top).then_some(place))
}

fn document_apply(context: &ITfContext, cookie: u32, change: &Change) -> Result<Option<()>> {
    let Some(cursor) = cursor(context, cookie)? else { return Ok(None) };
    let word = back(&cursor, cookie, units(&change.remove).len())?;
    if read(&word, cookie)? != change.remove {
        return Ok(None);
    }
    // SAFETY: plain calls on a live range; the selection's range is released below.
    unsafe {
        word.SetText(cookie, 0, &units(&change.insert))?;
        word.Collapse(cookie, TF_ANCHOR_END)?;
        let style = TF_SELECTIONSTYLE { ase: TF_AE_NONE, fInterimChar: false.into() };
        let [selection] = &mut [TF_SELECTION { range: ManuallyDrop::new(Some(word)), style }];
        let moved = context.SetSelection(cookie, std::slice::from_ref(selection));
        ManuallyDrop::drop(&mut selection.range);
        // The word is already changed, so this counts as done even if the cursor could not be moved.
        let _ = moved;
    }
    Ok(Some(()))
}

/// Whether the program says this box is for a password, an address or a login name.
fn is_private(context: &ITfContext, cookie: u32, cursor: &ITfRange) -> bool {
    let scopes = || -> Result<Vec<InputScope>> {
        let mut list = std::ptr::null_mut();
        let mut count = 0;
        // SAFETY: Windows allocates the list and says how long it is; it is freed once.
        unsafe {
            let at = cursor.Clone()?;
            at.Collapse(cookie, TF_ANCHOR_START)?;
            let value = context.GetAppProperty(&GUID_PROP_INPUTSCOPE)?.GetValue(cookie, &at)?;
            let scope: ITfInputScope = IUnknown::try_from(&value)?.cast()?;
            scope.GetInputScopes(&mut list, &mut count)?;
            if list.is_null() {
                return Ok(Vec::new());
            }
            let scopes = std::slice::from_raw_parts(list, count as usize).to_vec();
            CoTaskMemFree(Some(list.cast()));
            Ok(scopes)
        }
    };
    // Most programs say nothing about their boxes.
    scopes().is_ok_and(|scopes| scopes.iter().any(|s| LEAVE_ALONE.contains(s)))
}
