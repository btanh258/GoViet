//! Machine registration, the user's enabled keyboards, and the active TSF
//! profile are separate states. Only a user-confirmed repair switches input.
use super::*;
use windows::{
    core::{Interface, GUID},
    Win32::{
        System::Com::*,
        UI::{Input::KeyboardAndMouse::HKL, TextServices::*},
    },
};

pub const ARG: &str = "--repair-keyboard";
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

unsafe fn listed_by(call: Enumerate) -> Option<bool> {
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
    Some(
        entries[..n as usize]
            .iter()
            .any(|e| matches(e.kind, e.language, e.service, e.profile)),
    )
}

unsafe fn listed() -> Option<bool> {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return None;
    }
    let found = GetProcAddress(dll, c"EnumEnabledLayoutOrTip".as_ptr().cast()).and_then(|f| {
        listed_by(std::mem::transmute::<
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
    Listed,
    NotSelected,
    Selected,
}

fn status(enabled: bool, in_list: Option<bool>, selected: Option<bool>) -> Status {
    if !enabled {
        return Status::Disabled;
    }
    match (in_list, selected) {
        (None, _) => Status::Unknown,
        (Some(false), _) => Status::NotListed,
        (Some(true), None) => Status::Listed,
        (Some(true), Some(false)) => Status::NotSelected,
        (Some(true), Some(true)) => Status::Selected,
    }
}

fn ours(p: &TF_INPUTPROCESSORPROFILE) -> bool {
    matches(p.dwProfileType, p.langid, p.clsid, p.guidProfile)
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
        let mut active = TF_INPUTPROCESSORPROFILE::default();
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
            && manager
                .GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut active)
                .is_ok()
            && ours(&active);
        if !switched && old != VI {
            let _ = profiles.ChangeCurrentLanguage(old);
        }
        Ok(switched)
    })();
    let _ = thread.Deactivate();
    result
}

unsafe fn apply(switch: bool) -> windows::core::Result<Status> {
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
    let selected = switch.then(|| select(&profiles, &manager).unwrap_or(false));
    // Do not infer success from the return value of InstallLayoutOrTip.
    let enabled = profiles
        .IsEnabledLanguageProfile(&SERVICE, VI, &ID)?
        .as_bool();
    Ok(status(enabled, listed(), selected))
}

fn valid_file(path: &Path, system: u32, expected: &[u8; 32]) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.is_file() && m.len() <= 4 * 1024 * 1024)
        && fs::read(path).is_ok_and(|bytes| {
            Sha256::digest(&bytes)[..] == expected[..] || previous_package(system, &bytes)
        })
}

// Check both COM views and the already-installed files before activating.
// Never write to the DLLs, re-register them, or open quarantined items here.
unsafe fn installed_files() -> bool {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::System::Registry::*;
    let Ok(root) = directory(CSIDL_PROGRAM_FILES) else {
        return false;
    };
    let folder = root.join("GoViet");
    let key = wide(&format!(r"CLSID\{{{SERVICE:?}}}\InprocServer32"));
    PACKAGES.iter().all(|&(system, name, _, expected)| {
        let view = if system == CSIDL_SYSTEMX86 {
            RRF_SUBKEY_WOW6432KEY
        } else {
            RRF_SUBKEY_WOW6464KEY
        };
        let mut buf = [0u16; 512];
        let mut size = size_of::<[u16; 512]>() as u32;
        if RegGetValueW(
            HKEY_CLASSES_ROOT,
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
        let path = folder.join(name);
        path.as_os_str()
            .eq_ignore_ascii_case(OsString::from_wide(&buf[..len]))
            && valid_file(&path, system, expected)
    })
}

unsafe fn run(switch: bool) -> Status {
    if !installed_files() {
        return Status::InvalidFiles;
    }
    let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if init.is_err() && init != windows::Win32::Foundation::RPC_E_CHANGED_MODE {
        return Status::Unknown;
    }
    let result = apply(switch).unwrap_or(Status::Unknown);
    if init.is_ok() {
        CoUninitialize();
    }
    result
}

fn message(result: Status) -> &'static str {
    match result {
        Status::InvalidFiles => ui("Chưa thể xác minh hai tệp GoViet32.dll và GoViet64.dll hoặc đường dẫn đăng ký. Đã dừng kích hoạt. Nếu phần mềm diệt virus cảnh báo, hãy giữ tệp cách ly và không thêm ngoại lệ.",
            "Could not verify the installed GoViet32.dll and GoViet64.dll files or their registered paths. Activation stopped. If an antivirus alert appears, keep the file quarantined and do not add exclusions."),
        Status::Selected => ui("Windows đã xác nhận Gõ Việt có trong danh sách và đang được chọn. Hãy thử gõ trong Notepad. Nếu Win + Space chưa hiện, đăng xuất rồi đăng nhập lại.",
            "Windows lists Gõ Việt and reports it as active. Try typing in Notepad. If Win + Space has not refreshed, sign out and back in."),
        Status::Listed => ui("Windows có Gõ Việt trong danh sách bàn phím. Dùng Win + Space để chọn. Nếu chưa thấy, vào Gõ thử → Bật lại.",
            "Windows lists Gõ Việt. Select it with Win + Space. If it is missing, go to Type → Enable again."),
        Status::NotSelected => ui("Windows có Gõ Việt trong danh sách nhưng chưa xác nhận đang dùng. Hãy thử Win + Space. Nếu vẫn thiếu, đăng xuất rồi đăng nhập lại.",
            "Windows lists Gõ Việt but could not confirm it is active. Try Win + Space. If it is missing, sign out and back in."),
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
    notice(h, message(run(false)));
}

pub unsafe fn repair(h: HWND) {
    if IsUserAnAdmin() != 0 {
        // UAC may have used a different account. Request confirmation on the
        // interactive desktop and never activate a text service as admin.
        if relaunch::desktop_keyboard_repair(h).is_err() {
            notice(
                h,
                ui(
                    "Hãy mở Gõ Việt với quyền thường rồi chọn Bật lại.",
                    "Open Gõ Việt as a standard user and click Enable again.",
                ),
            );
        }
    } else {
        confirm_repair(h);
    }
}

pub unsafe fn confirm_repair(h: HWND) {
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
    if popup::confirm(h, ui("Bật lại Gõ Việt","Enable Gõ Việt"),
        ui("Bật và chọn Gõ Việt cho phiên đăng nhập này? Thao tác này không đổi bàn phím mặc định và không xóa bàn phím khác.",
            "Enable and select Gõ Việt for this desktop session? This keeps your default keyboard and other keyboards."),
        ui("Bật và chọn","Enable and use")) {
        notice(h, message(run(true)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_both_installed_payloads() {
        let temp = std::env::temp_dir().join(format!("goviet-check-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        for (system, name, packed, expected) in PACKAGES {
            let path = temp.join(name);
            assert!(!valid_file(&path, system, expected));
            fs::write(&path, unpack(packed, expected).unwrap()).unwrap();
            assert!(valid_file(&path, system, expected));
            fs::write(&path, b"incomplete").unwrap();
            assert!(!valid_file(&path, system, expected));
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(temp).unwrap();
    }

    #[test]
    fn enabled_does_not_imply_listed_or_active() {
        assert_eq!(status(false, Some(true), Some(true)), Status::Disabled);
        assert_eq!(status(true, None, Some(true)), Status::Unknown);
        assert_eq!(status(true, Some(false), Some(true)), Status::NotListed);
        assert_eq!(status(true, Some(true), None), Status::Listed);
        assert_eq!(status(true, Some(true), Some(false)), Status::NotSelected);
        assert_eq!(status(true, Some(true), Some(true)), Status::Selected);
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
            assert_eq!(listed_by(sample), Some(true));
            assert_eq!(listed_by(shortened), Some(false));
        }
    }

    #[test]
    fn read_windows_keyboard_list_without_changing_it() {
        assert!(unsafe { listed() }.is_some());
    }
}
