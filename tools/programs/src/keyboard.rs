//! Which keyboard is chosen in Windows. The one from before comes back at the end.

use crate::run::Done;
use lexidrift_core::keyboard::KeyboardSettings;
use lexidrift_keyboard::setup::{PROFILE, SERVICE};
use lexidrift_keyboard::standard_folder;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD, ITfInputProcessorProfileMgr,
    TF_INPUTPROCESSORPROFILE, TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE, TF_IPPMF_FORSESSION,
    TF_PROFILETYPE_INPUTPROCESSOR, TF_PROFILETYPE_KEYBOARDLAYOUT,
};
use windows::core::GUID;

const ENGLISH: u16 = 0x0409;

/// The plain English (US) keyboard.
pub fn plain() -> HKL {
    HKL(0x0409_0409_usize as *mut _)
}

pub struct Keyboards {
    profiles: ITfInputProcessorProfileMgr,
    before: TF_INPUTPROCESSORPROFILE,
}

impl Keyboards {
    pub fn open() -> Done<Self> {
        let mut before = TF_INPUTPROCESSORPROFILE::default();
        // SAFETY: plain COM calls. `before` outlives the call that fills it.
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
            let profiles: ITfInputProcessorProfileMgr =
                CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
            profiles.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut before)?;
            Ok(Self { profiles, before })
        }
    }

    pub fn is_installed(&self) -> bool {
        let mut found = TF_INPUTPROCESSORPROFILE::default();
        let (kind, none) = (TF_PROFILETYPE_INPUTPROCESSOR, HKL::default());
        // SAFETY: `found` outlives the call that fills it.
        let asked = unsafe { self.profiles.GetProfile(kind, ENGLISH, &SERVICE, &PROFILE, none, &mut found) };
        asked.is_ok() && found.clsid == SERVICE
    }

    pub fn choose_lexidrift(&self) -> Done {
        self.choose(TF_PROFILETYPE_INPUTPROCESSOR, ENGLISH, &SERVICE, &PROFILE, HKL::default())
    }

    pub fn choose_plain(&self) -> Done {
        let none = GUID::zeroed();
        self.choose(TF_PROFILETYPE_KEYBOARDLAYOUT, ENGLISH, &none, &none, plain())
    }

    fn choose(&self, kind: u32, language: u16, service: &GUID, profile: &GUID, letters: HKL) -> Done {
        let everywhere = TF_IPPMF_FORSESSION | TF_IPPMF_DONTCARECURRENTINPUTLANGUAGE;
        // SAFETY: a plain COM call with values that outlive it.
        unsafe { self.profiles.ActivateProfile(kind, language, service, profile, letters, everywhere)? };
        Ok(())
    }
}

impl Drop for Keyboards {
    fn drop(&mut self) {
        let old = &self.before;
        if let Err(why) = self.choose(old.dwProfileType, old.langid, &old.clsid, &old.guidProfile, old.hkl) {
            println!(
                "Your keyboard from before did not come back ({why}). Press Windows + Space to choose it."
            );
        }
    }
}

/// Refuses when this person's own settings would keep the keyboard from fixing anything.
pub fn would_fix(program: &str) -> Done {
    let json = std::fs::read_to_string(standard_folder().join("keyboard.json")).ok();
    let settings = KeyboardSettings::read(json.as_deref());
    if settings.mode_in(program).fixes() && settings.fix_typos {
        return Ok(());
    }
    Err("LexiDrift is set to leave mistakes alone. In its options choose Assistive and turn on fixing common typos"
        .into())
}
