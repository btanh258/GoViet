//! Keep one interactive app per Windows session, independent of version,
//! executable path and privilege level.
use super::*;
use windows_sys::Win32::System::Threading::{CreateEventExW, SYNCHRONIZATION_SYNCHRONIZE};

pub struct Instance(HANDLE);
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

unsafe fn acquire(name: *const u16, transfer: bool) -> Option<Instance> {
    // Holding a handle keeps the event alive across the existing READY/GO
    // transfer. The incoming process cannot start input until GO is received.
    SetLastError(0);
    let handle = CreateEventExW(null(), name, 0, SYNCHRONIZATION_SYNCHRONIZE);
    if handle.is_null() {
        return None;
    }
    let guard = Instance(handle);
    (transfer || GetLastError() != ERROR_ALREADY_EXISTS).then_some(guard)
}

pub unsafe fn claim(transfer: bool) -> Option<Instance> {
    acquire(w!("Local\\GoViet.Interactive"), transfer)
}

// Releases before 1.6.12 only checked a version-specific window class.
// Bring the existing app forward without closing an unsaved draft.
pub unsafe fn legacy() -> Option<HWND> {
    let current = env!("CARGO_PKG_VERSION");
    for (major, minor, last) in [
        // 2.1.7 shipped with 2.1.6's class. Search all previous patches.
        (
            env!("CARGO_PKG_VERSION_MAJOR").parse::<u16>().unwrap(),
            env!("CARGO_PKG_VERSION_MINOR").parse::<u16>().unwrap(),
            env!("CARGO_PKG_VERSION_PATCH")
                .parse::<u16>()
                .unwrap()
                .saturating_sub(1),
        ),
        (2, 0, 11),
        (1, 7, 10),
        (1, 6, 13),
        (1, 5, 3),
        (1, 4, 0),
        (1, 3, 1),
    ] {
        for patch in (0..=last).rev() {
            let version = format!("{major}.{minor}.{patch}");
            if version == current {
                continue;
            }
            let name = wide(&format!("GoViet.Telex.{version}"));
            let h = FindWindowW(name.as_ptr(), null());
            if !h.is_null() {
                return Some(h);
            }
        }
    }
    None
}

pub unsafe fn restore(h: HWND) {
    if h.is_null() {
        return;
    }
    ShowWindowAsync(h, SW_RESTORE);
    let popup = GetLastActivePopup(h);
    SetForegroundWindow(if IsWindowVisible(popup) != 0 {
        popup
    } else {
        h
    });
}

#[test]
fn release_window_matches_package_version() {
    use windows::core::PCWSTR;
    let version = env!("CARGO_PKG_VERSION");
    unsafe {
        assert_eq!(PCWSTR(TITLE).to_string().unwrap(), window_title(false));
        let class = PCWSTR(RELEASE_CLASS).to_string().unwrap();
        assert_eq!(class, format!("GoViet.Telex.{version}"));
        // Both 2.1.6 and 2.1.7 keep this window open until READY.
        assert_ne!(class, "GoViet.Telex.2.1.6");
    }
}

#[test]
fn only_transfers_may_overlap() {
    unsafe {
        let name = wide(&format!("Local\\GoViet.Test.{}", std::process::id()));
        let first = acquire(name.as_ptr(), false).unwrap();
        assert!(acquire(name.as_ptr(), false).is_none());
        let second = acquire(name.as_ptr(), true).unwrap();
        drop(first);
        assert!(acquire(name.as_ptr(), false).is_none());
        drop(second);
        assert!(acquire(name.as_ptr(), false).is_some());
    }
}
