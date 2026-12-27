//! Resolve the automatic choice locally. Never write the current month into
//! the saved preference. Only automatic mode has a timer, at local midnight.
use super::*;
pub const TIMER: usize = 3077;
thread_local! {
    static CURRENT:Cell<usize>=const{Cell::new(0)};
}
#[cfg(test)]
thread_local! { pub static TEST_MONTH:Cell<u16>=const{Cell::new(1)}; }
pub fn effective(flags: u32) -> u32 {
    match flags & settings::PALETTE {
        settings::AUTO_SEASON => settings::STYLES[1 + CURRENT.get()],
        style => style,
    }
}
pub fn description() -> String {
    let index = CURRENT.get();
    let name = options::style_names()[1 + index];
    let first = 1 + 2 * index;
    let last = first + 1;
    ui_format!(
        "{name} · Tháng {first}–{last}. Tự đổi vào ngày 1 của tháng lẻ theo giờ máy.",
        "{name} · Months {first}–{last}. Changes every two months on the first day, local time."
    )
}
pub unsafe fn sync(h: HWND) -> bool {
    KillTimer(h, TIMER);
    if assist::FLAGS.get() & settings::PALETTE != settings::AUTO_SEASON {
        return false;
    }
    let mut now = SYSTEMTIME::default();
    windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut now);
    #[cfg(test)]
    {
        now.wMonth = TEST_MONTH.get();
    }
    let index = ((now.wMonth.clamp(1, 12) - 1) / 2) as usize;
    let seconds = 3600 * now.wHour as u32 + 60 * now.wMinute as u32 + now.wSecond as u32;
    let delay = (86400 - seconds) * 1000 - now.wMilliseconds as u32 + 50;
    SetTimer(h, TIMER, delay, None);
    CURRENT.replace(index) != index
}
pub unsafe fn refresh(h: HWND) {
    if sync(h) {
        if !TRAY_ONLY.get() {
            view::apply_theme(h);
            panels::tips(h);
        }
        mode_icons(h);
    }
}
