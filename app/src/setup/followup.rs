//! Finish a confirmed install/removal once after sign-in, before normal tray
//! or administrator startup. No startup entry is needed on the common path.
use super::*;

pub const ARG: &str = "--finish-pending-setup";
pub const REFRESH: u32 = WM_APP + 78;
const UPGRADE: u32 = 3;
const VERIFY: u32 = 4;
const CLEANUP: u32 = 1;
const INSTALL_AFTER_CLEANUP: u32 = 2;

#[cfg(not(test))]
mod store {
    use super::*;
    use windows_sys::Win32::System::Registry::*;
    const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce");
    const APP: *const u16 = w!("Software\\GoViet");
    const NAME: *const u16 = w!("GoViet.FinishSetup");
    pub fn pending() -> u32 {
        let mut value = 0u32;
        let mut n = 4;
        unsafe {
            if RegGetValueW(
                HKEY_CURRENT_USER,
                APP,
                NAME,
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut value as *mut u32).cast(),
                &mut n,
            ) == 0
                && n == 4
            {
                value
            } else {
                0
            }
        }
    }
    pub fn clear() {
        unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, APP, NAME);
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME);
        }
    }
    pub fn write(mode: u32, cmd: &str) -> bool {
        let bytes = wide(cmd);
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                APP,
                NAME,
                REG_DWORD,
                (&mode as *const u32).cast(),
                4,
            ) == 0
                && RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    NAME,
                    REG_SZ,
                    bytes.as_ptr().cast(),
                    (bytes.len() * 2) as u32,
                ) == 0
        }
    }
}
#[cfg(test)]
mod store {
    use super::*;
    thread_local! {static ACTION:Cell<u32>=const{Cell::new(0)};}
    pub fn pending() -> u32 {
        ACTION.get()
    }
    pub fn clear() {
        ACTION.set(0);
    }
    pub fn write(mode: u32, _: &str) -> bool {
        ACTION.set(mode);
        true
    }
}
fn command_line(exe: &Path) -> Option<String> {
    let exe = exe.to_str()?.strip_prefix(r"\\?\").unwrap_or(exe.to_str()?);
    let text = format!("\"{exe}\" {ARG}");
    (text.encode_utf16().count() < 260 && !exe.contains(['"', '\0'])).then_some(text)
}
pub(super) fn installing() -> bool {
    store::pending() == INSTALL_AFTER_CLEANUP
}
pub(super) fn scheduled() -> bool {
    matches!(store::pending(), CLEANUP | INSTALL_AFTER_CLEANUP)
}
pub(super) fn record(add: bool, code: u32) -> bool {
    if code == 0 {
        store::clear();
        return false;
    }
    if !matches!(code, RESTART | REMNANTS | QUEUE_FAILED | IN_USE) || installed() {
        return false;
    }
    let Some(cmd) = std::env::current_exe().ok().and_then(|p| command_line(&p)) else {
        return false;
    };
    let mode = if add { INSTALL_AFTER_CLEANUP } else { CLEANUP };
    if !store::write(mode, &cmd) {
        store::clear();
        return false;
    }
    true
}
pub(super) fn message(install: bool) -> &'static str {
    if install {
        ui("DLL cũ đang được dùng. Gõ Việt đã tạm dừng cài đặt để tránh chạy hai phiên bản. Khi bạn khởi động lại và đăng nhập, ứng dụng sẽ kiểm tra một lần, dọn tệp cũ và tiếp tục cài. Hãy giữ nguyên vị trí GoViet.exe. Windows sẽ hỏi quyền nếu cần.",
           "Old files are in use. Installation is paused to avoid running two versions. After you restart and sign in, Gõ Việt will check once, clean up and continue setup. Leave GoViet.exe in place. Windows will request permission if needed.")
    } else {
        ui("Đã gỡ đăng ký bộ gõ. Một số tệp cũ vẫn đang được dùng. Khi bạn khởi động lại và đăng nhập, Gõ Việt sẽ tự kiểm tra một lần. Chỉ cần xác nhận quyền nếu còn tệp cần dọn. Hãy giữ nguyên vị trí GoViet.exe.",
           "The input method was unregistered. Some old files remain. Gõ Việt will check once after you restart and sign in. Only remaining cleanup requires administrator approval. Leave GoViet.exe in place.")
    }
}
pub(super) fn verify_at_login() {
    if store::pending() != 0 {
        return;
    }
    if let Some(command) = std::env::current_exe().ok().and_then(|p| command_line(&p)) {
        if !store::write(VERIFY, &command) {
            store::clear();
        }
    }
}
pub(super) fn retry_upgrade() -> bool {
    if scheduled() {
        return false;
    }
    let Some(command) = std::env::current_exe().ok().and_then(|p| command_line(&p)) else {
        return false;
    };
    if store::write(UPGRADE, &command) {
        return true;
    }
    clear_upgrade();
    false
}
pub(super) fn clear_upgrade() {
    if store::pending() == UPGRADE {
        store::clear();
    }
}
fn take() -> Option<bool> {
    let mode = store::pending();
    store::clear();
    match mode {
        CLEANUP => Some(false),
        INSTALL_AFTER_CLEANUP => Some(true),
        _ => None,
    }
}
// A newer installation supersedes any pending operation. Never remove or
// replace it during sign-in. The elevated helper revalidates every file.
fn needed(home: &Path, install: bool, registered: bool) -> Result<bool, u32> {
    use std::os::windows::fs::MetadataExt;
    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
    if registered {
        return Ok(false);
    }
    match fs::symlink_metadata(home) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(install),
        Ok(m) if m.is_dir() && m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {}
        _ => return Err(UNVERIFIED),
    }
    cleanup::process(home, Action::Check, true, |_| unreachable!())?;
    Ok(install
        || !cleanup::clear(home)
        || fs::read_dir(home).is_ok_and(|mut files| files.next().is_none()))
}
pub unsafe fn run() {
    if store::pending() == VERIFY {
        store::clear();
        usage::login();
        return;
    }
    if store::pending() == UPGRADE {
        clear_upgrade();
        upgrade::retry_at_login();
        return;
    }
    let Some(add) = take() else { return };
    let h = null_mut();
    let home = match program_folder() {
        Ok(p) => p,
        Err(code) => {
            notice(h, failure(code));
            return;
        }
    };
    match needed(&home, add, installed()) {
        Ok(false) => return,
        Err(code) => {
            notice(h, failure(code));
            return;
        }
        Ok(true) => {}
    }
    let process = match elevated(
        h,
        if add {
            Operation::Install
        } else {
            Operation::Clean
        },
    ) {
        Ok(process) => process,
        Err(ERROR_CANCELLED) => return,
        Err(_) => {
            notice(h, failure(FAILURE));
            return;
        }
    };
    // This is a standalone one-shot helper with no windows or keyboard hooks.
    let mut code = FAILURE;
    if WaitForSingleObject(process, INFINITE) == WAIT_OBJECT_0 {
        GetExitCodeProcess(process, &mut code);
    }
    CloseHandle(process);
    if code != 0 {
        notice(h, failure(code));
        return;
    }
    if add {
        if !installed() || !keyboard::current() {
            notice(h, failure(FAILURE));
            return;
        }
        startup::sync_install(h, true);
        let owner = FindWindowW(CLASS, null());
        if !owner.is_null() {
            PostMessageW(owner, REFRESH, 0, 0);
        }
        keyboard::after_install(h);
    } else if !cleanup::clear(&home) {
        notice(h, failure(REMNANTS));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verification_never_overrides_a_pending_action() {
        verify_at_login();
        assert_eq!(store::pending(), VERIFY);
        assert!(retry_upgrade());
        verify_at_login();
        assert_eq!(store::pending(), UPGRADE);
        clear_upgrade();
        assert!(record(true, RESTART));
        verify_at_login();
        assert_eq!(take(), Some(true));
    }
    #[test]
    fn upgrade_retry_does_not_replace_setup_or_removal() {
        assert!(retry_upgrade());
        assert_eq!(store::pending(), UPGRADE);
        clear_upgrade();
        assert_eq!(store::pending(), 0);
        for add in [true, false] {
            assert!(record(add, RESTART));
            assert!(!retry_upgrade());
            clear_upgrade();
            assert_eq!(take(), Some(add));
        }
    }
    #[test]
    fn sign_in_is_once_only_and_never_replaces_an_install() {
        let root = std::env::temp_dir().join(format!("goviet-followup-{}", std::process::id()));
        assert_eq!(needed(&root, false, false), Ok(false));
        assert_eq!(needed(&root, true, false), Ok(true));
        assert_eq!(needed(&root, true, true), Ok(false));
        for code in [RESTART, IN_USE, REMNANTS, QUEUE_FAILED] {
            for add in [false, true] {
                assert!(record(add, code));
                assert_eq!(take(), Some(add));
                assert_eq!(take(), None);
            }
        }
        assert!(record(true, RESTART));
        assert!(!record(false, 0));
        assert!(!scheduled());
        assert!(!record(true, UNVERIFIED));
        assert_eq!(
            command_line(Path::new(r"C:\Gõ Việt\GoViet.exe")).unwrap(),
            format!("\"C:\\Gõ Việt\\GoViet.exe\" {ARG}")
        );
        fs::create_dir(&root).unwrap();
        let name = root.join(PACKAGES[0].1);
        let foreign = root.join("other");
        fs::write(&foreign, b"untouched").unwrap();
        assert_eq!(needed(&root, false, false), Ok(false));
        fs::write(&name, b"unknown").unwrap();
        assert_eq!(needed(&root, false, false), Err(UNVERIFIED));
        fs::write(&name, unpack(PACKAGES[0].2, PACKAGES[0].3).unwrap()).unwrap();
        assert_eq!(needed(&root, false, false), Ok(true));
        assert_eq!(needed(&root, false, true), Ok(false));
        fs::remove_file(name).unwrap();
        fs::remove_file(foreign).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
