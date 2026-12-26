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
// the published 1.5.x–1.7.8 EXEs and the local 1.6.13 build. Never register unverified older DLLs.
fn previous_package(system: u32, bytes: &[u8]) -> bool {
    let hashes = match system {
        CSIDL_SYSTEMX86 => [
            "34f8bd248ac1196f0e1a80094ed9a1142e04f0ae5087ee110b96f2c1164a1789",
            "568d61099d5a5678a2edae4919ec93b57e8ec8eba3c0c06bf117ea554769b0b5",
            "49e462b767f5275e8fcd9c981cce8a186b7e6211afb59b3122b3bfb66d98c0c3",
            "382533b940322017cd385afd201a031fa0cf0af719a7d41a4bafc63189d13315",
            "4308e0564779b8c9811c2f3419c605fb4eff6f9664f6a38203a700f66e974cdf",
            "a61ac4794284b59673e08f0a64f7c34e72d690118f98d00ef15cc1977ad798e8",
            "a5d554d1e40ae7c2d29e62b1de2f32078ec73b241f29aecd1d97742447248ba2",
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
            "4a5e3cddb8406c73a191f0ffb7bc7daac942d48c5ea2d8f814d43cd19df8ab4d",
            "d05beb9cf37166b7a1ee06dfe11b6f42e4e90bf873f572d1a8edfc8d3802fb1f",
            "2ea3a4385b5036f9bfedeb71a399006708819980b2502db778d2e295db9e8a3d",
            "10292aa6940929ad07514428e2b9746b2f0b8f1e87863593845b73442bc230cb",
            "af501c211d3b28aaca0d30875ef4f06e00138bf99c09f37a1e63946a56508439",
        ],
        CSIDL_SYSTEM => [
            "7373a2061f3e5d71e90cb2bd4b204923be5f5498d93aa54ad46aa72020795953",
            "ed61ed246bd9fa7512815e5b226712070fdba9c37ef96312b7bf287920bc0455",
            "19ac5735faf69f611b75fb6676c6a807ae35aeaa7a11dda48943ab8533cf75b9",
            "dc36505a682135ab673fed0ad4f3ee78abe8959817ca0ddc88f29354c6983fee",
            "177413e9c2e870f9e5f06a640212e79f92a16c158d2f4f0efa120ea7871f83c7",
            "5d1612b748249e50ecf0be6265275c604e9200d8a5ae27f2c2a21dcccb2ff9b1",
            "4fb020a3042595286691253bf7091621834e4f71433eb97470828fea18bc3d0b",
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
            "7f368ea87db0e0fb3014d4539e68b09b3df38ca723e0182f50ee990efadfcd43",
            "9ea7ed7dfac6f865e736944a2ec446319a537faf6bf2d64fd61f6aa4b694e18a",
            "5a7f49467830abd8fecbd6fb86173cfdd14b51e9895e1dd7bb9a825a4b41ec8c",
            "e1d9052e8545d35bb902d0406e35debe76a886ce199935e57c07552de910db52",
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

mod cleanup;
pub mod followup;
pub(crate) mod upgrade;
pub(crate) mod usage;
use cleanup::{Action, QUEUE_FAILED, RESTART};

fn program_folder() -> Result<PathBuf, u32> {
    Ok(directory(CSIDL_PROGRAM_FILES)
        .map_err(|_| FAILURE)?
        .join("GoViet"))
}

fn modify(add: bool, clean: bool) -> Result<(), u32> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    let home = program_folder()?;
    if !add
        && no_server()
        && matches!(fs::symlink_metadata(&home), Err(e) if e.kind()==io::ErrorKind::NotFound)
    {
        return Ok(());
    }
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
    let action = if clean {
        Action::Remove
    } else if add {
        Action::Install
    } else {
        Action::Check
    };
    let preflight = cleanup::process(&home, action, absent, cleanup::schedule);
    if clean || preflight == Err(RESTART) {
        return cleanup::finish_folder(&home, preflight);
    }
    preflight?;
    if add && !cfg!(test) {
        // Only release an unconfigured fallback, before registering our TIP.
        unsafe {
            keyboard::retire_fallback();
        }
    }
    if !add && !cfg!(test) {
        // Use this same UAC approval for elevated foreground windows.
        unsafe {
            keyboard::release_for_removal();
        }
    }
    let result = apply(&home, add);
    if !add && !cfg!(test) && no_server() {
        unsafe {
            keyboard::release_for_removal();
        }
    }
    result
}

fn apply(home: &Path, add: bool) -> Result<(), u32> {
    let mut done = Vec::new();
    let mut removal_error = None;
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
                for (p, s) in done.drain(..).rev() {
                    let _ = register(&p, s, false);
                    let _ = fs::remove_file(p);
                }
            }
            let code = match e.kind() {
                io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock => IN_USE,
                io::ErrorKind::InvalidData => UNVERIFIED,
                _ => FAILURE,
            };
            if add || code == UNVERIFIED {
                return Err(code);
            }
            // One missing or locked architecture must not prevent the other
            // registration from being removed. Never clean while registered.
            removal_error.get_or_insert(code);
        }
    }
    if !add {
        if !no_server() {
            return Err(removal_error.unwrap_or(REGISTERED));
        }
        let removed = cleanup::process(home, Action::Remove, true, cleanup::schedule);
        return cleanup::finish_folder(home, removed);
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
        let result = match arg {
            upgrade::ARG if IsUserAnAdmin() != 0 => upgrade::replace_installed(),
            "--install" | "--uninstall" | CLEAN => modify(arg == "--install", arg == CLEAN),
            _ => Err(FAILURE),
        };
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
    let Ok(home) = program_folder() else {
        notice(h, failure(FAILURE));
        return true;
    };
    if !no_server() {
        notice(h, failure(REGISTERED));
        return true;
    }
    if cleanup::clear(&home) {
        return false;
    }
    if cleanup::waiting(&home) {
        notice(
            h,
            if followup::scheduled() {
                followup::message(followup::installing())
            } else {
                failure(RESTART)
            },
        );
        return true;
    }
    if popup::confirm(h,ui("Dọn tệp bộ gõ cũ","Clean up old files"),
        ui("Chỉ dọn GoViet32.dll, GoViet64.dll và bản chờ xóa đã xác minh trong Program Files\\GoViet. Cần quyền quản trị.\n\nNếu tệp đang dùng, Gõ Việt sẽ thử đổi tên và hẹn Windows xóa khi bạn khởi động lại. Portable, thiết lập, gõ tắt và sao lưu được giữ nguyên.",
        "Remove only verified GoViet32.dll, GoViet64.dll and their pending copies in Program Files\\GoViet? Requires administrator approval.\n\nFor busy files, Gõ Việt will try to rename them and schedule deletion at your next restart. Portable, settings, expansions and backups are kept."),
        ui("Dọn tệp","Clean up")) {launch(h,Operation::Clean);}
    true
}
pub unsafe fn setup(h: HWND) {
    let add = !installed();
    let question = if add {
        ui("Cài Gõ Việt cho ứng dụng 32 và 64 bit trên máy này?\n\nCần quyền quản trị. Gõ Việt sẽ tắt Portable, mở ở khay, chuyển sang Gõ Việt, đặt làm mặc định rồi ẩn ENG/VIE cho tài khoản này. Win + Space và các bàn phím khác vẫn dùng được. Nếu DLL cũ bị khóa, Gõ Việt sẽ kiểm tra một lần khi bạn đăng nhập lại để dọn và cài tiếp.","Install Gõ Việt for 32-bit and 64-bit apps?\n\nRequires administrator approval. Setup turns off Portable, starts the tray at sign-in, switches to Gõ Việt, sets it as default and then hides ENG/VIE for this account. Win + Space and other keyboards remain available. If old DLLs are locked, Gõ Việt will check once at the next sign-in to clean up and continue setup.")
    } else {
        ui("Gỡ Gõ Việt khỏi máy này?\n\nGõ Việt sẽ chuyển sang ENG (US), giữ trạng thái ẩn ENG/VIE và giữ dữ liệu riêng. Nếu còn DLL bị khóa, ứng dụng sẽ hẹn xóa khi khởi động lại và tự kiểm tra một lần khi đăng nhập.","Uninstall Gõ Việt?\n\nSwitch to ENG (US) and keep the language indicator setting and your personal data. If DLLs are locked, Gõ Việt will request deletion on restart and check once at sign-in.")
    };
    if !popup::confirm(h, "Gõ Việt", question, ui("Tiếp tục", "Continue")) {
        return;
    }
    launch(
        h,
        if add {
            Operation::Install
        } else {
            Operation::Remove
        },
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Install,
    Remove,
    Clean,
    Upgrade,
}
unsafe fn launch(h: HWND, op: Operation) {
    if busy() {
        return;
    }
    let process = match elevated(h, op) {
        Ok(handle) => handle,
        Err(e) => {
            if op == Operation::Upgrade {
                upgrade::denied(h);
            } else if e != ERROR_CANCELLED {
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
    };
    let job = Job {
        process,
        op,
        resume: op == Operation::Install && portable::enabled(),
    };
    if job.resume {
        portable::stop();
    }
    JOB.set(Some(job));
    controls(h, false);
    if SetTimer(h, TIMER, 120, None) == 0 {
        upgrade::reset_status();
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
    op: Operation,
    resume: bool,
}
thread_local! { static JOB: Cell<Option<Job>>=const{Cell::new(None)}; }
const EXCLUSIVE: [i32; 11] = [
    options::DLLS,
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
    JOB.get().is_some() || keyboard::busy()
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
        RESTART=>ui("Windows đã nhận yêu cầu xóa DLL cũ khi bạn khởi động lại máy. Tệp vẫn còn trên đĩa. Gõ Việt sẽ không tự khởi động lại máy.\n\nSau khi khởi động lại, mở Cài đặt → Hệ thống → Cách gỡ để kiểm tra. Nếu muốn cài bộ gõ Windows, hãy cài lại lúc đó.","Windows has scheduled old DLLs for deletion at your next restart. The files are still on disk. Gõ Việt will not restart your PC.\n\nAfter restarting, open Settings → System → Removal to check. You can then install the input method again."),
        QUEUE_FAILED=>ui("Đã tách tệp cũ nhưng Windows chưa nhận lịch xóa cho mọi tệp. Hãy khởi động lại máy rồi vào Cài đặt → Hệ thống → Cách gỡ → Dọn tệp.","Windows could not schedule all old files for removal. Restart your PC, then select Settings → System → Removal → Clean up."),
        REMNANTS=>ui("Bộ gõ đã bỏ đăng ký. Windows vẫn giữ ít nhất một DLL chưa thể xóa hoặc đổi tên. Hãy khởi động lại máy rồi vào Cài đặt → Hệ thống → Cách gỡ → Dọn tệp.","The input method is unregistered. Windows still blocks removal or renaming of at least one DLL. Restart your PC, then select Settings → System → Removal → Clean up."),
        CONFLICT=>ui("Một cửa sổ Gõ Việt khác đang cài hoặc gỡ bộ gõ. Hãy đợi thao tác đó hoàn tất.","Another setup is running. Wait for it to finish."),
        _=>ui("Không hoàn tất được thao tác. Hãy chuyển về ENG, đóng các ứng dụng đang dùng Gõ Việt và kiểm tra thông báo của Windows.","Setup did not finish. Switch to ENG, close apps using Gõ Việt and check Windows notifications.")
    }
}

// Never block the window procedure or run a second message pump. If a
// different modal dialog is open, let it close before reporting the result.
pub unsafe fn poll(h: HWND) {
    if keyboard::busy() {
        keyboard::poll(h);
        return;
    }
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
    if job.op == Operation::Upgrade {
        upgrade::complete(h, code, true);
        return;
    }
    upgrade::reset_status();
    let add = job.op == Operation::Install;
    if !add && code == 0 {
        if !no_server() {
            code = REGISTERED;
        } else if !program_folder().is_ok_and(|home| cleanup::clear(&home)) {
            code = REMNANTS;
        }
    }
    let deferred = followup::record(add, code);
    if job.op == Operation::Clean {
        if deferred {
            notice(h, followup::message(false));
            return;
        }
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
    let mut switched = false;
    if now == add {
        startup::sync_install(h, true);
        if !now {
            enable(false);
            switched = !cfg!(test) && keyboard::portable_layout();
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
    if deferred {
        notice(h, followup::message(add));
    } else if code != 0 || now != add {
        notice(h, failure(code));
    } else if now {
        keyboard::after_install(h);
    } else if switched {
        notice(h,ui("Đã gỡ bộ gõ và chuyển sang ENG (US). Bật Portable để tiếp tục gõ tiếng Việt. Nếu một ứng dụng giữ bàn phím cũ, mở lại ứng dụng đó.","Removed the keyboard and switched to ENG (US). Start Portable to type Vietnamese. Reopen any app that still uses the old layout."));
    } else {
        notice(h,ui("Đã gỡ bộ gõ nhưng Windows chưa xác nhận ENG (US). Dùng Win + Space chọn English (United States) – US trước khi gõ với Portable.","Removed the keyboard, but Windows did not confirm ENG (US). Use Win + Space to select English (United States) – US for Portable."));
    }
}

unsafe fn elevated(h: HWND, op: Operation) -> Result<HANDLE, u32> {
    let path = std::env::current_exe().map_err(|_| ERROR_FILE_NOT_FOUND)?;
    let exe: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        hwnd: h,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: exe.as_ptr(),
        lpParameters: match op {
            Operation::Upgrade => w!("--update-installed-ime"),
            Operation::Clean => w!("--clean-removed-ime"),
            Operation::Install => w!("--install"),
            Operation::Remove => w!("--uninstall"),
        },
        nShow: SW_HIDE,
        ..Default::default()
    };
    if ShellExecuteExW(&mut info) == 0 {
        return Err(GetLastError());
    }
    if info.hProcess.is_null() {
        return Err(ERROR_INVALID_HANDLE);
    }
    Ok(info.hProcess)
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
                op: Operation::Install,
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

    fn prepare(dir: &Path, add: bool, unregistered: bool) -> Result<(), u32> {
        cleanup::process(
            dir,
            if add { Action::Install } else { Action::Check },
            unregistered,
            |_| panic!("unexpected scheduling"),
        )
    }

    #[test]
    fn validate_before_cleanup_and_try_both_files() {
        let dir = std::env::temp_dir().join(format!("goviet-cleanup-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let files = PACKAGES.map(|(system, name, _, _)| (dir.join(name), system));
        for (_, name, packed, expected) in PACKAGES {
            fs::write(dir.join(name), unpack(packed, expected).unwrap()).unwrap();
        }
        assert_eq!(prepare(&dir, true, false), Err(REGISTERED));
        assert_eq!(prepare(&dir, true, true), Ok(()));
        fs::write(&files[1].0, b"unrecognized file").unwrap();
        assert_eq!(prepare(&dir, true, true), Err(UNVERIFIED));
        assert_eq!(prepare(&dir, false, true), Err(UNVERIFIED));
        assert!(files[0].0.is_file());
        assert_eq!(fs::read(&files[1].0).unwrap(), b"unrecognized file");
        fs::write(&files[1].0, unpack(PACKAGES[1].2, PACKAGES[1].3).unwrap()).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&files[0].0)
            .unwrap();
        assert_eq!(
            cleanup::process(&dir, Action::Remove, true, |_| panic!(
                "unexpected scheduling"
            )),
            Err(REMNANTS)
        );
        assert!(files[0].0.is_file());
        assert!(!files[1].0.exists());
        drop(lock);
        cleanup::process(&dir, Action::Remove, true, |_| {
            panic!("unexpected scheduling")
        })
        .unwrap();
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
        assert_eq!(prepare(&dir, true, true), Err(UNVERIFIED));
        assert!(first.is_file());
        fs::write(&second, original).unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&first)
            .unwrap();
        assert_eq!(prepare(&dir, true, true), Err(IN_USE));
        assert!(first.is_file() && !second.exists());
        drop(lock);
        assert_eq!(prepare(&dir, true, false), Err(REGISTERED));
        prepare(&dir, true, true).unwrap();
        assert!(!first.exists() && !second.exists());
        fs::remove_dir(dir).unwrap();
    }
}
