//! Only the per-user tray application is registered here. TSF is managed by Windows.
use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Off,
    Tray,
    Portable,
}
thread_local! {pub static CURRENT:Cell<Mode>=const{Cell::new(Mode::Off)};}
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
    pub fn read() -> Result<String, ()> {
        Ok(DATA.with(|s| s.borrow().clone()))
    }
    pub fn write(s: Option<&str>) -> bool {
        DATA.with(|v| v.replace(s.unwrap_or_default().to_owned()));
        true
    }
}
pub fn load() -> Mode {
    let mut mode = Mode::Off;
    if let (Ok(cmd), Ok(exe)) = (registry::read(), std::env::current_exe()) {
        for opt in [Mode::Portable, Mode::Tray] {
            if launch(opt, &exe).as_deref() == Some(&cmd) {
                mode = opt;
                break;
            }
        }
    }
    CURRENT.set(mode);
    mode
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
    if !registry::write(value.as_deref()) {
        return false;
    }
    load() == mode
}
pub unsafe fn change(h: HWND, mode: Mode) {
    if !save(mode) {
        notice(
            h,
            ui(
                "Không lưu được khởi động cùng Windows. Kiểm tra quyền ghi và độ dài đường dẫn.",
                "Could not save startup preferences. Check permissions and path length.",
            ),
        );
    }
    if !h.is_null() {
        refresh(h);
        panels::tips(h);
    }
}
pub unsafe fn on_install(h: HWND, installed: bool) {
    let mode = load();
    if installed && mode != Mode::Portable {
        change(h, Mode::Tray)
    } else if !installed && mode == Mode::Tray {
        change(h, Mode::Off)
    }
}
pub unsafe fn resume(h: HWND, argument: &str) {
    if argument != "--startup-portable" || load() != Mode::Portable {
        return;
    }
    if !portable::start(h) {
        notice(
            h,
            ui(
                "Không bật được Portable. Hãy mở Gõ Việt để thử lại.",
                "Portable did not start. Open Gõ Việt to try again.",
            ),
        );
        return;
    }
    if !VIET.get() {
        command(h, VI);
    }
}
#[test]
fn login_choices() {
    use Mode::*;
    assert_eq!(
        launch(Portable, std::path::Path::new(r"C:\Gõ Việt\GoViet.exe")).unwrap(),
        r#""C:\Gõ Việt\GoViet.exe" --startup-portable"#
    );
    assert!(launch(Tray, std::path::Path::new(&"v".repeat(260))).is_none());
    assert_eq!(load(), Off);
    unsafe {
        on_install(null_mut(), true);
        assert_eq!(load(), Tray);
        assert!(save(Off));
        assert_eq!(load(), Off);
        assert!(save(Portable));
        on_install(null_mut(), true);
        assert_eq!(load(), Portable);
        assert!(save(Tray));
        on_install(null_mut(), false);
        assert_eq!(load(), Off);
    }
}
