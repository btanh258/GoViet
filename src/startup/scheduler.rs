//! One interactive, least-privilege task per account. No stored password.
use std::ptr::null_mut;
use windows::{
    core::{Interface, BSTR},
    Win32::System::{Com::*, TaskScheduler::*, Variant::VARIANT},
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, LocalFree},
    Security::{
        Authorization::ConvertSidToStringSidW, GetTokenInformation, TokenUser, TOKEN_QUERY,
        TOKEN_USER,
    },
    System::Threading::{GetCurrentProcess, OpenProcessToken},
};

const MARK: &str = "GoViet.Input.v1";
unsafe fn account() -> Option<String> {
    let mut handle = null_mut();
    if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) == 0 {
        return None;
    }
    let mut buf = [0usize; 32];
    let ok = GetTokenInformation(
        handle,
        TokenUser,
        buf.as_mut_ptr().cast(),
        size_of_val(&buf) as _,
        &mut 0,
    );
    CloseHandle(handle);
    if ok == 0 {
        return None;
    }
    let mut out = null_mut();
    if ConvertSidToStringSidW((*buf.as_ptr().cast::<TOKEN_USER>()).User.Sid, &mut out) == 0 {
        return None;
    }
    let sid = windows::core::PCWSTR(out).to_string().ok();
    LocalFree(out.cast());
    sid
}

fn xml(sid: &str, command: &str) -> Option<String> {
    let (path, arg) = command.strip_prefix('"')?.rsplit_once("\" ")?;
    if !matches!(arg, "--startup-tray" | "--startup-portable")
        || path.contains(['"', '\0', '\n', '\r'])
        || path.is_empty()
    {
        return None;
    }
    let path = path.strip_prefix(r"\\?\").unwrap_or(path);
    let path = path
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    Some(format!(
        r#"<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>Gõ Việt · Start in the notification area at sign-in</Description></RegistrationInfo>
<Triggers><LogonTrigger><UserId>{sid}</UserId></LogonTrigger></Triggers>
<Principals><Principal id="User"><UserId>{sid}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>LeastPrivilege</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><ExecutionTimeLimit>PT0S</ExecutionTimeLimit><Priority>5</Priority></Settings>
<Data>{MARK}</Data><Actions Context="User"><Exec><Command>{path}</Command><Arguments>{arg}</Arguments></Exec></Actions>
</Task>"#
    ))
}

struct Apartment(bool);
impl Drop for Apartment {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() }
        }
    }
}
struct Task {
    folder: ITaskFolder,
    name: BSTR,
    sid: String,
    _apartment: Apartment,
}
impl Task {
    unsafe fn open(prefix: &str) -> Option<Self> {
        let init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if init.is_err() && init != windows::Win32::Foundation::RPC_E_CHANGED_MODE {
            return None;
        }
        let apartment = Apartment(init.is_ok());
        let sid = account()?;
        let name = BSTR::from(format!("{prefix}-{sid}").as_str());
        let service: ITaskService =
            CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER).ok()?;
        let empty = VARIANT::default();
        service.Connect(&empty, &empty, &empty, &empty).ok()?;
        let folder = service.GetFolder(&BSTR::from("\\")).ok()?;
        Some(Self {
            folder,
            name,
            sid,
            _apartment: apartment,
        })
    }
    // None means unverified or foreign. An absent task is a valid empty state.
    unsafe fn read(&self) -> Option<Option<(String, bool)>> {
        let task = match self.folder.GetTask(&self.name) {
            Ok(t) => t,
            Err(e) if e.code() == windows::core::HRESULT::from_win32(2) => return Some(None),
            Err(_) => return None,
        };
        let def = task.Definition().ok()?;
        let mut mark = BSTR::new();
        def.Data(&mut mark).ok()?;
        if mark != MARK {
            return None;
        }
        let actions = def.Actions().ok()?;
        let mut count = 0;
        actions.Count(&mut count).ok()?;
        if count != 1 {
            return None;
        }
        let exec: IExecAction = actions.get_Item(1).ok()?.cast().ok()?;
        let (mut path, mut args) = (BSTR::new(), BSTR::new());
        exec.Path(&mut path).ok()?;
        exec.Arguments(&mut args).ok()?;
        let cmd = format!("\"{path}\" {args}");
        xml(&self.sid, &cmd)?;
        Some(Some((cmd, task.Enabled().ok()?.as_bool())))
    }
    unsafe fn set(&self, command: Option<&str>) -> Option<()> {
        let before = self.read()?;
        if let Some(cmd) = command {
            let text = xml(&self.sid, cmd)?;
            let empty = VARIANT::default();
            let flags = if before.is_some() {
                TASK_UPDATE
            } else {
                TASK_CREATE
            };
            self.folder
                .RegisterTask(
                    &self.name,
                    &BSTR::from(text.as_str()),
                    flags.0,
                    &VARIANT::from(self.sid.as_str()),
                    &empty,
                    TASK_LOGON_INTERACTIVE_TOKEN,
                    &empty,
                )
                .ok()?;
            if !self
                .read()
                .flatten()
                .is_some_and(|(c, enabled)| enabled && super::same_command(&c, cmd))
            {
                if before.is_none() {
                    let _ = self.folder.DeleteTask(&self.name, 0);
                }
                return None;
            }
        } else if before.is_some() {
            self.folder.DeleteTask(&self.name, 0).ok()?;
        }
        Some(())
    }
}
#[cfg(not(test))]
pub(super) fn read() -> Option<String> {
    unsafe {
        let (cmd, enabled) = Task::open("GoViet.Input")?.read()??;
        // A disabled task is an explicit opt-out. Reserve None for no task.
        Some(if enabled { cmd } else { String::new() })
    }
}
#[cfg(not(test))]
pub(super) fn write(command: Option<&str>) -> bool {
    unsafe {
        Task::open("GoViet.Input")
            .and_then(|t| t.set(command))
            .is_some()
    }
}

#[cfg(test)]
#[test]
fn limited_interactive_task() {
    let cmd = r#""C:\A&B\Gõ Việt.exe" --startup-portable"#;
    let text = xml("S-1-5-21-123", cmd).unwrap();
    assert!(text.contains(r"C:\A&amp;B\Gõ Việt.exe") && text.contains("LeastPrivilege"));
    assert!(!text.contains("<Delay>") && !text.contains("HighestAvailable"));
    assert!(xml("S-1", r#""foo" --invalid"#).is_none());
}

#[cfg(test)]
#[test]
#[ignore = "round trip a uniquely named, temporary task using the current desktop account"]
fn round_trip() {
    unsafe {
        let task = Task::open(&format!("GoViet.Test.{}", std::process::id())).unwrap();
        assert_eq!(task.read(), Some(None));
        let exe = std::env::current_exe().unwrap();
        let check = (|| {
            for mode in [super::Mode::Portable, super::Mode::Tray] {
                let command = super::launch(mode, &exe)?;
                task.set(Some(&command))?;
                let (value, enabled) = task.read()??;
                if !enabled || !super::same_command(&value, &command) {
                    return None;
                }
            }
            Some(())
        })();
        let cleaned = task.set(None);
        assert_eq!(cleaned, Some(()));
        assert_eq!(task.read(), Some(None));
        assert_eq!(check, Some(()));
    }
}
