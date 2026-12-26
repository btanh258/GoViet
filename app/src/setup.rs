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
    // A partial removal can leave only the 32-bit COM registration.
    !no_server()
}
// For removal and read-only checks of existing installations. These hashes identify the DLLs in
// the published 1.5.x and 1.6.0–1.6.11 EXEs. Never register unverified older DLLs.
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
            "803bb85382e4e7214260cacb7fee0cb12444ad1eab74f3a156b2a0cddd1a19af",
            "af501c211d3b28aaca0d30875ef4f06e00138bf99c09f37a1e63946a56508439",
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
            "c471e4a4ea276fa72de23d419f210075a3cff053413b8ff69909d1f33ca7d498",
            "1c6dfb76b36fc51a84dffd17d65cdefc82fed8ec383bc9270be394fc44ea6988",
        ],
        _ => return false,
    };
    hashes.contains(&format!("{:x}", Sha256::digest(bytes)).as_str())
}
// Only the main window shows UI. A hidden elevated process must not wait
// for input before returning its result to that window.
const FAILURE: u32 = 100;
const UNVERIFIED: u32 = 101;
const REGISTERED: u32 = 102;
const IN_USE: u32 = 103;
const REMNANTS: u32 = 104;
const CONFLICT: u32 = 105;

fn no_server() -> bool {
    use windows_sys::Win32::System::Registry::*;
    let key = wide(r"Software\Classes\CLSID\{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}\InprocServer32");
    [KEY_WOW64_32KEY, KEY_WOW64_64KEY]
        .into_iter()
        .all(|view| unsafe {
            let mut h = null_mut();
            match RegOpenKeyExW(HKEY_LOCAL_MACHINE, key.as_ptr(), 0, KEY_READ | view, &mut h) {
                ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => true,
                ERROR_SUCCESS => {
                    RegCloseKey(h);
                    false
                }
                _ => false,
            }
        })
}

// Validate *both* files before making any changes. Never load an older
// build to install it. Only remove known remnants after COM removal.
fn prepare(home: &Path, add: bool, unregistered: bool, packages: &[Package]) -> Result<(), u32> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    if add && !unregistered {
        return Err(REGISTERED);
    }
    let mut stale = Vec::new();
    for &(system, name, _, expected) in packages {
        let path = home.join(name);
        let meta = match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(_) => return Err(IN_USE),
            Ok(m) => m,
        };
        if !meta.is_file()
            || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
            || meta.len() > 4 * 1024 * 1024
        {
            return Err(UNVERIFIED);
        }
        let bytes = fs::read(&path).map_err(|_| IN_USE)?;
        if Sha256::digest(&bytes)[..] != expected[..] {
            if !previous_package(system, &bytes) {
                return Err(UNVERIFIED);
            }
            if add {
                stale.push(path);
            }
        }
    }
    for path in stale {
        fs::remove_file(path).map_err(|_| IN_USE)?;
    }
    Ok(())
}

fn cleanup(done: &[(PathBuf, u32)]) -> Result<(), u32> {
    let mut result = Ok(());
    for (path, _) in done {
        if let Err(e) = fs::remove_file(path) {
            if e.kind() != io::ErrorKind::NotFound {
                result = Err(REMNANTS);
            }
        }
    }
    result
}

fn modify(add: bool, clean: bool) -> Result<(), u32> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let home = directory(CSIDL_PROGRAM_FILES)
        .map_err(|_| FAILURE)?
        .join("GoViet");
    if !home.exists() && add {
        fs::create_dir(&home).map_err(|_| FAILURE)?;
    }
    let meta = fs::symlink_metadata(&home).map_err(|_| FAILURE)?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !meta.is_dir() {
        return Err(UNVERIFIED);
    }
    let absent = no_server();
    if clean && (!absent || add) {
        return Err(REGISTERED);
    }
    prepare(&home, add, absent, &PACKAGES)?;
    if clean {
        let files = PACKAGES.map(|(system, name, _, _)| (home.join(name), system));
        cleanup(&files)?;
        let _ = fs::remove_dir(home);
        return Ok(());
    }
    apply(&home, add)
}

fn apply(home: &Path, add: bool) -> Result<(), u32> {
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
                return Err(io::Error::from(io::ErrorKind::InvalidData));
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
            return Err(match e.kind() {
                io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock => IN_USE,
                io::ErrorKind::InvalidData => UNVERIFIED,
                _ => FAILURE,
            });
        }
    }
    if !add {
        if !no_server() {
            return Err(REGISTERED);
        }
        cleanup(&done)?;
        let _ = fs::remove_dir(home);
    }
    Ok(())
}
pub const CLEAN: &str = "--clean-removed-ime";
pub fn helper(arg: &str) -> u32 {
    // Serialize the two architectures even if two app versions are open.
    unsafe {
        let lock = CreateMutexW(null(), 0, w!("Local\\GoViet.Setup"));
        if lock.is_null() {
            return FAILURE;
        }
        if !matches!(WaitForSingleObject(lock, 0), WAIT_OBJECT_0 | WAIT_ABANDONED) {
            CloseHandle(lock);
            return CONFLICT;
        }
        let result = modify(arg == "--install", arg == CLEAN);
        ReleaseMutex(lock);
        CloseHandle(lock);
        result.err().unwrap_or(0)
    }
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
pub mod keyboard;
pub unsafe fn offer_cleanup(h: HWND) -> bool {
    let Ok(root) = directory(CSIDL_PROGRAM_FILES) else {
        return false;
    };
    let home = root.join("GoViet");
    if !no_server()
        || !PACKAGES
            .iter()
            .any(|(_, name, _, _)| home.join(name).is_file())
    {
        return false;
    }
    if popup::confirm(h,ui("Dọn tệp bộ gõ cũ","Clean up old files"),
        ui("Bộ gõ Windows đã gỡ nhưng còn tệp trong Program Files\\GoViet. Chỉ xóa GoViet32.dll và GoViet64.dll sau khi xác minh. Giữ nguyên Portable, thiết lập, gõ tắt và sao lưu. Cần quyền quản trị.",
        "The Windows input method was removed but files remain in Program Files\\GoViet. Remove only verified GoViet32.dll and GoViet64.dll files? Portable, settings, expansions and backups are kept. Requires administrator approval."),
        ui("Dọn tệp","Clean up")) {launch(h,false,true);}
    true
}
pub unsafe fn setup(h: HWND) {
    let add = !installed();
    let question = if add {
        ui("Cài Gõ Việt cho ứng dụng 32 và 64 bit trên máy này?\n\nCần quyền quản trị. Gõ Việt sẽ thay DLL cũ đã xác minh còn sót sau khi gỡ, tắt Portable và tự mở ở khay khi đăng nhập. Có thể tắt tự mở trong Cài đặt.","Install Gõ Việt for 32-bit and 64-bit apps?\n\nRequires administrator approval. Setup replaces verified remnants of previous installs, turns off Portable and starts the app in the tray at sign-in. You can turn off startup in Settings.")
    } else {
        ui("Gỡ Gõ Việt khỏi máy này?\n\nHãy chuyển sang bàn phím tiếng Anh và đóng ứng dụng đang dùng bộ gõ trước khi gỡ.","Uninstall Gõ Việt?\n\nSwitch to ENG and close apps using the input method before removing it.")
    };
    if !popup::confirm(h, "Gõ Việt", question, ui("Tiếp tục", "Continue")) {
        return;
    }
    launch(h, add, false);
}
unsafe fn launch(h: HWND, add: bool, clean: bool) {
    if busy() {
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
        lpParameters: if clean {
            w!("--clean-removed-ime")
        } else if add {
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
    let job = Job {
        process: info.hProcess,
        add,
        clean,
        resume: add && portable::enabled(),
    };
    if job.resume {
        portable::stop();
    }
    JOB.set(Some(job));
    controls(h, false);
    if SetTimer(h, TIMER, 120, None) == 0 {
        detach(h);
        controls(h, true);
        notice(
            h,
            ui(
                "Không theo dõi được cài đặt. Hãy mở lại Gõ Việt sau khi Windows xử lý xong.",
                "Setup status unavailable. Reopen Gõ Việt after Windows finishes.",
            ),
        );
    }
}

pub const TIMER: usize = 3005;
#[derive(Clone, Copy)]
struct Job {
    process: HANDLE,
    add: bool,
    clean: bool,
    resume: bool,
}
thread_local! { static JOB: Cell<Option<Job>>=const{Cell::new(None)}; }
const EXCLUSIVE: [i32; 10] = [
    INSTALL,
    REENABLE,
    PORTABLE,
    options::ADMIN,
    options::REMOVE,
    options::LOGIN,
    options::TRAY_LOGIN,
    options::RESTORE,
    options::WIPE,
    options::UPDATE,
];
pub fn busy() -> bool {
    JOB.get().is_some()
}
pub fn blocked(id: i32) -> bool {
    busy() && EXCLUSIVE.contains(&id)
}
unsafe fn controls(h: HWND, enabled: bool) {
    for id in EXCLUSIVE {
        let button = GetDlgItem(h, id);
        if !button.is_null() {
            EnableWindow(button, enabled as i32);
        }
    }
    refresh(h);
}
pub unsafe fn detach(h: HWND) {
    if let Some(job) = JOB.take() {
        KillTimer(h, TIMER);
        CloseHandle(job.process);
    }
}
fn failure(code: u32) -> &'static str {
    match code{
        UNVERIFIED=>ui("Tệp bộ gõ không khớp bản phát hành đã biết hoặc đường dẫn không hợp lệ. Đã dừng thao tác. Nếu có cảnh báo bảo mật, hãy giữ tệp cách ly.","The input method files or path could not be verified. Setup stopped. If you see a security alert, keep the file quarantined."),
        REGISTERED=>ui("Windows vẫn còn đăng ký bộ gõ. Hãy chuyển sang ENG, đóng ứng dụng đang dùng Gõ Việt, rồi thử gỡ lại.","Windows still has an input method registration. Switch to ENG, close apps using Gõ Việt and try uninstalling again."),
        IN_USE=>ui("Không thể thay tệp bộ gõ. Hãy chuyển sang ENG, đóng ứng dụng đang dùng Gõ Việt rồi thử lại. Nếu vẫn bị khóa, khởi động lại Windows.","Cannot replace the input method files. Switch to ENG, close apps using Gõ Việt and retry. Restart Windows if files are still locked."),
        REMNANTS=>ui("Đã gỡ đăng ký bộ gõ. Windows chưa cho xóa hết tệp DLL. Hãy đóng ứng dụng đang dùng bộ gõ hoặc khởi động lại Windows. Lần cài sau sẽ kiểm tra và dọn tệp cũ.","The input method was unregistered. Some DLLs could not be removed. Close apps using them or restart Windows. The next install will check and clean up old files."),
        CONFLICT=>ui("Một cửa sổ Gõ Việt khác đang cài hoặc gỡ bộ gõ. Hãy đợi thao tác đó hoàn tất.","Another setup is running. Wait for it to finish."),
        _=>ui("Không hoàn tất được thao tác. Hãy chuyển về ENG, đóng các ứng dụng đang dùng Gõ Việt và kiểm tra thông báo của Windows.","Setup did not finish. Switch to ENG, close apps using Gõ Việt and check Windows notifications.")
    }
}

// Never block the window procedure or run a second message pump. If a
// different modal dialog is open, let it close before reporting the result.
pub unsafe fn poll(h: HWND) {
    let Some(job) = JOB.get() else {
        return;
    };
    if IsWindowEnabled(h) == 0 {
        return;
    }
    let mut code = FAILURE;
    match WaitForSingleObject(job.process, 0) {
        WAIT_TIMEOUT => return,
        WAIT_OBJECT_0 if GetExitCodeProcess(job.process, &mut code) == 0 => code = FAILURE,
        _ => (),
    }
    detach(h);
    controls(h, true);
    if job.clean {
        notice(
            h,
            if code == 0 {
                ui(
                    "Đã dọn tệp bộ gõ cũ. Portable và dữ liệu của bạn được giữ nguyên.",
                    "Old input method files removed. Portable and your data are unchanged.",
                )
            } else {
                failure(code)
            },
        );
        return;
    }
    let now = installed();
    if now == job.add {
        startup::sync_install(h, true);
        if !now {
            enable(false);
        }
    } else if job.resume && !portable::start(h) {
        notice(
            h,
            ui(
                "Không bật lại được Portable. Hãy thử mở lại Gõ Việt.",
                "Could not resume Portable. Please reopen Gõ Việt.",
            ),
        );
    }
    options::reload_status(h);
    panels::tips(h);
    if code != 0 || now != job.add {
        notice(h, failure(code));
    } else if now {
        keyboard::after_install(h);
    } else {
        notice(h,ui("Đã gỡ bộ gõ. Nếu Windows còn hiển thị tên bàn phím, hãy đăng xuất rồi đăng nhập lại.","Removed. If Windows still lists the keyboard, sign out and sign back in."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

    #[test]
    fn setup_wait_keeps_window_responsive_and_returns_portable() {
        unsafe {
            let h = create();
            assert!(!h.is_null());
            let event = CreateEventW(null(), 1, 0, null());
            assert!(!event.is_null());
            JOB.set(Some(Job {
                process: event,
                add: true,
                clean: false,
                resume: true,
            }));
            controls(h, false);
            poll(h);
            assert!(busy() && blocked(INSTALL) && blocked(PORTABLE));
            assert!(!blocked(OPTIONS) && !blocked(EXIT));
            assert_ne!(IsWindowEnabled(h), 0);
            command(h, OPTIONS);
            assert_eq!(panels::PAGE.get(), OPTIONS);
            // A signaled non-process handle simulates a failed helper.
            // The test modal clicks Close through the real window procedure.
            SetEvent(event);
            poll(h);
            assert!(!busy());
            assert!(portable::enabled());
            assert_ne!(IsWindowEnabled(h), 0);
            assert_ne!(IsWindowEnabled(GetDlgItem(h, INSTALL)), 0);
            command(h, HOME);
            assert_eq!(panels::PAGE.get(), HOME);
            DestroyWindow(h);
        }
    }

    #[test]
    fn validate_before_cleanup_and_try_both_files() {
        let dir = std::env::temp_dir().join(format!("goviet-cleanup-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let files = PACKAGES.map(|(system, name, _, _)| (dir.join(name), system));
        for (_, name, packed, expected) in PACKAGES {
            fs::write(dir.join(name), unpack(packed, expected).unwrap()).unwrap();
        }
        assert_eq!(prepare(&dir, true, false, &PACKAGES), Err(REGISTERED));
        assert_eq!(prepare(&dir, true, true, &PACKAGES), Ok(()));
        fs::write(&files[1].0, b"unrecognized file").unwrap();
        assert_eq!(prepare(&dir, true, true, &PACKAGES), Err(UNVERIFIED));
        assert_eq!(prepare(&dir, false, true, &PACKAGES), Err(UNVERIFIED));
        assert!(files[0].0.is_file());
        assert_eq!(fs::read(&files[1].0).unwrap(), b"unrecognized file");
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&files[0].0)
            .unwrap();
        assert_eq!(cleanup(&files), Err(REMNANTS));
        assert!(files[0].0.is_file());
        assert!(!files[1].0.exists());
        drop(lock);
        cleanup(&files).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    #[ignore = "requires a verified pair of previous official DLLs"]
    fn reinstall_after_removal() {
        let source = PathBuf::from(std::env::var_os("GOVIET_PREVIOUS_DLLS").unwrap());
        let dir = std::env::temp_dir().join(format!("goviet-reinstall-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        for (system, name, _, _) in PACKAGES {
            let bytes = fs::read(source.join(name)).unwrap();
            assert!(previous_package(system, &bytes));
            fs::write(dir.join(name), bytes).unwrap();
        }
        let first = dir.join(PACKAGES[0].1);
        let second = dir.join(PACKAGES[1].1);
        let original = fs::read(&second).unwrap();
        fs::write(&second, b"unverified").unwrap();
        assert_eq!(prepare(&dir, true, true, &PACKAGES), Err(UNVERIFIED));
        assert!(first.is_file());
        fs::write(&second, original).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&first)
            .unwrap();
        assert_eq!(prepare(&dir, true, true, &PACKAGES), Err(IN_USE));
        assert!(first.is_file() && second.is_file());
        drop(lock);
        assert_eq!(prepare(&dir, true, false, &PACKAGES), Err(REGISTERED));
        prepare(&dir, true, true, &PACKAGES).unwrap();
        assert!(!first.exists() && !second.exists());
        fs::remove_dir(dir).unwrap();
    }
}
