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

const SERVICE: GUID = GUID::from_u128(0x5b306678_4e62_4dd9_b1f3_3e80a3ef8c6c);
const ID: GUID = GUID::from_u128(0x39f058a4_287a_40ee_a40a_25c07d182626);
// LAYOUTORTIPPROFILE from input.dll, not TF_INPUTPROCESSORPROFILE.
// https://learn.microsoft.com/windows/win32/tsf/enumenabledlayoutortip
#[repr(C)]
#[derive(Clone, Copy)]
struct Layout {
    kind: u32,
    language: u16,
    service: GUID,
    profile: GUID,
    category: GUID,
    substitute: u32,
    flags: u32,
    name: [u16; 260],
}
type Enumerate =
    unsafe extern "system" fn(*const u16, *const u16, *const u16, *mut Layout, u32) -> u32;

fn matches(kind: u32, language: u16, service: GUID, profile: GUID) -> bool {
    kind == TF_PROFILETYPE_INPUTPROCESSOR && language == VI && service == SERVICE && profile == ID
}

unsafe fn read_layouts(call: Enumerate) -> Option<Vec<Layout>> {
    let count = call(null(), null(), null(), null_mut(), 0);
    if !(1..=1024).contains(&count) {
        return None;
    }
    // A second call can race a layout change. Only inspect entries actually returned.
    let mut entries = vec![std::mem::zeroed::<Layout>(); count as usize];
    let n = call(null(), null(), null(), entries.as_mut_ptr(), count);
    if n == 0 || n > count {
        return None;
    }
    entries.truncate(n as usize);
    Some(entries)
}
fn contains_ours(entries: &[Layout], default_only: bool) -> bool {
    entries.iter().any(|e| {
        const LOT_DEFAULT: u32 = 1;
        const LOT_DISABLED: u32 = 2;
        matches(e.kind, e.language, e.service, e.profile)
            && e.flags & LOT_DISABLED == 0
            && (!default_only || e.flags & LOT_DEFAULT != 0)
    })
}
unsafe fn listed(default_only: bool) -> Option<bool> {
    configured().map(|entries| contains_ours(&entries, default_only))
}
unsafe fn configured() -> Option<Vec<Layout>> {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return None;
    }
    let found = GetProcAddress(dll, c"EnumEnabledLayoutOrTip".as_ptr().cast()).and_then(|f| {
        read_layouts(std::mem::transmute::<
            unsafe extern "system" fn() -> isize,
            Enumerate,
        >(f))
    });
    FreeLibrary(dll);
    found
}
unsafe fn set_default() -> bool {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return false;
    }
    let success = GetProcAddress(dll, c"SetDefaultLayoutOrTip".as_ptr().cast()).is_some_and(|f| {
        let set: unsafe extern "system" fn(*const u16, u32) -> i32 = std::mem::transmute(f);
        set(wide("0x0409:00000409").as_ptr(), 0) != 0
    });
    FreeLibrary(dll);
    success
}

// Preserve unrelated defaults. This operation belongs to the interactive user.
pub(super) unsafe fn prepare_legacy_removal(change_default: bool) -> bool {
    if !portable_layout() {
        return false;
    }
    if change_default && listed(true) == Some(true) && !set_default() {
        return false;
    }
    true
}
pub(super) unsafe fn legacy_listed() -> Option<bool> {
    listed(false)
}
