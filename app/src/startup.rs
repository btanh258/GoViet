//! Only the per-user tray application is registered here. TSF is managed by Windows.
use super::*;
use settings::local;
mod scheduler;
#[cfg(not(test))]
use scheduler as login;
#[cfg(test)]
mod login {
    use super::*;
    thread_local! {
        static TASK: RefCell<Option<String>>=const{RefCell::new(None)};
        pub(super) static FAIL:Cell<bool>=const{Cell::new(false)};
    }
    pub(super) fn read() -> Option<String> {
        TASK.with_borrow(Clone::clone)
    }
    pub(super) fn write(cmd: Option<&str>) -> bool {
        if FAIL.get() {
            return false;
        }
        TASK.set(cmd.map(str::to_owned));
        true
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Off,
    Tray,
    Portable,
}
thread_local! {pub static CURRENT:Cell<Mode>=const{Cell::new(Mode::Off)};}

// Windows may reuse the old FileDescription after an in-place upgrade.
// Leave missing entries and custom names alone, even for other GoViet copies.
pub fn refresh_display_name() {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Registry::*;
    let Ok(path) = std::env::current_exe() else {
        return;
    };
    let name: Vec<_> = path
        .as_os_str()
        .encode_wide()
        .chain(".FriendlyAppName\0".encode_utf16())
        .collect();
    let key =
        w!("Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\Shell\\MuiCache");
    let old = wide("Gõ Việt Telex");
    let mut data = [0u16; 32];
    let mut size = size_of_val(&data) as u32;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name.as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        ) == 0
            && data.get(..size as usize / 2) == Some(old.as_slice())
        {
            let value = wide("Gõ Việt");
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key,
                name.as_ptr(),
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            );
        }
    }
}
fn same_command(saved: &str, expected: &str) -> bool {
    fn normalize(s: &str) -> &str {
        let path = s.strip_prefix('"').unwrap_or(s);
        path.strip_prefix(r"\\?\").unwrap_or(path)
    }
    saved.starts_with('"') && normalize(saved).eq_ignore_ascii_case(normalize(expected))
}
fn launch(mode: Mode, exe: &std::path::Path) -> Option<String> {
    let argument = match mode {
        Mode::Off => return None,
        Mode::Tray => "--startup-tray",
        Mode::Portable => "--startup-portable",
    };
    let command = format!("\"{}\" {argument}", exe.to_str()?);
    (command.encode_utf16().count() < 260).then_some(command)
}
#[cfg(not(test))]
mod registry {
    use super::*;
    use windows_sys::Win32::System::Registry::*;
    const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    const NAME: *const u16 = w!("GoViet.Input");
    pub fn allowed() -> bool {
        // Don't migrate a Run entry disabled via Windows startup settings.
        let mut data = [0u8; 64];
        let mut size = data.len() as u32;
        let key =
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
        match unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key,
                NAME,
                RRF_RT_REG_BINARY,
                null_mut(),
                data.as_mut_ptr().cast(),
                &mut size,
            )
        } {
            2 => true,
            0 => size >= 4 && matches!(data[0], 2 | 6),
            _ => false,
        }
    }
    pub fn read() -> Result<String, ()> {
        unsafe {
            let mut data = [0u16; 261];
            let mut n = 522;
            match RegGetValueW(
                HKEY_CURRENT_USER,
                RUN,
                NAME,
                RRF_RT_REG_SZ,
                null_mut(),
                data.as_mut_ptr().cast(),
                &mut n,
            ) {
                0 => {
                    String::from_utf16(&data[..(n as usize / 2).saturating_sub(1)]).map_err(|_| ())
                }
                2 => Ok(String::new()),
                _ => Err(()),
            }
        }
    }
    pub fn write(s: Option<&str>) -> bool {
        unsafe {
            if let Some(cmd) = s {
                let data = wide(cmd);
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    NAME,
                    REG_SZ,
                    data.as_ptr().cast(),
                    (2 * data.len()) as u32,
                ) == 0
            } else {
                matches!(RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME), 0 | 2)
            }
        }
    }
}
#[cfg(test)]
mod registry {
    use super::*;
    thread_local! {static DATA:RefCell<String>=const{RefCell::new(String::new())};}
    pub fn allowed() -> bool {
        true
    }
    pub fn read() -> Result<String, ()> {
        Ok(DATA.with(|s| s.borrow().clone()))
    }
    pub fn write(s: Option<&str>) -> bool {
        DATA.with(|v| v.replace(s.unwrap_or_default().to_owned()));
        true
    }
}
fn mode_for(cmd: &str) -> Mode {
    if let Ok(exe) = std::env::current_exe() {
        for opt in [Mode::Portable, Mode::Tray] {
            if launch(opt, &exe).is_some_and(|s| same_command(cmd, &s)) {
                return opt;
            }
        }
    }
    Mode::Off
}
// Repair only our enabled, marked task after a move. A second copy must
// not take over a working task, or one on a disconnected volume.
fn moved_command(cmd: &str, exe: &std::path::Path) -> Option<String> {
    let (old, arg) = cmd.strip_prefix('"')?.split_once("\" ")?;
    let mode = match arg {
        "--startup-portable" => Mode::Portable,
        "--startup-tray" => Mode::Tray,
        _ => return None,
    };
    let old = std::path::Path::new(old);
    let root = old.ancestors().last()?;
    use std::path::{Component, Prefix};
    let Component::Prefix(prefix) = old.components().next()? else {
        return None;
    };
    if !old.is_absolute()
        || !matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        || !root.is_dir()
        || old.try_exists().ok()?
        || !exe.is_file()
    {
        return None;
    }
    launch(mode, exe)
}
fn load_task(cmd: &str, repair: bool) -> Mode {
    let mode = mode_for(cmd);
    if !repair || mode != Mode::Off {
        return mode;
    }
    if let Some(new) = std::env::current_exe()
        .ok()
        .and_then(|exe| moved_command(cmd, &exe))
    {
        if login::read().as_deref() == Some(cmd) && login::write(Some(&new)) {
            return mode_for(&new);
        }
    }
    Mode::Off
}
pub fn load() -> Mode {
    load_mode(false)
}
fn load_mode(repair: bool) -> Mode {
    let mode = login::read()
        .map(|s| load_task(&s, repair))
        .unwrap_or_else(|| {
            registry::read()
                .ok()
                .filter(|s| !s.is_empty() && registry::allowed())
                .map_or(Mode::Off, |s| mode_for(&s))
        });
    CURRENT.set(mode);
    mode
}
// Run after input has started. Leave an older copy or a disabled entry alone.
pub fn migrate() {
    if let Ok(cmd) = registry::read() {
        if !cmd.is_empty() && registry::allowed() && mode_for(&cmd) != Mode::Off {
            replace_legacy(&cmd, Some(&cmd));
        }
    }
}
fn replace_legacy(old: &str, command: Option<&str>) -> bool {
    if !login::write(command) {
        return false;
    }
    if old.is_empty() || (registry::read().as_deref() == Ok(old) && registry::write(None)) {
        return true;
    }
    if command.is_some() {
        login::write(None);
    }
    false
}
pub fn save(mode: Mode) -> bool {
    let Ok(old) = registry::read() else {
        return false;
    };
    if !old.is_empty()
        && !old.ends_with("\" --startup-tray")
        && !old.ends_with("\" --startup-portable")
    {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let value = launch(mode, &exe);
    if mode != Mode::Off && value.is_none() {
        return false;
    }
    if !replace_legacy(&old, value.as_deref()) {
        return false;
    }
    settings::saved(load() == mode)
}
pub unsafe fn change(h: HWND, mode: Mode) {
    if !save(mode) {
        notice(
            h,
            ui(
                "Không lưu được khởi động cùng Windows. Kiểm tra quyền tạo tác vụ trong Task Scheduler và đường dẫn Gõ Việt.",
                "Could not save startup preferences. Check Task Scheduler permissions and the Gõ Việt path.",
            ),
        );
    }
    if !h.is_null() {
        refresh(h);
        panels::tips(h);
    }
}
// Migrate older installations that could still have Portable enabled.
// An existing installation with startup explicitly off must stay off.
pub unsafe fn sync_install(h: HWND, changed: bool) {
    let installed = setup::installed();
    INSTALLED.set(installed);
    setup::keyboard::invalidate();
    mode_key::sync(h);
    let mode = load_mode(!changed);
    if installed {
        portable::stop();
        if local::read(local::PORTABLE) == 1 {
            remember_portable(false);
        }
        if changed || mode == Mode::Portable {
            change(h, Mode::Tray);
        }
    } else if changed && mode == Mode::Tray {
        change(h, Mode::Off);
    }
    if !h.is_null() {
        panels::installation_layout(h);
        refresh(h);
    }
}
// The session choice is independent of the logon task. A deliberate stop must
// survive an ordinary reopen without removing the sign-in preference.
pub fn remember_portable(active: bool) -> bool {
    local::save(local::PORTABLE, if active { 1 } else { 2 })
}
fn should_start(argument: &str, mode: Mode, previous: u64) -> bool {
    match argument {
        "--startup-portable" => mode == Mode::Portable,
        "--startup-tray" | "--tray" => false,
        "" => previous == 1 || (previous == 0 && mode == Mode::Portable),
        _ => false,
    }
}
pub fn admin_requested() -> bool {
    local::read(local::ADMIN) == 1
}
pub unsafe fn toggle_admin(h: HWND) -> Result<(), String> {
    let enable = !admin_requested();
    if enable && !popup::confirm(h,ui("Quyền quản trị","Administrator access"),
        ui("Gõ Việt sẽ mở lại ngay sau khi bạn đồng ý với Windows. Bản nháp và trạng thái Portable được giữ. Windows cũng sẽ hỏi quyền khi mở ứng dụng sau này, kể cả lúc đăng nhập.\n\nBạn có thể cập nhật ngay cả khi bật quyền quản trị.","Gõ Việt will restart as soon as you approve the Windows prompt. Your draft and Portable mode are kept. Windows will also ask at future launches, including sign-in.\n\nYou can update even with Administrator enabled."),
        ui("Áp dụng ngay","Apply now")) {return Ok(());}
    if enable != (IsUserAnAdmin() != 0) {
        return relaunch::change(h, enable);
    }
    if !local::save(local::ADMIN, enable as u64) {
        return Err(ui(
            "Không lưu được lựa chọn quản trị.",
            "Could not save the administrator preference.",
        )
        .into());
    }
    refresh(h);
    Ok(())
}
// Only forward the fixed startup modes. Never elevate the updater,
// session-transfer arguments, setup commands or arbitrary parameters.
fn elevation_args(argument: &str) -> Option<&'static str> {
    match argument {
        "" => Some("--admin-session"),
        "--startup-portable" => Some("--startup-portable --admin-session"),
        "--startup-tray" => Some("--startup-tray --admin-session"),
        "--tray" => Some("--tray --admin-session"),
        _ => None,
    }
}
pub unsafe fn request_admin(argument: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let Some(args) = elevation_args(argument) else {
        return false;
    };
    if cfg!(test) || IsUserAnAdmin() != 0 || !admin_requested() || std::env::args().nth(2).is_some()
    {
        return false;
    }
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let path: Vec<_> = exe.as_os_str().encode_wide().chain([0]).collect();
    let params = wide(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: path.as_ptr(),
        lpParameters: params.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    if ShellExecuteExW(&mut info) != 0 {
        return true;
    }
    if GetLastError() != ERROR_CANCELLED {
        notice(
            null_mut(),
            ui(
                "Không mở được với quyền quản trị. Gõ Việt tiếp tục chạy quyền thường.",
                "Administrator access was unavailable. Continuing with standard privileges.",
            ),
        );
    }
    false
}
pub unsafe fn resume(h: HWND, argument: &str) {
    let argument = if argument == "--admin-session" {
        ""
    } else {
        argument
    };
    // WM_CREATE has already loaded the login mode. Don't open another COM
    // connection to Task Scheduler before enabling input.
    if INSTALLED.get() || !should_start(argument, CURRENT.get(), local::read(local::PORTABLE)) {
        return;
    }
    if !portable::start_session(h) {
        notice(
            h,
            ui(
                "Không bật được Portable. Hãy mở Gõ Việt để thử lại.",
                "Portable did not start. Open Gõ Việt to try again.",
            ),
        );
        return;
    }
    if argument == "--startup-portable" && !VIET.get() {
        command(h, VI);
    }
}
#[test]
fn repair_only_a_missing_task_target() {
    let exe = std::env::current_exe().unwrap();
    let old = std::env::temp_dir().join(format!("goviet-move-{}.exe", std::process::id()));
    for mode in [Mode::Portable, Mode::Tray] {
        let command = launch(mode, &old).unwrap();
        assert!(login::write(Some(&command)));
        std::fs::write(&old, b"existing").unwrap();
        assert_eq!(load_mode(true), Mode::Off);
        assert_eq!(login::read(), Some(command.clone()));
        std::fs::remove_file(&old).unwrap();
        assert_eq!(load(), Mode::Off);
        login::FAIL.set(true);
        assert_eq!(load_mode(true), Mode::Off);
        login::FAIL.set(false);
        assert_eq!(load_mode(true), mode);
        assert_eq!(login::read(), launch(mode, &exe));
    }
    assert!(moved_command("\"a.exe\" --startup-tray", &exe).is_none());
    assert!(moved_command("\"C:\\old.exe\" --other", &exe).is_none());
    assert!(save(Mode::Off));
    assert_eq!(load_mode(true), Mode::Off);
}
#[test]
fn sessions_and_uac() {
    use Mode::*;
    assert!(!should_start("", Off, 0));
    assert!(should_start("", Portable, 0));
    assert!(should_start("", Off, 1));
    assert!(!should_start("", Portable, 2));
    assert!(should_start("--startup-portable", Portable, 2));
    assert!(!should_start("--startup-tray", Tray, 1));
    assert!(!should_start("--startup-portable", Off, 1));
    assert!(elevation_args("").is_some());
    assert!(elevation_args("--startup-portable")
        .unwrap()
        .starts_with("--startup-portable "));
    for arg in [
        handoff::ARG,
        "--install",
        "--uninstall",
        "--admin-session",
        "random",
    ] {
        assert!(elevation_args(arg).is_none());
    }
    assert!(!admin_requested());
    assert!(local::save(local::ADMIN, 1));
    assert!(remember_portable(true) && save(Portable));
    assert!(admin_requested() && load() == Portable);
    assert!(remember_portable(false));
    assert_eq!(load(), Portable);
    assert!(settings::clear());
    assert!(!admin_requested());
    assert_eq!(local::read(local::PORTABLE), 0);
}
#[test]
fn migrate_only_our_own_command_after_successful_registration() {
    let exe = std::env::current_exe().unwrap();
    let old = launch(Mode::Portable, &exe).unwrap();
    registry::write(Some(&old));
    login::FAIL.set(true);
    migrate();
    assert_eq!(registry::read().unwrap(), old);
    assert_eq!(load(), Mode::Portable);
    login::FAIL.set(false);
    migrate();
    assert!(registry::read().unwrap().is_empty());
    assert_eq!(login::read(), Some(old));
    assert!(save(Mode::Off));
    let other = r#""D:\Other\GoViet.exe" --startup-tray"#;
    registry::write(Some(other));
    migrate();
    assert_eq!(registry::read().unwrap(), other);
    assert_eq!(login::read(), None);
}
#[test]
fn login_choices() {
    use Mode::*;
    assert_eq!(
        launch(Portable, std::path::Path::new(r"C:\Gõ Việt\GoViet.exe")).unwrap(),
        r#""C:\Gõ Việt\GoViet.exe" --startup-portable"#
    );
    let cmd = r#""C:\Gõ Việt\GoViet.exe" --startup-portable"#;
    assert!(same_command(
        cmd,
        r#""\\?\C:\Gõ Việt\goviet.exe" --startup-portable"#
    ));
    assert!(!same_command(
        cmd,
        r#""D:\Gõ Việt\goviet.exe" --startup-portable"#
    ));
    assert!(launch(Tray, std::path::Path::new(&"v".repeat(260))).is_none());
    assert_eq!(load(), Off);
    unsafe {
        setup::MOCK_INSTALLED.set(true);
        sync_install(null_mut(), true);
        assert_eq!(load(), Tray);
        assert!(save(Off));
        assert_eq!(load(), Off);
        assert!(save(Portable));
        sync_install(null_mut(), false);
        assert_eq!(load(), Tray);
        assert!(save(Off));
        sync_install(null_mut(), false);
        assert_eq!(load(), Off);
        assert!(save(Tray));
        setup::MOCK_INSTALLED.set(false);
        sync_install(null_mut(), true);
        assert_eq!(load(), Off);
    }
}
