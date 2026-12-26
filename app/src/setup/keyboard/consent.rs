//! Pass the user's existing installation confirmation to the desktop copy.
//! No blanket authorization via a command-line switch, no cross-account consent.
use super::*;
use windows_sys::Win32::System::Registry::*;
const KEY: *const u16 = w!("Software\\GoViet");
const VALUE: *const u16 = w!("FinishInstallOnce");

fn now() -> Option<u64> {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|t| t.as_secs())
}
pub(crate) unsafe fn issue() -> Option<String> {
    let id = format!("{:032x}", CoCreateGuid().ok()?.to_u128());
    let value = wide(&format!("{id}:{}", now()?));
    (RegSetKeyValueW(
        HKEY_CURRENT_USER,
        KEY,
        VALUE,
        REG_SZ,
        value.as_ptr().cast(),
        (value.len() * 2) as u32,
    ) == 0)
        .then_some(id)
}
fn valid(record: &str, ticket: &str, time: u64) -> bool {
    let Some((id, issued)) = record.split_once(':') else {
        return false;
    };
    ticket.len() == 32
        && ticket.bytes().all(|b| b.is_ascii_hexdigit())
        && id == ticket
        && issued
            .parse::<u64>()
            .ok()
            .and_then(|t| time.checked_sub(t))
            .is_some_and(|s| s <= 60)
}
pub(super) unsafe fn take(ticket: &str) -> bool {
    let mut data = [0u16; 64];
    let mut size = size_of_val(&data) as u32;
    if RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        VALUE,
        RRF_RT_REG_SZ,
        null_mut(),
        data.as_mut_ptr().cast(),
        &mut size,
    ) != 0
    {
        return false;
    }
    let record = String::from_utf16_lossy(&data[..(size as usize / 2).saturating_sub(1)]);
    now().is_some_and(|t| valid(&record, ticket, t))
        && RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, VALUE) == 0
}
#[test]
fn ticket_is_bound_to_install_and_expires() {
    let id = "b".repeat(32);
    let record = format!("{id}:120");
    assert!(valid(&record, &id, 121));
    assert!(!valid(&record, &"c".repeat(32), 121));
    assert!(!valid(&record, &id, 119));
    assert!(!valid(&record, &id, 181));
    assert!(!valid(":120", "", 121));
}
