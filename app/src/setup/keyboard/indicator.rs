//! Per-user, one-time setup. Never enforce this preference at startup.
use super::*;
use std::{thread, time::Duration};
use windows_sys::Win32::System::Registry::*;

const KEY: *const u16 = w!("Software\\Microsoft\\CTF\\LangBar");
const VALUE: *const u16 = w!("ShowStatus");
const HIDDEN: u32 = 3;

unsafe fn legacy_bar() -> Option<bool> {
    let mut value = 0i32;
    (SystemParametersInfoW(
        SPI_GETSYSTEMLANGUAGEBAR,
        0,
        (&mut value as *mut i32).cast(),
        0,
    ) != 0)
        .then_some(value != 0)
}

unsafe fn set_legacy(enabled: bool) -> bool {
    // SPI_SETSYSTEMLANGUAGEBAR takes the boolean value cast to PVOID.
    let persist = if enabled { SPIF_UPDATEINIFILE } else { 0 };
    SystemParametersInfoW(
        SPI_SETSYSTEMLANGUAGEBAR,
        0,
        usize::from(enabled) as _,
        persist | SPIF_SENDCHANGE,
    ) != 0
}

unsafe fn save(status: u32) -> bool {
    RegSetKeyValueW(
        HKEY_CURRENT_USER,
        KEY,
        VALUE,
        REG_DWORD,
        (&status as *const u32).cast(),
        4,
    ) == 0
}

unsafe fn saved_hidden() -> bool {
    let mut status = u32::MAX;
    let mut size = 4;
    RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        VALUE,
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut status as *mut u32).cast(),
        &mut size,
    ) == 0
        && size == 4
        && status == HIDDEN
}

// The COM manager may already report Hidden while the previous bar is still
// visible. Inspect only the TSF bar, without activating or closing any window.
unsafe fn floating() -> bool {
    // See TF_FLOATINGLANGBAR_WNDTITLE in the Windows SDK (ctfutb.h).
    let mut previous = null_mut();
    for _ in 0..32 {
        let bar = FindWindowExW(null_mut(), previous, null(), TF_FLOATINGLANGBAR_WNDTITLE.0);
        if bar.is_null() {
            return false;
        }
        if IsWindowVisible(bar) != 0 {
            return true;
        }
        previous = bar;
    }
    true // Too many matches to verify reliably.
}

unsafe fn manager() -> windows::core::Result<ITfLangBarMgr> {
    CoCreateInstance(&CLSID_TF_LangBarMgr, None, CLSCTX_INPROC_SERVER)
}

unsafe fn verified() -> bool {
    saved_hidden()
        && legacy_bar() == Some(true)
        && manager()
            .and_then(|m| m.GetShowFloatingStatus())
            .is_ok_and(|flags| flags & TF_SFT_HIDDEN != 0)
        && !floating()
}

unsafe fn request_hide() -> bool {
    let Some(legacy) = legacy_bar() else {
        return false;
    };
    let Ok(bar) = manager() else {
        return false;
    };
    // Save Hidden before enabling legacy mode, including on a fresh account
    // where the LangBar key does not exist. Never touch per-window switching.
    if !save(HIDDEN) || !saved_hidden() {
        return false;
    }
    if legacy {
        set_legacy(false);
        thread::sleep(Duration::from_millis(100));
    }
    if !set_legacy(true) {
        return false;
    }
    bar.ShowFloating(TF_SFT_HIDDEN).is_ok()
}

fn ensure_hidden(
    mut ready: impl FnMut() -> bool,
    mut apply: impl FnMut() -> bool,
    mut check: impl FnMut() -> bool,
    mut wait: impl FnMut(u64),
) -> bool {
    for _ in 0..3 {
        if !ready() {
            return false;
        }
        if apply() {
            wait(220);
            if check() {
                wait(550);
                if check() {
                    return ready();
                }
            }
        }
        wait(160);
    }
    false
}

// Retry only during a confirmed setup. Once visibility changes begin, a
// manual language switch cancels the operation instead of being overridden.
fn complete_selection(
    mut state: Status,
    mut ready: impl FnMut() -> bool,
    mut activate: impl FnMut() -> Status,
    mut wait: impl FnMut(u64),
) -> Status {
    // A newly registered TIP may not yet be visible to the desktop TSF
    // manager. Retry the same enable/default/select sequence as manual repair.
    for delay in [160, 420, 850, 1500, 2200] {
        if state == Status::InvalidFiles {
            return state;
        }
        if state == Status::Selected && ready() {
            return state;
        }
        wait(delay);
        state = activate();
    }
    if state == Status::Selected && !ready() {
        Status::NotSelected
    } else {
        state
    }
}
fn finish_selection(initial: Status, install: bool) -> (Status, bool) {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return (initial, false);
        }
        let state = complete_selection(
            initial,
            || confirmed_default(),
            || {
                if !installed_files(!install) {
                    return Status::InvalidFiles;
                }
                apply().unwrap_or(Status::Unknown)
            },
            |ms| thread::sleep(Duration::from_millis(ms)),
        );
        let hidden = state == Status::Selected && hide_when(|| confirmed_default());
        let state = if state == Status::Selected && !confirmed_default() {
            if listed(true) == Some(true) {
                Status::NotSelected
            } else {
                Status::DefaultUnconfirmed
            }
        } else {
            state
        };
        CoUninitialize();
        (state, hidden)
    }
}
fn hide_when(ready: impl FnMut() -> bool) -> bool {
    unsafe {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if init.is_err() {
            return false;
        }
        let mut touched = false;
        let previously_hidden = verified();
        let result = ensure_hidden(
            ready,
            || {
                touched = true;
                request_hide()
            },
            || verified(),
            |ms| thread::sleep(Duration::from_millis(ms)),
        );
        // On an unsupported desktop, prefer the normal taskbar indicator
        // to leaving a floating toolbar covering the user's applications.
        if !result && touched && (floating() || !previously_hidden) {
            SystemParametersInfoW(
                SPI_SETSYSTEMLANGUAGEBAR,
                0,
                null_mut(),
                SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
            );
        }
        CoUninitialize();
        result
    }
}

// An elevated install uses a standalone, non-elevated confirmation helper.
// A normal install keeps its existing window responsive while Explorer updates.
thread_local! {
    static PENDING:RefCell<Option<thread::JoinHandle<(Status,bool)>>>=const{RefCell::new(None)};
}
pub(in crate::setup) fn busy() -> bool {
    PENDING.with_borrow(Option::is_some)
}
pub(super) unsafe fn finish(h: HWND, status: Status, install: bool) {
    if h.is_null() {
        let (state, hidden) = finish_selection(status, install);
        report(h, state, hidden);
        return;
    }
    if SetTimer(h, TIMER, 120, None) != 0 {
        if let Ok(worker) = thread::Builder::new()
            .name("GoViet language bar".into())
            .spawn(move || finish_selection(status, install))
        {
            PENDING.with(|slot| slot.replace(Some(worker)));
            controls(h, false);
            return;
        }
        KillTimer(h, TIMER);
    }
    report(h, status, false);
}
pub(in crate::setup) unsafe fn poll(h: HWND) {
    if IsWindowEnabled(h) == 0 {
        return;
    }
    let job = PENDING.with_borrow_mut(|p| p.take_if(|worker| worker.is_finished()));
    if let Some(worker) = job {
        KillTimer(h, TIMER);
        controls(h, true);
        let (state, hidden) = worker.join().unwrap_or((Status::Unknown, false));
        report(h, state, hidden);
    }
}
unsafe fn report(h: HWND, status: Status, hidden: bool) {
    if status != Status::Selected {
        notice(h, message(status));
    } else if hidden {
        notice(h,ui("Đã chuyển sang Gõ Việt, đặt làm mặc định và ẩn ENG/VIE. Bạn vẫn có thể đổi bàn phím bằng Win + Space.","Gõ Việt is active and set as default. ENG/VIE is hidden. You can still switch keyboards with Win + Space."));
    } else {
        let warning = ui(
            "Chưa thể xác nhận trạng thái bàn phím hoặc thanh ngôn ngữ. Chỉ ẩn ENG/VIE khi Gõ Việt đang được chọn và là bàn phím mặc định. Hãy kiểm tra Cài đặt bàn phím nâng cao.",
            "Could not verify the keyboard or language bar. ENG/VIE is hidden only when Gõ Việt is active and is the default. Check Advanced keyboard settings.",
        );
        notice(h, warning);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn late_registration_can_recover_but_unverified_files_stop_immediately() {
        use Status::*;
        let mut steps = [Incomplete, Unknown, Disabled, NotListed, Selected].into_iter();
        assert_eq!(
            complete_selection(Incomplete, || true, || steps.next().unwrap(), |_| {}),
            Selected
        );
        assert_eq!(
            complete_selection(Incomplete, || false, || InvalidFiles, |_| {}),
            InvalidFiles
        );
        assert_eq!(
            complete_selection(Selected, || false, || Selected, |_| {}),
            NotSelected
        );
    }
    #[test]
    fn setup_retries_both_default_and_active_selection_before_hiding() {
        use Status::*;
        for initial in [
            NotSelected,
            DefaultUnconfirmed,
            NotListed,
            Disabled,
            Selected,
        ] {
            let mut ready = [false, true].into_iter();
            let mut retries = 0;
            let state = complete_selection(
                initial,
                || ready.next().unwrap(),
                || {
                    retries += 1;
                    Selected
                },
                |_| {},
            );
            assert_eq!(state, Selected);
            assert!((1..=2).contains(&retries));
        }
        assert_eq!(
            complete_selection(Selected, || true, || panic!(), |_| panic!()),
            Selected
        );
        assert_eq!(
            complete_selection(NotSelected, || false, || DefaultUnconfirmed, |_| {}),
            DefaultUnconfirmed
        );
    }
    #[test]
    fn delayed_bar_is_retried_but_never_polled_forever() {
        for (responses, success, expected) in [
            (&[true, true][..], true, 1),
            (&[true, false, true, true], true, 2),
            (&[false, false, true, true], true, 3),
            (&[false, false, false], false, 3),
            (&[true, false, true, false, true, false], false, 3),
        ] {
            let mut responses = responses.iter().copied();
            let mut calls = 0;
            assert_eq!(
                ensure_hidden(
                    || true,
                    || {
                        calls += 1;
                        true
                    },
                    || responses.next().unwrap(),
                    |_| {}
                ),
                success
            );
            assert_eq!(calls, expected);
            assert!(responses.next().is_none());
        }
        assert!(!ensure_hidden(
            || true,
            || false,
            || panic!("cannot assume a failed change worked"),
            |_| {}
        ));
    }

    #[test]
    fn never_hide_if_the_default_or_active_keyboard_is_unconfirmed() {
        assert!(!ensure_hidden(
            || false,
            || panic!("unexpected desktop change"),
            || true,
            |_| {}
        ));
        let mut checks = [true, false].into_iter();
        assert!(!ensure_hidden(
            || checks.next().unwrap(),
            || true,
            || true,
            |_| {}
        ));
    }
    #[test]
    fn setup_polls_only_while_the_worker_is_running() {
        unsafe {
            let h = create();
            let (send, recv) = std::sync::mpsc::channel();
            let job = thread::spawn(move || recv.recv().unwrap());
            PENDING.with(|slot| slot.replace(Some(job)));
            controls(h, false);
            crate::setup::poll(h);
            assert!(crate::setup::blocked(INSTALL));
            assert_ne!(IsWindowEnabled(h), 0);
            send.send((Status::Selected, true)).unwrap();
            for _ in 0..100 {
                if !busy() {
                    break;
                }
                thread::sleep(Duration::from_millis(5));
                crate::setup::poll(h);
            }
            assert!(!crate::setup::busy());
            assert_ne!(IsWindowEnabled(GetDlgItem(h, INSTALL)), 0);
            DestroyWindow(h);
        }
    }

    #[test]
    fn can_read_language_bar_preference() {
        assert!(unsafe { legacy_bar() }.is_some());
    }

    #[test]
    #[ignore = "temporarily displays the user's language bar, then hides it; requires consent"]
    fn hide_real_floating_bar() {
        unsafe {
            // Always attempt restoration before checking assertions.
            let off = set_legacy(false);
            thread::sleep(Duration::from_millis(180));
            let shown = save(0) && set_legacy(true);
            thread::sleep(Duration::from_millis(650));
            let seen = floating();
            let hidden = hide_when(|| true);
            thread::sleep(Duration::from_millis(500));
            let remains = floating();
            assert!(off && shown && seen && hidden && !remains);
        }
    }
}
