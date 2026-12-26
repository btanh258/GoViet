//! Scope a pending migration to this particular in-place update. The value
//! is only compared with the current image, never parsed as a program to run.
use super::*;
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce");
const APP: *const u16 = w!("Software\\GoViet");
const NAME: *const u16 = w!("GoViet.MigrateV1");

fn put(key: *const u16, text: &str) -> bool {
    let data = wide(text);
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key,
            NAME,
            REG_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        ) == 0
    }
}
fn get(key: *const u16, name: *const u16) -> Option<String> {
    let mut data = [0u16; 1024];
    let mut len = size_of_val(&data) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if rc != 0 || len < 2 {
        return None;
    }
    String::from_utf16(&data[..len as usize / 2 - 1]).ok()
}
fn path() -> Option<String> {
    std::env::current_exe()
        .ok()?
        .into_os_string()
        .into_string()
        .ok()
}
pub(super) fn ours() -> bool {
    get(APP, NAME).is_some_and(|saved| path().is_some_and(|p| saved.eq_ignore_ascii_case(&p)))
}
pub(super) fn arm() -> bool {
    let Some(exe) = path() else { return false };
    if !put(APP, &exe) {
        return false;
    }
    // A 1.x RunOnce at the same path is superseded. Leave other copies alone.
    let old = w!("GoViet.FinishSetup");
    if get(RUN, old)
        .is_some_and(|cmd| cmd.eq_ignore_ascii_case(&format!("\"{exe}\" --finish-pending-setup")))
    {
        unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, old);
            RegDeleteKeyValueW(HKEY_CURRENT_USER, APP, old);
        }
    }
    true
}
pub(super) fn follow_up() -> bool {
    let Some(exe) = path() else { return false };
    let cmd = format!("\"{exe}\" {VERIFY}");
    ours() && cmd.encode_utf16().count() < 260 && put(RUN, &cmd)
}
pub(super) fn clear() {
    if ours() {
        unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
            RegDeleteKeyValueW(HKEY_CURRENT_USER, APP, NAME);
        }
    }
}
