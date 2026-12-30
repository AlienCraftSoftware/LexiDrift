use lexidrift_core::correct::Dictionary;
use std::cell::RefCell;
use std::collections::HashMap;
use windows::Win32::Globalization::{ISpellChecker, ISpellCheckerFactory, SpellCheckerFactory};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::core::{HSTRING, PWSTR, Result};

/// Windows accepts these, but they are almost always mistakes.
const NOT_WORDS: [&str; 1] = ["teh"];

pub struct WindowsList {
    checker: ISpellChecker,
    /// Asking Windows is slow next to looking it up, and the same words come back all the time.
    known: RefCell<HashMap<String, bool>>,
}

impl WindowsList {
    pub fn open(lang: &str) -> Option<Self> {
        // Windows wants to know which country too.
        let tag = match lang {
            "en" => "en-US",
            "ar" => "ar-SA",
            other => other,
        };
        // SAFETY: plain COM calls. A thread that is set up already only reports so, which is fine; the
        // apartment kind is the one that windows on the screen need too.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let factory: ISpellCheckerFactory =
                CoCreateInstance(&SpellCheckerFactory, None, CLSCTX_INPROC_SERVER).ok()?;
            let tag = HSTRING::from(tag);
            if !factory.IsSupported(&tag).ok()?.as_bool() {
                return None;
            }
            Some(Self { checker: factory.CreateSpellChecker(&tag).ok()?, known: RefCell::default() })
        }
    }

    fn ask(&self, word: &str) -> Result<bool> {
        // SAFETY: `error` outlives the call that fills it.
        unsafe {
            let errors = self.checker.Check(&HSTRING::from(word))?;
            let mut error = None;
            errors.Next(&mut error).ok()?;
            Ok(error.is_none())
        }
    }
}

impl WindowsList {
    fn first_suggestion(&self, word: &str) -> Result<Option<String>> {
        // SAFETY: `first` and `count` outlive the call, and Windows leaves the text for us to free.
        unsafe {
            let all = self.checker.Suggest(&HSTRING::from(word))?;
            let (mut first, mut count) = ([PWSTR::null()], 0);
            all.Next(&mut first, Some(&mut count)).ok()?;
            if count == 0 || first[0].is_null() {
                return Ok(None);
            }
            let text = first[0].to_string();
            CoTaskMemFree(Some(first[0].0.cast()));
            Ok(text.ok())
        }
    }
}

impl Dictionary for WindowsList {
    fn suggest(&self, word: &str) -> Option<String> {
        self.first_suggestion(word).ok()?
    }

    fn knows(&self, word: &str) -> bool {
        if NOT_WORDS.contains(&word.to_lowercase().as_str()) {
            return false;
        }
        if let Some(known) = self.known.borrow().get(word) {
            return *known;
        }
        // When Windows cannot answer, call it a word: then it is left alone.
        let known = self.ask(word).unwrap_or(true);
        self.known.borrow_mut().insert(word.to_owned(), known);
        known
    }
}
