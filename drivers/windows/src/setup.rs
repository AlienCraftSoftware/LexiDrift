//! Telling Windows that the keyboard exists, and taking that back. Both need an administrator.

use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{E_FAIL, ERROR_FILE_NOT_FOUND, HINSTANCE, HMODULE};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, ITfCategoryMgr,
    ITfInputProcessorProfileMgr, ITfInputProcessorProfiles,
};
use windows::core::{GUID, HSTRING, Interface, Result};

pub const SERVICE: GUID = GUID::from_u128(0xe342653f_523d_4e66_8715_7dd6b534fea2);
pub const PROFILE: GUID = GUID::from_u128(0x3a8da49e_3aa6_4cac_86f3_70db3d39e003);
const NAME: &str = "LexiDrift";
/// The languages it is offered in, by Windows' number for language and country: English and Arabic. Windows
/// lists every one of these by the clock, also languages the person never added, so keep to those needed.
const LANGUAGES: [u16; 2] = [0x0409, 0x0401];
/// A keyboard, for Store apps too, and shown in the list by the clock.
const CATEGORIES: [GUID; 3] =
    [GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT];

/// The ordinary keyboard that supplies the letters: the standard one of that language.
fn letters(language: u16) -> HKL {
    HKL(((isize::from(language as i16) << 16) | isize::from(language as i16)) as *mut _)
}

/// Takes it out of the list by the clock in every language, also those an earlier version was offered in.
fn leave_list(profiles: &ITfInputProcessorProfileMgr) {
    // SAFETY: a plain COM call. When it is not in the list, it only reports so.
    let _ = profiles.cast::<ITfInputProcessorProfiles>().and_then(|all| unsafe { all.Unregister(&SERVICE) });
}

static MODULE: AtomicIsize = AtomicIsize::new(0);

pub fn remember_module(module: HINSTANCE) {
    MODULE.store(module.0 as isize, Ordering::Relaxed);
}

pub fn module() -> HMODULE {
    HMODULE(MODULE.load(Ordering::Relaxed) as *mut _)
}

fn this_file() -> Result<Vec<u16>> {
    let mut path = vec![0; 1024];
    // SAFETY: the buffer is passed with its length.
    let length = unsafe { GetModuleFileNameW(Some(module()), &mut path) } as usize;
    if length == 0 || length == path.len() {
        return Err(E_FAIL.into());
    }
    path.truncate(length);
    Ok(path)
}

fn class_key() -> HSTRING {
    format!("Software\\Classes\\CLSID\\{{{SERVICE:?}}}").into()
}

fn write(key: &HSTRING, name: Option<&HSTRING>, value: &[u16]) -> Result<()> {
    let value: Vec<u16> = value.iter().copied().chain([0]).collect();
    let name = name.map_or(windows::core::PCWSTR::null(), |n| windows::core::PCWSTR(n.as_ptr()));
    let bytes = (value.len() * 2) as u32;
    // SAFETY: the value outlives the call and is passed with its size.
    unsafe { RegSetKeyValueW(HKEY_LOCAL_MACHINE, key, name, REG_SZ.0, Some(value.as_ptr().cast()), bytes) }
        .ok()
}

/// The two parts of Windows that keep the list of keyboards.
fn managers() -> Result<(ITfInputProcessorProfileMgr, ITfCategoryMgr)> {
    // SAFETY: plain COM calls. A thread that is set up already only reports so.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        Ok((
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?,
            CoCreateInstance(&CLSID_TF_CategoryMgr, None, CLSCTX_INPROC_SERVER)?,
        ))
    }
}

pub fn install() -> Result<()> {
    let (file, name) = (this_file()?, HSTRING::from(NAME));
    let server = HSTRING::from(format!("{}\\InprocServer32", class_key().to_string_lossy()));
    write(&class_key(), None, &name)?;
    write(&server, None, &file)?;
    write(&server, Some(&"ThreadingModel".into()), &HSTRING::from("Apartment"))?;
    let (profiles, categories) = managers()?;
    leave_list(&profiles);
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        for language in LANGUAGES {
            let letters = letters(language);
            profiles.RegisterProfile(&SERVICE, language, &PROFILE, &name, &file, 0, letters, 0, true, 0)?;
        }
        for category in &CATEGORIES {
            categories.RegisterCategory(&SERVICE, category, &SERVICE)?;
        }
    }
    Ok(())
}

/// Whether it was taken away while a program still has it loaded. Any other trouble with the registry does not
/// count.
pub fn is_gone() -> bool {
    is_missing(&format!("{}\\InprocServer32", class_key().to_string_lossy()).into())
}

fn is_missing(key: &HSTRING) -> bool {
    // SAFETY: only asks whether the value is there.
    let found = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key, None, RRF_RT_REG_SZ, None, None, None) };
    found == ERROR_FILE_NOT_FOUND
}

/// Takes away as much as it can, then reports the registry's answer.
pub fn uninstall() -> Result<()> {
    if let Ok((profiles, categories)) = managers() {
        // SAFETY: plain COM calls. One that is not there any more only reports so.
        unsafe {
            for category in &CATEGORIES {
                let _ = categories.UnregisterCategory(&SERVICE, category, &SERVICE);
            }
        }
        leave_list(&profiles);
    }
    // SAFETY: removes only the key of this keyboard's own id.
    let gone = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &class_key()) };
    if gone == ERROR_FILE_NOT_FOUND { Ok(()) } else { gone.ok() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;

    #[test]
    fn every_language_has_its_keyboard_in_windows() {
        for language in LANGUAGES {
            let keyboard = letters(language).0 as usize;
            assert_eq!(keyboard & 0xffff, usize::from(language));
            let key = format!("SYSTEM\\CurrentControlSet\\Control\\Keyboard Layouts\\{:08x}", keyboard >> 16);
            let found = unsafe {
                let (key, name) = (HSTRING::from(key), w!("Layout Text"));
                RegGetValueW(HKEY_LOCAL_MACHINE, &key, name, RRF_RT_REG_SZ, None, None, None)
            };
            assert!(found.is_ok(), "{language:04x}");
        }
    }

    #[test]
    fn only_a_missing_key_means_gone() {
        let id = |id| HSTRING::from(format!("Software\\Classes\\CLSID\\{{{id}}}\\InprocServer32"));
        assert!(!is_missing(&id("33c53a50-f456-4884-b049-85fd643ecfed")), "a part of Windows itself");
        assert!(is_missing(&id("00000000-1111-2222-3333-444444444444")));
    }

    /// Uninstalling deletes this key, so it must never be a shorter one.
    #[test]
    fn the_registry_key_is_only_ours() {
        let key = super::class_key().to_string_lossy();
        assert_eq!(key.to_lowercase(), r"software\classes\clsid\{e342653f-523d-4e66-8715-7dd6b534fea2}");
    }
}
