use super::*;
use windows::{
    core::{Interface, GUID},
    Win32::{
        System::Com::*,
        UI::{Input::KeyboardAndMouse::HKL, TextServices::*},
    },
};

const VI: u16 = 0x042a;
const US: u16 = 0x0409;
fn us_layout(layout: HKL) -> bool {
    layout.0 as usize as u32 == 0x04090409
}
// Keep only existing window identities, never text. A suspended window may
// accept its pending request only once it resumes. The existing Portable
// focus observer can retry once without a timer, polling or another hook.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Window {
    hwnd: usize,
    pid: u32,
    thread: u32,
    layout: usize,
}
static LEFTOVER: std::sync::Mutex<Vec<Window>> = std::sync::Mutex::new(Vec::new());
impl Window {
    unsafe fn capture(hwnd: HWND) -> Option<Self> {
        let mut pid = 0;
        let thread = GetWindowThreadProcessId(hwnd, &mut pid);
        if thread == 0 || pid == 0 {
            return None;
        }
        let layout = GetKeyboardLayout(thread) as usize;
        Some(Self {
            hwnd: hwnd as usize,
            pid,
            thread,
            layout,
        })
    }
    unsafe fn request(self, us: HKL) {
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let target = if GetGUIThreadInfo(self.thread, &mut info) != 0
            && !info.hwndFocus.is_null()
            && GetWindowThreadProcessId(info.hwndFocus, null_mut()) == self.thread
        {
            info.hwndFocus
        } else {
            self.hwnd as HWND
        };
        PostMessageW(target, WM_INPUTLANGCHANGEREQUEST, 0, us.0 as isize);
    }
}
fn take_for_focus(pending: &mut Vec<Window>, now: Window) -> bool {
    let Some(i) = pending
        .iter()
        .position(|w| w.hwnd == now.hwnd || w.thread == now.thread)
    else {
        return false;
    };
    pending.swap_remove(i) == now && now.layout as u16 == VI
}
pub(crate) unsafe fn retry_focused_layout() {
    let Ok(mut pending) = LEFTOVER.lock() else {
        return;
    };
    if pending.is_empty() {
        return;
    }
    let Some(now) = Window::capture(GetForegroundWindow()) else {
        return;
    };
    let retry = take_for_focus(&mut pending, now);
    drop(pending);
    if !retry {
        return;
    }
    if let Some(us) = us_handle() {
        if Window::capture(GetForegroundWindow()) == Some(now) {
            now.request(us);
        }
    }
}
unsafe fn release_vietnamese_layouts(us: HKL) -> Vec<Window> {
    unsafe extern "system" fn request(hwnd: HWND, data: LPARAM) -> i32 {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let Some(window) = Window::capture(hwnd) else {
            return 1;
        };
        let (us, seen) = &mut *(data as *mut (HKL, Vec<Window>));
        if window.layout as u16 == VI && !seen.iter().any(|w| w.thread == window.thread) {
            window.request(*us);
            seen.push(window);
        }
        1
    }
    let mut data = (us, Vec::<Window>::new());
    EnumWindows(Some(request), std::ptr::addr_of_mut!(data) as LPARAM);
    data.1
}
unsafe fn remember_leftovers(windows: Vec<Window>) {
    if windows.is_empty() {
        if let Ok(mut pending) = LEFTOVER.lock() {
            pending.clear();
        }
        return;
    }
    // Check once after hosts have had a chance to process the posted change.
    // No late request for a window which accepted the original switch.
    let _ = std::thread::Builder::new().spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(350));
        let windows = windows
            .into_iter()
            .filter(|w| Window::capture(w.hwnd as HWND) == Some(*w))
            .collect();
        if let Ok(mut pending) = LEFTOVER.lock() {
            *pending = windows;
        }
    });
}

unsafe fn loaded() -> Option<Vec<HKL>> {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayoutList;
    let count = GetKeyboardLayoutList(None);
    if !(1..=1024).contains(&count) {
        return None;
    }
    let mut layouts = vec![HKL::default(); count as usize];
    let n = GetKeyboardLayoutList(Some(&mut layouts));
    if n <= 0 || n > count {
        return None;
    }
    layouts.truncate(n as usize);
    Some(layouts)
}
unsafe fn us_handle() -> Option<HKL> {
    loaded()?.into_iter().find(|&h| us_layout(h))
}

unsafe fn activate_us() -> windows::core::Result<bool> {
    let Some(us) = us_handle() else {
        return Ok(false);
    };
    let thread: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
    thread.Activate()?;
    let result = (|| -> windows::core::Result<bool> {
        let profiles: ITfInputProcessorProfiles =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        let manager: ITfInputProcessorProfileMgr = profiles.cast()?;
        if profiles.GetCurrentLanguage()? != US {
            profiles.ChangeCurrentLanguage(US)?;
        }
        manager.ActivateProfile(
            TF_PROFILETYPE_KEYBOARDLAYOUT,
            US,
            &GUID::zeroed(),
            &GUID::zeroed(),
            us,
            TF_IPPMF_FORSESSION,
        )?;
        let mut active = TF_INPUTPROCESSORPROFILE::default();
        manager.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active)?;
        Ok(active.dwProfileType == TF_PROFILETYPE_KEYBOARDLAYOUT
            && active.langid == US
            && active.hkl == us)
    })();
    if matches!(result, Ok(true)) {
        remember_leftovers(release_vietnamese_layouts(us));
    }
    let _ = thread.Deactivate();
    result
}
pub(crate) unsafe fn portable_layout() -> bool {
    let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if init.is_err() && init != windows::Win32::Foundation::RPC_E_CHANGED_MODE {
        return false;
    }
    let result = activate_us();
    if init.is_ok() {
        CoUninitialize();
    }
    #[cfg(test)]
    eprintln!("US session activation: {result:?}");
    result.unwrap_or(false)
}

#[test]
fn retry_only_once_for_the_same_window_and_unchanged_layout() {
    let w = Window {
        hwnd: 12,
        pid: 34,
        thread: 56,
        layout: VI as usize,
    };
    let mut pending = vec![w];
    assert!(take_for_focus(&mut pending, w));
    assert!(!take_for_focus(&mut pending, w));
    for changed in [
        Window {
            layout: US as usize,
            ..w
        },
        Window { pid: 99, ..w },
        Window { hwnd: 11, ..w },
    ] {
        pending.push(w);
        assert!(!take_for_focus(&mut pending, changed));
        assert!(!take_for_focus(&mut pending, w));
    }
}
