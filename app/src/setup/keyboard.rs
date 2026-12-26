//! Machine registration, the user's enabled keyboards, and the active TSF
//! profile are separate states. Only a confirmed install or repair changes the user default.
use super::*;
use windows::{
    core::{Interface, GUID},
    Win32::{
        System::Com::*,
        UI::{Input::KeyboardAndMouse::HKL, TextServices::*},
    },
};

pub const ARG: &str = "--repair-keyboard";
pub const FINISH: &str = "--finish-keyboard-setup";
const SERVICE: GUID = GUID::from_u128(0x5b306678_4e62_4dd9_b1f3_3e80a3ef8c6c);
const ID: GUID = GUID::from_u128(0x39f058a4_287a_40ee_a40a_25c07d182626);
const VI: u16 = 0x042a;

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
#[cfg(test)]
unsafe fn listed_by(call: Enumerate, default_only: bool) -> Option<bool> {
    read_layouts(call).map(|rows| contains_ours(&rows, default_only))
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Status {
    Unknown,
    Incomplete,
    InvalidFiles,
    Disabled,
    NotListed,
    DefaultUnconfirmed,
    NotSelected,
    Selected,
}

fn status(enabled: bool, in_list: Option<bool>, selected: bool, default: bool) -> Status {
    if !enabled {
        return Status::Disabled;
    }
    match in_list {
        None => Status::Unknown,
        Some(false) => Status::NotListed,
        Some(true) if !default => Status::DefaultUnconfirmed,
        Some(true) if !selected => Status::NotSelected,
        Some(true) => Status::Selected,
    }
}

fn ours(p: &TF_INPUTPROCESSORPROFILE) -> bool {
    matches(p.dwProfileType, p.langid, p.clsid, p.guidProfile)
}

// A new worker has its own COM apartment. Recheck both the account
// default and the live TSF keyboard without activating a different layout.
unsafe fn confirmed_default() -> bool {
    if listed(true) != Some(true) {
        return false;
    }
    let Ok(thread): windows::core::Result<ITfThreadMgr> =
        CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)
    else {
        return false;
    };
    if thread.Activate().is_err() {
        return false;
    }
    let active = CoCreateInstance::<_, ITfInputProcessorProfiles>(
        &CLSID_TF_InputProcessorProfiles,
        None,
        CLSCTX_INPROC_SERVER,
    )
    .and_then(|profiles| profiles.cast::<ITfInputProcessorProfileMgr>())
    .is_ok_and(|manager| active_ours(&manager));
    let _ = thread.Deactivate();
    active
}
unsafe fn active_ours(manager: &ITfInputProcessorProfileMgr) -> bool {
    let mut active = TF_INPUTPROCESSORPROFILE::default();
    manager
        .GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active)
        .is_ok()
        && ours(&active)
}

// Select the installed US keyboard for this desktop only. Do not persist a
// new default, add a layout, or change the user's other enabled profiles.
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
    if !retry
        || !no_server()
        || !configured().is_some_and(|rows| rows.iter().all(|e| e.language != VI))
    {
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
        if !no_server() {
            return;
        }
        let windows = windows
            .into_iter()
            .filter(|w| Window::capture(w.hwnd as HWND) == Some(*w))
            .collect();
        if let Ok(mut pending) = LEFTOVER.lock() {
            *pending = windows;
        }
        retire_fallback();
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

// Called while already elevated for removal. Never write per-user language
// preferences from this process. Only the UI can choose the account default.
pub(super) unsafe fn release_for_removal() {
    if let Some(us) = us_handle() {
        release_vietnamese_layouts(us);
    }
}

const BUILTIN_VI: u32 = 0x042a042a;
fn orphan(layout: HKL, entries: &[Layout]) -> bool {
    layout.0 as usize as u32 == BUILTIN_VI
        && entries.iter().any(|e| {
            e.language == US && e.kind == TF_PROFILETYPE_KEYBOARDLAYOUT && e.flags & 2 == 0
        })
        && !entries.iter().any(|e| e.language == VI)
}
// A built-in fallback can remain loaded after TSF removal. Never uninstall
// or delete a keyboard. Windows refuses to unload an HKL still in use.
pub(super) unsafe fn retire_fallback() {
    if !no_server() {
        return;
    }
    let Some(layouts) = loaded() else { return };
    if !layouts.iter().any(|h| h.0 as usize as u32 == BUILTIN_VI) {
        return;
    }
    let Some(entries) = configured() else { return };
    if !layouts.iter().any(|&h| us_layout(h)) {
        return;
    }
    for layout in layouts {
        if orphan(layout, &entries) {
            UnloadKeyboardLayout(layout.0);
        }
    }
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
        retire_fallback();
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

unsafe fn select(
    profiles: &ITfInputProcessorProfiles,
    manager: &ITfInputProcessorProfileMgr,
) -> windows::core::Result<bool> {
    let thread: ITfThreadMgr = CoCreateInstance(&CLSID_TF_ThreadMgr, None, CLSCTX_INPROC_SERVER)?;
    thread.Activate()?;
    let result = (|| -> windows::core::Result<bool> {
        let old = profiles.GetCurrentLanguage()?;
        if old != VI {
            profiles.ChangeCurrentLanguage(VI)?;
        }
        let switched = manager
            .ActivateProfile(
                TF_PROFILETYPE_INPUTPROCESSOR,
                VI,
                &SERVICE,
                &ID,
                HKL::default(),
                TF_IPPMF_ENABLEPROFILE | TF_IPPMF_FORSESSION,
            )
            .is_ok()
            && active_ours(manager);
        if !switched && old != VI {
            let _ = profiles.ChangeCurrentLanguage(old);
        }
        Ok(switched)
    })();
    let _ = thread.Deactivate();
    result
}

unsafe fn apply() -> windows::core::Result<Status> {
    let profiles: ITfInputProcessorProfiles =
        CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
    let manager: ITfInputProcessorProfileMgr = profiles.cast()?;
    let mut entry = TF_INPUTPROCESSORPROFILE::default();
    if manager
        .GetProfile(
            TF_PROFILETYPE_INPUTPROCESSOR,
            VI,
            &SERVICE,
            &ID,
            HKL::default(),
            &mut entry,
        )
        .is_err()
        || !ours(&entry)
    {
        return Ok(Status::Incomplete);
    }
    let _ = profiles.EnableLanguageProfile(&SERVICE, VI, &ID, true);
    enable(true);

    // Do not infer success from the return value of InstallLayoutOrTip.
    let enabled = profiles
        .IsEnabledLanguageProfile(&SERVICE, VI, &ID)?
        .as_bool();
    let in_list = listed(false);
    if !enabled || in_list != Some(true) {
        return Ok(status(enabled, in_list, false, false));
    }
    // Explicit setup only. The saved default and live session are independent.
    if listed(true) != Some(true) {
        set_default();
    }
    let selected = select(&profiles, &manager).unwrap_or(false);
    Ok(status(
        enabled,
        in_list,
        selected,
        listed(true) == Some(true),
    ))
}

// Only run from the interactive user's confirmed install/repair path.
unsafe fn set_default() -> bool {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return false;
    }
    let success = GetProcAddress(dll, c"SetDefaultLayoutOrTip".as_ptr().cast()).is_some_and(|f| {
        let set: unsafe extern "system" fn(*const u16, u32) -> i32 = std::mem::transmute(f);
        set(wide(PROFILE).as_ptr(), 0) != 0
    });
    FreeLibrary(dll);
    success
}

// Check both COM views and the already-installed files before activating.
// Never write to the DLLs, re-register them, or open quarantined items here.
thread_local! {static CURRENT: Cell<Option<bool>>=const{Cell::new(None)};}
pub fn invalidate() {
    CURRENT.set(None);
}
pub fn current() -> bool {
    if let Some(same) = CURRENT.get() {
        return same;
    }
    let same = cfg!(test) || unsafe { installed_files(false) };
    CURRENT.set(Some(same));
    same
}

pub(super) unsafe fn installed_files(allow_previous: bool) -> bool {
    inspect_registered().is_ok_and(|current| current || allow_previous)
}

// Ok(false) means an official older pair or a mixed official installation.
// Keep sharing failures distinct from files that cannot be trusted.
pub(super) unsafe fn inspect_registered() -> Result<bool, u32> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::System::Registry::*;
    let folder = program_folder()?;
    let mut current = true;
    let clsid = format!(r"CLSID\{{{SERVICE:?}}}\InprocServer32");
    let key = wide(&clsid);
    let machine = wide(&format!(r"Software\Classes\{clsid}"));
    for (system, name, _, expected) in PACKAGES {
        let view = if system == CSIDL_SYSTEMX86 {
            RRF_SUBKEY_WOW6432KEY
        } else {
            RRF_SUBKEY_WOW6464KEY
        };
        let path = folder.join(name);
        if ![(HKEY_LOCAL_MACHINE, &machine), (HKEY_CLASSES_ROOT, &key)]
            .into_iter()
            .all(|(root, key)| {
                let mut buf = [0u16; 512];
                let mut size = size_of::<[u16; 512]>() as u32;
                if RegGetValueW(
                    root,
                    key.as_ptr(),
                    null(),
                    RRF_RT_REG_SZ | view,
                    null_mut(),
                    buf.as_mut_ptr().cast(),
                    &mut size,
                ) != 0
                {
                    return false;
                }
                let len = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
                path.as_os_str()
                    .eq_ignore_ascii_case(OsString::from_wide(&buf[..len]))
            })
        {
            return Err(UNVERIFIED);
        }
        current &= cleanup::verified(&path, system, expected)?.ok_or(UNVERIFIED)?;
    }
    Ok(current)
}

pub(crate) mod consent;
mod indicator;
pub(super) use indicator::{busy, poll};

unsafe fn run(h: HWND, install: bool) {
    if !installed_files(!install) {
        notice(h, message(Status::InvalidFiles));
        return;
    }
    // Selecting the TSF profile alone would still pass through English keys
    // when the previous Portable session ended in E.
    if install {
        if start_vietnamese() {
            let owner = FindWindowW(CLASS, null());
            if !owner.is_null() {
                PostMessageW(owner, MODE_CHANGE, 0, 0);
            }
        } else {
            notice(h,ui("Không lưu được chế độ tiếng Việt. Hãy kiểm tra quyền ghi thiết lập rồi chọn V.","Could not save Vietnamese mode. Check settings permissions and select V."));
        }
    }
    let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if init.is_err() && init != windows::Win32::Foundation::RPC_E_CHANGED_MODE {
        notice(h, message(Status::Unknown));
        return;
    }
    let result = apply().unwrap_or(Status::Unknown);
    if init.is_ok() {
        CoUninitialize();
    }
    indicator::finish(h, result, install);
}

fn start_vietnamese() -> bool {
    let flags = settings::read();
    flags & telex::smart::ENGLISH == 0 || settings::write(flags & !telex::smart::ENGLISH)
}

fn message(result: Status) -> &'static str {
    match result {
        Status::InvalidFiles => ui("Chưa thể xác minh hai tệp GoViet32.dll và GoViet64.dll hoặc đường dẫn đăng ký. Đã dừng kích hoạt. Nếu phần mềm diệt virus cảnh báo, hãy giữ tệp cách ly và không thêm ngoại lệ.",
            "Could not verify the installed GoViet32.dll and GoViet64.dll files or their registered paths. Activation stopped. If an antivirus alert appears, keep the file quarantined and do not add exclusions."),
        Status::Selected => ui("Windows xác nhận Gõ Việt đang hoạt động và là bàn phím mặc định của tài khoản này. Bạn vẫn có thể dùng Win + Space để đổi bàn phím.",
            "Windows confirms Gõ Việt is active and is your default keyboard. You can still switch keyboards with Win + Space."),
        Status::DefaultUnconfirmed => ui("Windows đã liệt kê Gõ Việt nhưng chưa xác nhận bàn phím mặc định. Vào Cài đặt Windows → Thời gian & ngôn ngữ → Nhập → Cài đặt bàn phím nâng cao và chọn Gõ Việt.",
            "Windows lists Gõ Việt but did not confirm it as default. Choose Gõ Việt in Settings → Time & language → Typing → Advanced keyboard settings."),
        Status::NotSelected => ui("Gõ Việt đã được đặt mặc định. Nếu chưa gõ được trong phiên này, nhấn Win + Space và chọn Gõ Việt.",
            "Gõ Việt is your default keyboard. If it is not active yet, select it with Win + Space."),
        Status::NotListed => ui("Windows đã bật hồ sơ nhưng danh sách bàn phím chưa có Gõ Việt. Vào Settings → Time & language → Language & region → Vietnamese → Language options → Add a keyboard. Chọn Gõ Việt nếu có.",
            "The profile is enabled but missing from the keyboard list. Open Settings → Time & language → Language & region → Vietnamese → Language options → Add a keyboard. Select Gõ Việt if available."),
        Status::Disabled => ui("Windows chưa bật Gõ Việt cho tài khoản này. Kiểm tra mục Bàn phím trong tùy chọn Tiếng Việt và chính sách của máy.",
            "Windows has not enabled Gõ Việt for this account. Check your Vietnamese keyboard list and device policies."),
        Status::Incomplete => ui("Windows không tìm thấy hồ sơ Gõ Việt đã đăng ký. Kiểm tra lịch sử bảo vệ của phần mềm diệt virus. Nếu có cảnh báo, giữ tệp cách ly và dừng cài đặt.",
            "Windows could not find the registered Gõ Việt profile. Check your antivirus history. If there is an alert, leave the file in quarantine and stop setup."),
        Status::Unknown => ui("Chưa đọc được trạng thái bàn phím. Hãy kiểm tra Win + Space và thử lại từ tài khoản Windows đang đăng nhập.",
            "Could not verify keyboard status. Check Win + Space and try again from your signed-in account."),
    }
}

pub unsafe fn after_install(h: HWND) {
    if IsUserAnAdmin() != 0 {
        desktop_prompt(h, true);
    } else {
        run(h, true);
    }
}

pub unsafe fn repair(h: HWND) {
    desktop_prompt(h, false);
}
pub(crate) unsafe fn desktop_setup(install: bool, ticket: Option<String>) {
    if install && IsUserAnAdmin() == 0 && ticket.is_some_and(|id| consent::take(&id)) {
        run(null_mut(), true);
    } else {
        confirm_repair(null_mut(), install);
    }
}
unsafe fn desktop_prompt(h: HWND, install: bool) {
    if IsUserAnAdmin() != 0 {
        // Activate only on the interactive desktop, never as administrator.
        if relaunch::desktop_keyboard_repair(h, install).is_err() {
            notice(
                h,
                ui(
                    "Hãy mở Gõ Việt với quyền thường rồi chọn Bật lại.",
                    "Open Gõ Việt as a standard user and click Enable again.",
                ),
            );
        }
    } else {
        confirm_repair(h, install);
    }
}

pub unsafe fn confirm_repair(h: HWND, install: bool) {
    if IsUserAnAdmin() != 0 || !installed() {
        notice(
            h,
            message(if !installed() {
                Status::Incomplete
            } else {
                Status::Unknown
            }),
        );
        return;
    }
    let prompt = ui("Tự chuyển sang Gõ Việt ngay, đặt làm bàn phím mặc định khi đăng nhập rồi ẩn ENG/VIE và thanh ngôn ngữ nổi? Win + Space và các bàn phím khác vẫn dùng được.",
            "Switch to Gõ Việt now, make it the default at sign-in, then hide ENG/VIE and the floating language bar? Win + Space and other keyboards remain available.");
    if popup::confirm(
        h,
        ui("Thiết lập Gõ Việt", "Set up Gõ Việt"),
        prompt,
        ui("Bật và chọn", "Enable and use"),
    ) {
        run(h, install);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installing_from_english_only_changes_the_input_mode() {
        let flags = settings::read() | telex::smart::VNI;
        assert!(settings::write(flags | telex::smart::ENGLISH));
        assert!(start_vietnamese());
        assert_eq!(settings::read(), flags & !telex::smart::ENGLISH);
    }

    #[test]
    fn validate_both_installed_payloads() {
        let temp = std::env::temp_dir().join(format!("goviet-check-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        for (system, name, packed, expected) in PACKAGES {
            let path = temp.join(name);
            assert!(!matches!(
                cleanup::verified(&path, system, expected),
                Ok(Some(true))
            ));
            fs::write(&path, unpack(packed, expected).unwrap()).unwrap();
            assert!(matches!(
                cleanup::verified(&path, system, expected),
                Ok(Some(true))
            ));
            fs::write(&path, b"incomplete").unwrap();
            assert!(!matches!(
                cleanup::verified(&path, system, expected),
                Ok(Some(true))
            ));
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(temp).unwrap();
    }

    #[test]
    #[ignore = "changes the live session layout, requires user consent"]
    fn use_us_for_this_session() {
        assert!(unsafe { portable_layout() });
    }

    #[test]
    fn focus_retry_only_once_for_an_unchanged_window() {
        let old = Window {
            hwnd: 11,
            thread: 7,
            pid: 1,
            layout: 0x0409042a,
        };
        let mut pending = vec![old];
        assert!(!take_for_focus(
            &mut pending,
            Window {
                thread: 10,
                hwnd: 12,
                ..old
            }
        ));
        assert!(take_for_focus(&mut pending, old));
        assert!(!take_for_focus(&mut pending, old));
        for changed in [
            Window { pid: 2, ..old },
            Window { hwnd: 19, ..old },
            Window {
                layout: 0x04090409,
                ..old
            },
            Window {
                layout: 0x042a042a,
                ..old
            },
        ] {
            let mut list = vec![old];
            assert!(!take_for_focus(&mut list, changed));
            assert!(list.is_empty());
        }
    }
    #[test]
    fn preserves_user_keyboards_when_retiring_fallback() {
        let mut us: Layout = unsafe { std::mem::zeroed() };
        us.language = US;
        us.kind = TF_PROFILETYPE_KEYBOARDLAYOUT;
        let mut vi = us;
        vi.language = VI;
        let old = HKL(BUILTIN_VI as usize as *mut _);
        assert!(orphan(old, &[us]));
        assert!(!orphan(old, &[us, vi]));
        vi.flags = 2;
        assert!(!orphan(old, &[us, vi]));
        assert!(!orphan(old, &[]));
        assert!(!orphan(HKL(0x0409042ausize as *mut _), &[us]));
        assert!(!orphan(HKL(0x04090409usize as *mut _), &[us]));
    }
    #[test]
    fn portable_uses_us_not_a_vietnamese_layout_with_us_keys() {
        for (layout, ok) in [
            (0x04090409usize, true),
            (0x0409042a, false),
            (0x042a042a, false),
            (0x00020409, false),
        ] {
            assert_eq!(us_layout(HKL(layout as *mut _)), ok);
        }
    }
    #[test]
    fn enabled_does_not_imply_listed_or_active() {
        assert_eq!(status(false, Some(true), true, true), Status::Disabled);
        assert_eq!(status(true, None, false, false), Status::Unknown);
        assert_eq!(status(true, Some(false), true, true), Status::NotListed);
        assert_eq!(
            status(true, Some(true), true, false),
            Status::DefaultUnconfirmed
        );
        assert_eq!(status(true, Some(true), false, true), Status::NotSelected);
        assert_eq!(status(true, Some(true), true, true), Status::Selected);
    }

    #[test]
    fn keyboard_identity_includes_language_and_both_guids() {
        assert_eq!(size_of::<Layout>(), 584);
        assert_eq!(format!("0x{VI:04X}:{{{SERVICE:?}}}{{{ID:?}}}"), PROFILE);
        assert!(matches(1, VI, SERVICE, ID));
        assert!(!matches(2, VI, SERVICE, ID));
        assert!(!matches(1, 0x0409, SERVICE, ID));
        assert!(!matches(1, VI, GUID::zeroed(), ID));
        assert!(!matches(1, VI, SERVICE, GUID::zeroed()));
    }

    #[test]
    fn lists_only_returned_profiles() {
        unsafe extern "system" fn sample(
            _: *const u16,
            _: *const u16,
            _: *const u16,
            out: *mut Layout,
            n: u32,
        ) -> u32 {
            if out.is_null() {
                return 2;
            }
            if n != 2 {
                return 0;
            }
            let second = &mut *out.add(1);
            second.kind = TF_PROFILETYPE_INPUTPROCESSOR;
            second.language = VI;
            second.service = SERVICE;
            second.profile = ID;
            2
        }
        unsafe extern "system" fn marked<const FLAG: u32>(
            a: *const u16,
            b: *const u16,
            c: *const u16,
            out: *mut Layout,
            n: u32,
        ) -> u32 {
            let count = sample(a, b, c, out, n);
            if count == 2 && !out.is_null() {
                (*out.add(1)).flags = FLAG;
            }
            count
        }
        unsafe extern "system" fn shortened(
            a: *const u16,
            b: *const u16,
            c: *const u16,
            out: *mut Layout,
            n: u32,
        ) -> u32 {
            if sample(a, b, c, out, n) == 2 && !out.is_null() {
                1
            } else {
                2
            }
        }
        unsafe {
            assert_eq!(listed_by(sample, false), Some(true));
            assert_eq!(listed_by(sample, true), Some(false));
            assert_eq!(listed_by(marked::<1>, true), Some(true));
            assert_eq!(listed_by(marked::<2>, false), Some(false));
            assert_eq!(listed_by(marked::<3>, true), Some(false));
            assert_eq!(listed_by(shortened, false), Some(false));
        }
    }

    #[test]
    fn read_windows_keyboard_list_without_changing_it() {
        assert!(unsafe { listed(false) }.is_some());
    }
}
