use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
};
use windows_sys::Win32::System::Threading::*;
const PROFILE: &str =
    "0x042A:{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}{39F058A4-287A-40EE-A40A-25C07D182626}";

mod cleanup;
mod pending;
use cleanup::{Action, RESTART};
use windows_sys::Win32::System::Registry::*;
const PACKAGES: [(u32, &str); 2] = [
    (CSIDL_SYSTEMX86, "GoViet32.dll"),
    (CSIDL_SYSTEM, "GoViet64.dll"),
];
fn incoming(path: &Path) -> PathBuf {
    path.with_extension("dll.updating")
}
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
fn previous_package(system: u32, bytes: &[u8]) -> bool {
    let hashes = match system {
        CSIDL_SYSTEMX86 => [
            "9752a5ca8eee8a1a0d4ab3171f3c4001b4fd270e3a0e3b3b4253a5cc4a0dc891",
            "ad99db5eacc5f04d17acdb0870f029f01534d44266dcc3760fa6d15747b0951f",
            "56b92a3f686ff45ce772ef0b97f8df949f50ccf5db42edde8ab46a0f8b12c70d",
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
            "a7bce8c34f132018f9af66dd6b43bb4c7b6237ddfd15b2374b7b77879a18a176",
            "ca3ef6409fdf341e1d97304a98fd2d2b5767d83b0befcea799d83110e4927b9c",
            "971216dc64c8bad555bde1edfe03e48846ef1434b3f43c5108ea543068b5dd87",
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

fn program_folder() -> Result<PathBuf, u32> {
    Ok(directory(CSIDL_PROGRAM_FILES)
        .map_err(|_| FAILURE)?
        .join("GoViet"))
}

// Only the two registered servers under Program Files are eligible. Never
// trust a caller-provided path or start a program referenced by the registry.
fn registered(home: &Path, system: u32, name: &str) -> Result<bool, u32> {
    let view = if system == CSIDL_SYSTEMX86 {
        RRF_SUBKEY_WOW6432KEY
    } else {
        RRF_SUBKEY_WOW6464KEY
    };
    let mut buf = [0u16; 512];
    let mut size = size_of_val(&buf) as u32;
    let rc =
        unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE,
       w!("Software\\Classes\\CLSID\\{5B306678-4E62-4DD9-B1F3-3E80A3EF8C6C}\\InprocServer32"),
       null(), RRF_RT_REG_SZ|view,null_mut(),buf.as_mut_ptr().cast(),&mut size)
        };
    match rc {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(false),
        ERROR_SUCCESS
            if size >= 2
                && String::from_utf16_lossy(&buf[..size as usize / 2 - 1])
                    .eq_ignore_ascii_case(&home.join(name).to_string_lossy()) =>
        {
            Ok(true)
        }
        _ => Err(UNVERIFIED),
    }
}
fn inspect(home: &Path) -> Result<Vec<(PathBuf, u32, fs::File)>, u32> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_SHARE_READ};
    match fs::symlink_metadata(home) {
        Err(e) if e.kind() == io::ErrorKind::NotFound && no_server() => return Ok(Vec::new()),
        Ok(meta) if meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {
        }
        _ => return Err(UNVERIFIED),
    }
    let mut servers = Vec::new();
    for (system, name) in PACKAGES {
        if registered(home, system, name)? {
            let path = home.join(name);
            let guard = fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(&path)
                .map_err(|_| IN_USE)?;
            servers.push((path, system, guard));
        }
    }
    cleanup::process(home, Action::Check, false, |_| unreachable!())?;
    Ok(servers)
}
fn remove() -> Result<(), u32> {
    let home = program_folder()?;
    let servers = inspect(&home)?;
    for (path, system, _guard) in &servers {
        let sysdir = directory(*system).map_err(|_| FAILURE)?;
        let status = Command::new(sysdir.join("regsvr32.exe"))
            .current_dir(&sysdir)
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/s", "/u"])
            .arg(path)
            .status()
            .map_err(|_| FAILURE)?;
        if !status.success() {
            return Err(REGISTERED);
        }
    }
    drop(servers);
    let result = cleanup::process(&home, Action::Remove, no_server(), cleanup::schedule);
    cleanup::finish_folder(&home, result)
}
pub const HELPER: &str = "--remove-legacy-ime";
pub const VERIFY: &str = "--verify-legacy-cleanup";
pub fn helper() -> u32 {
    if unsafe { IsUserAnAdmin() } == 0 || !pending::ours() {
        return FAILURE;
    }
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
        let result = remove();
        ReleaseMutex(lock);
        CloseHandle(lock);
        result.err().unwrap_or(0)
    }
}
// Profile selection belongs to the interactive user, never to the elevated helper.
unsafe fn disable_profile() -> bool {
    let dll = LoadLibraryExW(w!("input.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
    if dll.is_null() {
        return false;
    }
    let ok = if let Some(f) = GetProcAddress(dll, c"InstallLayoutOrTip".as_ptr().cast()) {
        let call: unsafe extern "system" fn(*const u16, u32) -> i32 = std::mem::transmute(f);
        call(wide(PROFILE).as_ptr(), 1) != 0
    } else {
        false
    };
    FreeLibrary(dll);
    ok
}
unsafe fn elevated(h: HWND) -> Result<HANDLE, u32> {
    let path = std::env::current_exe().map_err(|_| ERROR_FILE_NOT_FOUND)?;
    let exe: Vec<_> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        hwnd: h,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: exe.as_ptr(),
        lpParameters: w!("--remove-legacy-ime"),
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

// Do not initiate removal on a standalone launch, a failed update or a
// privilege handoff. The preceding executable is retained until the ACK.
fn legacy_image(old: &Path) -> bool {
    transfer::version(old).is_some_and(|(ms, _)| ms >> 16 == 1)
}
pub fn from_v1() -> bool {
    std::env::current_exe().is_ok_and(|exe| legacy_image(&updater::rollback_path(&exe)))
}
pub fn installed() -> bool {
    !no_server()
}
fn clean() -> bool {
    no_server() && program_folder().is_ok_and(|home| cleanup::clear(&home))
}
pub fn verify_requested() -> bool {
    if !pending::ours() {
        return false;
    }
    if clean() && unsafe { layout::legacy_listed() } != Some(true) {
        pending::clear();
        return false;
    }
    true
}
pub unsafe fn arm(h: HWND) {
    if clean() && layout::legacy_listed() != Some(true) {
        return;
    }
    if !pending::arm() {
        notice(
            h,
            ui(
                "Không lưu được trạng thái chuyển đổi. Bộ gõ Windows cũ vẫn được giữ.",
                "Could not save migration state. The previous Windows input method was retained.",
            ),
        );
    }
}
pub const TIMER: usize = 3087;
thread_local! {pub static CLOSE_WHEN_DONE:Cell<bool>=const{Cell::new(false)};static JOB:Cell<HANDLE>=const{Cell::new(null_mut())};}
pub fn busy() -> bool {
    !JOB.get().is_null()
}
pub unsafe fn detach(h: HWND) {
    KillTimer(h, TIMER);
    let process = JOB.replace(null_mut());
    if !process.is_null() {
        CloseHandle(process);
    }
}
pub unsafe fn poll(h: HWND) {
    let process = JOB.get();
    if process.is_null() || WaitForSingleObject(process, 0) == WAIT_TIMEOUT {
        return;
    }
    let mut code = FAILURE;
    GetExitCodeProcess(process, &mut code);
    detach(h);
    finish(h, code);
    if CLOSE_WHEN_DONE.replace(false) {
        DestroyWindow(h);
    }
}
unsafe fn finish(h: HWND, code: u32) {
    if no_server() && matches!(code, 0 | RESTART) {
        disable_profile();
        if clean() && layout::legacy_listed() != Some(true) {
            pending::clear();
            return;
        }
        if code == RESTART && pending::follow_up() {
            notice(h,ui("Đã gỡ bộ gõ Windows cũ. Windows sẽ dọn DLL đang dùng khi bạn khởi động lại. Gõ Việt sẽ tự kiểm tra sau khi đăng nhập.","The old Windows input method was removed. Windows will delete busy DLLs on restart. Gõ Việt will check again at sign-in."));
            return;
        }
    }
    let message=match code{
        ERROR_CANCELLED=>ui("Gõ Việt 2.0 đã mở. Cần quyền quản trị để gỡ bộ gõ Windows cũ. Gõ Việt sẽ thử lại ở lần mở sau.","Gõ Việt 2.0 is running. Removing the legacy input method requires administrator approval. Gõ Việt will retry on next launch."),
        UNVERIFIED=>ui("Không xác minh được tệp hoặc đăng ký bộ gõ Windows cũ. Gõ Việt giữ nguyên tệp để tránh xóa nhầm.","The legacy files or registration could not be verified. The files were left in place."),
        _=>ui("Chưa dọn xong bộ gõ Windows cũ. Gõ Việt sẽ kiểm tra lại ở lần mở sau.","Legacy input method cleanup is incomplete. Gõ Việt will check again on next launch.")
    };
    notice(h, message);
}
fn upgrade_login() -> bool {
    startup::load() != startup::Mode::Tray || startup::save(startup::Mode::Portable)
}
#[test]
fn sign_in_migration_preserves_disabled_and_existing_typing() {
    use startup::Mode::*;
    for (before, after) in [(Off, Off), (Tray, Portable), (Portable, Portable)] {
        assert!(startup::save(before));
        assert!(upgrade_login());
        assert_eq!(startup::load(), after);
    }
}
pub unsafe fn resume(h: HWND, declined: bool, verification: bool) {
    if cfg!(test) || !pending::ours() || busy() {
        return;
    }
    if clean() {
        finish(h, 0);
        return;
    }
    let Ok(home) = program_folder() else {
        finish(h, FAILURE);
        return;
    };
    if no_server() && cleanup::waiting(&home) {
        if !verification {
            pending::follow_up();
        }
        return;
    }
    if let Err(code) = inspect(&home) {
        finish(h, code);
        return;
    }
    if !no_server() {
        if !portable::start(h) || !layout::prepare_legacy_removal(!declined || IsUserAnAdmin() != 0)
        {
            notice(h,ui("Chưa chuyển được sang ENG (US). Để tránh mất bộ gõ, Gõ Việt giữ bản cũ và sẽ thử lại khi mở lần sau.","Could not switch to ENG (US). The old keyboard was kept. Gõ Việt will retry on the next launch."));
            return;
        }
        startup::remember_portable(true);
        if !upgrade_login() {
            notice(
                h,
                ui(
                    "Chưa đổi được chế độ khởi động cùng Windows. Gõ Việt sẽ thử lại lần sau.",
                    "Could not migrate the sign-in task. Gõ Việt will retry on next launch.",
                ),
            );
            return;
        }
        refresh(h);
        panels::tips(h);
    }
    if declined && IsUserAnAdmin() == 0 {
        finish(h, ERROR_CANCELLED);
        return;
    }
    if SetTimer(h, TIMER, 250, None) == 0 {
        finish(h, FAILURE);
        return;
    }
    // Arm verification before starting the helper in case the app is closed.
    if !verification {
        pending::follow_up();
    }
    match elevated(h) {
        Ok(process) => JOB.set(process),
        Err(code) => {
            KillTimer(h, TIMER);
            finish(h, code);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_migrate_from_v2_or_unknown_image() {
        assert!(!legacy_image(&std::env::current_exe().unwrap()));
        assert!(!legacy_image(Path::new("missing.goviet-rollback.tmp")));
    }
    #[test]
    #[ignore = "read-only check of the installed legacy pair"]
    fn inspect_installed() {
        let home = program_folder().unwrap();
        let servers = inspect(&home).unwrap();
        assert_eq!(servers.len(), 2);
        assert!(!no_server());
        assert_eq!(unsafe { layout::legacy_listed() }, Some(true));
    }
    #[test]
    #[ignore = "requires official 1.7.9 EXE and DLLs"]
    fn migration_179() {
        let fixtures = PathBuf::from(std::env::var_os("GOVIET_PREVIOUS_DLLS").unwrap());
        let exe = PathBuf::from(std::env::var_os("GOVIET_PREVIOUS_EXE").unwrap());
        let home =
            std::env::temp_dir().join(format!("goviet-179-migration-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let old = updater::rollback_path(&home.join("GoViet.exe"));
        fs::copy(exe, &old).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(fs::read(&old).unwrap())),
            "66a6e959466c88f551e9f2ef28bbaefb292aa87c11d961f7ce2fbe67e4c10899"
        );
        assert!(legacy_image(&old));
        let [x86, x64] = PACKAGES.map(|(_, name)| {
            let path = home.join(name);
            fs::copy(fixtures.join(name), &path).unwrap();
            path
        });
        let foreign = home.join("notes.txt");
        fs::write(&foreign, b"preserve").unwrap();
        let never = |_: &Path| panic!("unexpected scheduling");
        let run = |action, ok| cleanup::process(&home, action, ok, never);
        assert_eq!(run(Action::Check, false), Ok(()));
        assert_eq!(run(Action::Remove, false), Err(REGISTERED));
        let verified = fs::read(&x64).unwrap();
        fs::write(&x64, b"tampered").unwrap();
        assert_eq!(run(Action::Remove, true), Err(UNVERIFIED));
        assert!(x86.exists());
        fs::write(&x64, &verified).unwrap();
        run(Action::Remove, true).unwrap();
        assert!(cleanup::clear(&home));
        fs::write(&x64, verified).unwrap();
        fs::copy(fixtures.join(PACKAGES[0].1), &x86).unwrap();
        let pending = cleanup::staged(&x64);
        let module = unsafe {
            LoadLibraryExW(
                cleanup::wide_path(&x64).as_ptr(),
                null_mut(),
                DONT_RESOLVE_DLL_REFERENCES,
            )
        };
        assert!(!module.is_null());
        let queue = |ok| {
            cleanup::process(&home, Action::Remove, true, |p| {
                assert_eq!(p, pending);
                ok
            })
        };
        assert_eq!(queue(false), Err(cleanup::QUEUE_FAILED));
        assert_eq!(queue(true), Err(RESTART));
        assert!(!x86.exists() && !x64.exists() && pending.is_file());
        unsafe {
            FreeLibrary(module);
        }
        run(Action::Remove, true).unwrap();
        run(Action::Remove, true).unwrap();
        assert!(cleanup::clear(&home));
        assert_eq!(fs::read(&foreign).unwrap(), b"preserve");
        fs::remove_file(foreign).unwrap();
        fs::remove_file(old).unwrap();
        fs::remove_dir(home).unwrap();
    }
}
