//! Telling Windows that the keyboard exists, and taking that back. Both need an administrator.

use std::sync::atomic::{AtomicIsize, Ordering};
use windows::Win32::Foundation::{E_FAIL, ERROR_FILE_NOT_FOUND, HINSTANCE, HMODULE};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, REG_SZ, RegDeleteTreeW, RegSetKeyValueW};
use windows::Win32::UI::Input::KeyboardAndMouse::HKL;
use windows::Win32::UI::TextServices::{
    CLSID_TF_CategoryMgr, CLSID_TF_InputProcessorProfiles, GUID_TFCAT_TIP_KEYBOARD,
    GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT, ITfCategoryMgr,
    ITfInputProcessorProfileMgr,
};
use windows::core::{GUID, HSTRING, Result};

pub const SERVICE: GUID = GUID::from_u128(0xe342653f_523d_4e66_8715_7dd6b534fea2);
const PROFILE: GUID = GUID::from_u128(0x3a8da49e_3aa6_4cac_86f3_70db3d39e003);
const NAME: &str = "LexiDrift";
/// The languages it is offered in, by Windows' number for language and country. The person sees it only in
/// languages they have added to Windows. Chinese, Japanese and Korean need keyboards of another kind.
const LANGUAGES: [u16; 21] = [
    0x0409, 0x0809, 0x0401, 0x0407, 0x040a, 0x0c0a, 0x0429, 0x040b, 0x040c, 0x040d, 0x0439, 0x040e, 0x0410,
    0x0437, 0x0413, 0x0415, 0x0416, 0x0419, 0x041d, 0x041f, 0x0422,
];
/// A keyboard, for Store apps too, and shown in the list by the clock.
const CATEGORIES: [GUID; 3] =
    [GUID_TFCAT_TIP_KEYBOARD, GUID_TFCAT_TIPCAP_IMMERSIVESUPPORT, GUID_TFCAT_TIPCAP_SYSTRAYSUPPORT];

/// The ordinary keyboard that supplies the letters: the standard one of that language.
fn letters(language: u16) -> HKL {
    // Spain's language number has another one than its keyboard.
    let layout = if language == 0x0c0a { 0x040a } else { language };
    HKL(((isize::from(layout as i16) << 16) | isize::from(language as i16)) as *mut _)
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

/// Takes away as much as it can, then reports the registry's answer.
pub fn uninstall() -> Result<()> {
    if let Ok((profiles, categories)) = managers() {
        // SAFETY: plain COM calls. One that is not there any more only reports so.
        unsafe {
            for category in &CATEGORIES {
                let _ = categories.UnregisterCategory(&SERVICE, category, &SERVICE);
            }
            for language in LANGUAGES {
                let _ = profiles.UnregisterProfile(&SERVICE, language, &PROFILE, 0);
            }
        }
    }
    // SAFETY: removes only the key of this keyboard's own id.
    let gone = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, &class_key()) };
    if gone == ERROR_FILE_NOT_FOUND { Ok(()) } else { gone.ok() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};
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

    /// Uninstalling deletes this key, so it must never be a shorter one.
    #[test]
    fn the_registry_key_is_only_ours() {
        let key = super::class_key().to_string_lossy();
        assert_eq!(key.to_lowercase(), r"software\classes\clsid\{e342653f-523d-4e66-8715-7dd6b534fea2}");
    }
}
