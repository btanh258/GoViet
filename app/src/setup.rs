use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
};
use windows_sys::Win32::System::Threading::*;
const PROFILE: &str =
    "0x042A:{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}{39F058A4-287A-40EE-A40A-25C07D182626}";
#[cfg(test)]
#[test]
fn verify_payload() {
    let mut folders = Vec::new();
    let originals: [&[u8]; 2] = [
        include_bytes!("../../target/i686-pc-windows-msvc/release/goviet_ime.dll"),
        include_bytes!("../../target/x86_64-pc-windows-msvc/release/goviet_ime.dll"),
    ];
    for (i, (system, _, packed, expected)) in PACKAGES.iter().enumerate() {
        let bytes = unpack(packed, expected).unwrap();
        assert!(bytes == originals[i]);
        assert!(unpack(&packed[..packed.len() / 2], expected).is_err());
        assert!(unpack(packed, &[0; 32]).is_err());
        let dir = directory(*system).unwrap();
        assert!(dir.join("regsvr32.exe").is_file());
        folders.push(dir);
        assert_eq!(&bytes[..2], b"MZ");
        let pe = u32::from_le_bytes(bytes[60..64].try_into().unwrap()) as usize;
        let machine = u16::from_le_bytes(bytes[pe + 4..pe + 6].try_into().unwrap());
        assert_eq!(machine, [0x014c, 0x8664][i]);
        for name in [
            "DllRegisterServer",
            "DllUnregisterServer",
            "DllGetClassObject",
            "DllCanUnloadNow",
        ] {
            assert!(bytes.windows(name.len()).any(|s| s == name.as_bytes()));
        }
    }
    assert_ne!(folders[0], folders[1]);
}
fn unpack(packed: &[u8], expected: &[u8; 32]) -> io::Result<Vec<u8>> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            ui("Gói bộ gõ không hợp lệ.", "Invalid input method package."),
        )
    };
    let bytes = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(packed, 4 * 1024 * 1024)
        .map_err(|_| invalid())?;
    if Sha256::digest(&bytes)[..] != expected[..] {
        return Err(invalid());
    }
    Ok(bytes)
}
type Package = (u32, &'static str, &'static [u8], &'static [u8; 32]);
const PACKAGES: [Package; 2] = [
    (
        CSIDL_SYSTEMX86,
        "GoViet32.dll",
        include_bytes!(concat!(env!("OUT_DIR"), "/GoViet32.zlib")),
        include_bytes!(concat!(env!("OUT_DIR"), "/GoViet32.sha256")),
    ),
    (
        CSIDL_SYSTEM,
        "GoViet64.dll",
        include_bytes!(concat!(env!("OUT_DIR"), "/GoViet64.zlib")),
        include_bytes!(concat!(env!("OUT_DIR"), "/GoViet64.sha256")),
    ),
];
fn directory(id: u32) -> io::Result<PathBuf> {
    let mut buf = [0u16; 260];
    let hr = unsafe { SHGetFolderPathW(null_mut(), id as i32, null_mut(), 0, buf.as_mut_ptr()) };
    if hr != 0 {
        return Err(io::Error::from_raw_os_error(hr));
    }
    let n = buf.iter().position(|c| *c == 0).unwrap_or(0);
    if n == 0 {
        return Err(io::Error::other(ui(
            "Không tìm thấy thư mục Windows.",
            "Windows folder not found.",
        )));
    }
    Ok(PathBuf::from(String::from_utf16_lossy(&buf[..n])))
}
fn register(path: &Path, system: u32, add: bool) -> io::Result<()> {
    let mut cmd = Command::new(directory(system)?.join("regsvr32.exe"));
    cmd.creation_flags(CREATE_NO_WINDOW).arg("/s");
    if !add {
        cmd.arg("/u");
    }
    let status = cmd.arg(path).status()?;
    if !status.success() {
        return Err(io::Error::other(ui_format!(
            "Windows trả mã {status} khi đăng ký {}",
            "Windows returned {status} while registering {}",
            path.display()
        )));
    }
    Ok(())
}
#[cfg(test)]
thread_local! {pub static MOCK_INSTALLED:Cell<bool>=const{Cell::new(false)};}
#[cfg(test)]
pub fn installed() -> bool {
    MOCK_INSTALLED.get()
}
#[cfg(not(test))]
pub fn installed() -> bool {
    use windows_sys::Win32::System::Registry::*;
    unsafe {
        let key =
            wide(r"Software\Classes\CLSID\{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}\InprocServer32");
        let mut len = 0;
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            null(),
            RRF_RT_REG_SZ,
            null_mut(),
            null_mut(),
            &mut len,
        ) == 0
            && len > 0
    }
}
// Uninstallation only. These hashes identify the two embedded DLLs in
// the published 1.5.x and 1.6.0–1.6.9 EXEs. Never register unverified older DLLs.
fn previous_package(system: u32, bytes: &[u8]) -> bool {
    let hashes = match system {
        CSIDL_SYSTEMX86 => [
            "1750683e9f45b882d9094e41f94530d87bc0bb550718e0614173e2d8cd33bbe8",
            "0533beed54ba27abc6b9394c681fa1212c895e240297a4f658d808ac51411d7b",
            "701affa1f3431d6937cf79790ddcb2fdad59234ec3736281402a67ec3ac7f434",
            "a479714372be75ae59699401644aabc25295921b00552d5a95624428ec4a7820",
            "56befc427f14519196ce7ee197c26895c21fc36d1dc2b90311a277447dbbec5c",
            "0893e4cc6aa917fc151e79bb2297f2c22158f6e0c2b88ca525794ddf42d9ac71",
            "210212cd35ce7ab763ca54c499a1502103372dd0dafcc4584d48085b8eb3c398",
            "acaa20faadc5edc3917c6cf0aef3220a2bb7bc09894904f4f35881717087b675",
            "2388d93b0fef4c615cddddbda0ed8b086b1e9b69b19200d7f3ebfff0e34a5042",
            "23736669ed39cfd28e9f70b01bad90ce7dc2fc3ef3cda9445a2940d8a7804f09",
            "92e6eba9b81690810408de7a40847aa6ce11e3c93a75e6d09069a0b11a9ec38b",
            "36b5dacfd0cc6a242db68c4d3714de6d1964987e16f5544e44e18b4760ea609d",
            "52e2530cc548d47f39e8429e43803c97c020f5bc43b9b85be5c6d418a2ebf368",
        ],
        CSIDL_SYSTEM => [
            "f1dd827d479fd9b43ea51ed9bb7ab5c8c0aee3a21c0d4fe6a4246b30e72c5eed",
            "aead01b83343a52887277f60b3ae6b62dedbd0a12606125feae143284a0fc1b8",
            "5c8d437213d6877e653a1e118946ae83692ef37532f18dbcf44f250a237d4702",
            "2c80f970daffb5ef8f1e4232216ab7fd40714aa6b0b6468379d7eadd69471a82",
            "3a4d7b3348c7e74ab590f2f51a439bdea4da2dc754062185461a5496243a6cc0",
            "98d33d51a8b6d8b90deb5abe41afc7015084bba2950504d18873bf2f464e05cf",
            "0115702ee3c2831bda4872bbfdc6c5ac1b55f3e3c98d3712df14d3384a741998",
            "caed3c9e94d89d9cdd4dabb16394e3909caad49355ca0f67d50db7c2cf05b0e8",
            "c8c0a626f75644f66401233058d776abd3647b85eaa806c2a99467a6c3e45179",
            "6dc59f4fff189f57c9857fbc65a478fe3337e4955d181f770aee736443839d97",
            "d8024142728381883ab2165c51aaf2e093d568c31b5686fb440da7873c70f35a",
            "4b91c5c4ab871e9828245c9fdd5ab9718555acbd02d0410d3df1cdc51a41a8bf",
            "3cfadab9069c414f2e0d866c17a76737edeb9b4e57dd7fbd66d4b932ceaead7b",
        ],
        _ => return false,
    };
    hashes.contains(&format!("{:x}", Sha256::digest(bytes)).as_str())
}
pub fn modify(add: bool) -> io::Result<()> {
    let home = directory(CSIDL_PROGRAM_FILES)?.join("GoViet");
    if !home.exists() && add {
        fs::create_dir(&home)?;
    }
    if fs::symlink_metadata(&home)?.file_type().is_symlink() || !home.is_dir() {
        return Err(io::Error::other(ui(
            "Đường dẫn cài đặt không hợp lệ.",
            "Invalid installation path.",
        )));
    }
    let mut done = Vec::new();
    for (system, name, packed, expected) in PACKAGES {
        let path = home.join(name);
        let result = (|| {
            if !path.exists() {
                if !add {
                    return Ok(());
                }
                let bytes = unpack(packed, expected)?;
                let mut f = fs::File::create_new(&path)?;
                if let Err(e) = f.write_all(&bytes).and_then(|_| f.sync_all()) {
                    drop(f);
                    let _ = fs::remove_file(&path);
                    return Err(e);
                }
            }
            let present = fs::read(&path)?;
            if Sha256::digest(&present)[..] != expected[..]
                && (add || !previous_package(system, &present))
            {
                return Err(io::Error::other(ui(
                    "Đã có phiên bản khác. Hãy gỡ bằng bản đã cài trước.",
                    "A different version is installed. Uninstall it with the previous app first.",
                )));
            }
            register(&path, system, add)?;
            done.push((path.clone(), system));
            Ok(())
        })();
        if let Err(e) = result {
            if add {
                for (p, s) in done.into_iter().rev() {
                    let _ = register(&p, s, false);
                    let _ = fs::remove_file(p);
                }
            }
            return Err(e);
        }
    }
    if !add {
        for (p, _) in done {
            fs::remove_file(p)?;
        }
        let _ = fs::remove_dir(home);
    }
    Ok(())
}
// Profile selection belongs to the interactive user, never to the elevated helper.
unsafe fn enable(add: bool) -> bool {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return false;
    }
    let ok = if let Some(f) = GetProcAddress(dll, c"InstallLayoutOrTip".as_ptr().cast()) {
        let call: unsafe extern "system" fn(*const u16, u32) -> i32 = std::mem::transmute(f);
        call(wide(PROFILE).as_ptr(), if add { 0 } else { 1 }) != 0
    } else {
        false
    };
    FreeLibrary(dll);
    ok
}
// Machine registration alone doesn't enable an input method for this user.
// Never change the default keyboard or rebuild the user's language list.
unsafe fn user_profile(repair: bool) -> bool {
    use windows::{
        core::GUID,
        Win32::{System::Com::*, UI::TextServices::*},
    };
    const SERVICE: GUID = GUID::from_u128(0x5b306678_4e62_4dd9_b1f3_3e80a3ef8c6c);
    const ID: GUID = GUID::from_u128(0x39f058a4_287a_40ee_a40a_25c07d182626);
    const VI: u16 = 0x042a;
    let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    if init.is_err() && init != windows::Win32::Foundation::RPC_E_CHANGED_MODE {
        return false;
    }
    let ok = (|| -> windows::core::Result<bool> {
        let profiles: ITfInputProcessorProfiles =
            CoCreateInstance(&CLSID_TF_InputProcessorProfiles, None, CLSCTX_INPROC_SERVER)?;
        if repair {
            profiles.EnableLanguageProfile(&SERVICE, VI, &ID, true)?;
        }
        Ok(profiles
            .IsEnabledLanguageProfile(&SERVICE, VI, &ID)?
            .as_bool())
    })();
    if init.is_ok() {
        CoUninitialize();
    }
    ok.unwrap_or(false)
}
fn ensure_profile(
    mut install: impl FnMut() -> bool,
    mut profile: impl FnMut(bool) -> bool,
) -> bool {
    if install() && profile(false) {
        return true;
    }
    if !profile(true) {
        return false;
    }
    install() && profile(false)
}
pub unsafe fn enable_keyboard(h: HWND) {
    if !installed() {
        return;
    }
    let ok = ensure_profile(|| enable(true), |repair| user_profile(repair));
    notice(
        h,
        if ok {
            ui("Windows đã bật Gõ Việt cho tài khoản này. Nhấn Win + Space và chọn Gõ Việt.\n\nNếu danh sách chưa đổi, hãy đăng xuất rồi đăng nhập lại.",
           "Windows enabled Gõ Việt for this account. Press Win + Space and choose Gõ Việt.\n\nIf the list has not refreshed, sign out and back in.")
        } else {
            ui("Bộ gõ đã đăng ký trên máy nhưng chưa xác nhận được bàn phím cho tài khoản này.\n\nMở Cài đặt Windows → Thời gian và ngôn ngữ → Ngôn ngữ và khu vực. Thêm Tiếng Việt nếu thiếu, rồi chọn Bật lại trong Gõ Việt.",
           "Gõ Việt is registered on this PC, but Windows could not confirm the keyboard for this account.\n\nGo to Windows Settings → Time & language → Language & region. Add Vietnamese if missing, then click Enable again in Gõ Việt.")
        },
    );
}
#[test]
fn verify_user_keyboard_after_registration() {
    let mut calls = Vec::new();
    assert!(ensure_profile(
        || true,
        |repair| {
            calls.push(repair);
            true
        }
    ));
    assert_eq!(calls, [false]);
    calls.clear();
    assert!(ensure_profile(
        || true,
        |repair| {
            calls.push(repair);
            calls.len() > 1
        }
    ));
    assert_eq!(calls, [false, true, false]);
    assert!(!ensure_profile(|| true, |repair| repair));
    assert!(!ensure_profile(|| false, |_| true));
    assert!(!ensure_profile(|| true, |_| false));
}
pub unsafe fn setup(h: HWND) {
    let add = !installed();
    let question = if add {
        ui("Cài Gõ Việt cho ứng dụng 32 và 64 bit trên máy này?\n\nCần quyền quản trị. Cài xong, Gõ Việt sẽ tắt Portable và ẩn các nút Portable. Khi đăng nhập, ứng dụng chỉ mở ở khay. Có thể tắt trong Cài đặt.","Install Gõ Việt for 32-bit and 64-bit apps?\n\nRequires administrator approval. Installation turns off Portable and hides its controls. The app will start in the tray at sign-in. You can turn this off in Settings.")
    } else {
        ui("Gỡ Gõ Việt khỏi máy này?\n\nHãy chuyển sang bàn phím tiếng Anh và đóng ứng dụng đang dùng bộ gõ trước khi gỡ.","Uninstall Gõ Việt?\n\nSwitch to ENG and close apps using the input method before removing it.")
    };
    if !popup::confirm(h, "Gõ Việt", question, ui("Tiếp tục", "Continue")) {
        return;
    }
    let Ok(path) = std::env::current_exe() else {
        return;
    };
    let exe: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        hwnd: h,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: exe.as_ptr(),
        lpParameters: if add {
            w!("--install")
        } else {
            w!("--uninstall")
        },
        nShow: SW_HIDE,
        ..Default::default()
    };
    if ShellExecuteExW(&mut info) == 0 {
        let e = GetLastError();
        if e != ERROR_CANCELLED {
            notice(
                h,
                &ui_format!(
                    "Không thể mở trình cài đặt. Mã lỗi {e}.",
                    "Could not start setup. Error {e}."
                ),
            );
        }
        return;
    }
    let resume_if_failed = add && portable::enabled();
    if resume_if_failed {
        portable::stop();
    }
    let mut code = 1;
    // Registration can broadcast changes to every window, including this one.
    // Keep processing messages until the elevated helper returns.
    EnableWindow(h, 0);
    let process = info.hProcess;
    while MsgWaitForMultipleObjects(1, &process, 0, INFINITE, QS_ALLINPUT) == WAIT_OBJECT_0 + 1 {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if msg.message == WM_QUIT {
                PostQuitMessage(msg.wParam as i32);
                CloseHandle(process);
                return;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    EnableWindow(h, 1);
    GetExitCodeProcess(info.hProcess, &mut code);
    CloseHandle(info.hProcess);
    let now = installed();
    if now == add {
        startup::sync_install(h, true);
    } else if resume_if_failed && !portable::start(h) {
        notice(
            h,
            ui(
                "Không bật lại được Portable. Hãy thử mở lại Gõ Việt.",
                "Could not resume Portable. Please reopen Gõ Việt.",
            ),
        );
    }
    if code != 0 || now != add {
        if code == 0 {
            notice(
                h,
                ui(
                    "Không kiểm tra được trạng thái bộ gõ. Vui lòng mở lại Gõ Việt.",
                    "Unable to check installation status. Reopen Gõ Việt.",
                ),
            );
        }
        return;
    }
    if add {
        enable_keyboard(h);
    } else {
        enable(false);
        notice(
            h,
            ui("Đã gỡ bộ gõ. Nếu Windows còn hiển thị tên bàn phím, hãy đăng xuất rồi đăng nhập lại.","Removed. If Windows still lists the keyboard, sign out and sign back in."),
        );
    }
}
