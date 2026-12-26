//! Permission changes and automated return to the desktop for updates. Windows shows the normal UAC prompt
//! for elevation. The desktop shell opens the standard session on return.
//! A one-use local pipe connects the two copies of the same executable.
use super::*;
use std::{
    fs::File,
    io::{self, Read, Write},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle},
    },
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use windows::{
    core::{Interface, BSTR},
    Win32::{
        System::{Com::*, Variant::VARIANT},
        UI::Shell::{IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows},
    },
};
use windows_sys::Win32::{
    Storage::FileSystem::*,
    System::{Pipes::*, Threading::*},
};
pub const ARG: &str = "--resume-permission";
const WAIT: Duration = Duration::from_secs(7);
fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
fn pause(until: Instant) -> io::Result<()> {
    if Instant::now() >= until {
        return Err(io::ErrorKind::TimedOut.into());
    }
    std::thread::sleep(Duration::from_millis(4));
    Ok(())
}
fn channel(id: &str) -> Option<Vec<u16>> {
    (id.len() == 32 && id.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| wide(&format!(r"\\.\pipe\GoViet.Change.{id}")))
}
unsafe fn connect(name: &[u16], admin: bool) -> io::Result<(File, u32)> {
    let until = Instant::now() + WAIT;
    let mut pid = 0;
    // The standard process owns the pipe in either direction. No remote
    // callers, impersonation, global message filters or shell commands.
    if admin {
        loop {
            let handle = CreateFileW(
                name.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                null(),
                OPEN_EXISTING,
                SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                null_mut(),
            );
            if handle != INVALID_HANDLE_VALUE {
                let file = File::from_raw_handle(handle);
                if SetNamedPipeHandleState(handle, &PIPE_NOWAIT, null(), null()) == 0
                    || GetNamedPipeServerProcessId(handle, &mut pid) == 0
                {
                    return Err(io::Error::last_os_error());
                }
                return Ok((file, pid));
            }
            if !matches!(GetLastError(), ERROR_FILE_NOT_FOUND | ERROR_PIPE_BUSY) {
                return Err(io::Error::last_os_error());
            }
            pause(until)?;
        }
    }
    let handle = CreateNamedPipeW(
        name.as_ptr(),
        PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
        PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
        1,
        65536,
        65536,
        0,
        null(),
    );
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let file = File::from_raw_handle(handle);
    loop {
        if ConnectNamedPipe(handle, null_mut()) != 0 || GetLastError() == ERROR_PIPE_CONNECTED {
            break;
        }
        if GetLastError() != ERROR_PIPE_LISTENING {
            return Err(io::Error::last_os_error());
        }
        pause(until)?;
    }
    if GetNamedPipeClientProcessId(handle, &mut pid) == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok((file, pid))
}
struct End<'a>(&'a File, Instant);
impl<'a> End<'a> {
    fn new(file: &'a File) -> Self {
        Self(file, Instant::now() + WAIT)
    }
}
impl Read for End<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let mut n = 0;
            if unsafe {
                ReadFile(
                    self.0.as_raw_handle(),
                    buf.as_mut_ptr(),
                    buf.len() as u32,
                    &mut n,
                    null_mut(),
                )
            } != 0
            {
                return Ok(n as usize);
            }
            if unsafe { GetLastError() } != ERROR_NO_DATA {
                return Err(io::Error::last_os_error());
            }
            pause(self.1)?;
        }
    }
}
impl Write for End<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        loop {
            let mut n = 0;
            if unsafe {
                WriteFile(
                    self.0.as_raw_handle(),
                    buf.as_ptr(),
                    buf.len().min(32768) as u32,
                    &mut n,
                    null_mut(),
                )
            } == 0
            {
                return Err(io::Error::last_os_error());
            }
            if n != 0 {
                return Ok(n as usize);
            }
            pause(self.1)?;
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
unsafe fn same_exe(pid: u32, exe: &Path) -> bool {
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    if process.is_null() {
        return false;
    }
    let mut path = vec![0; 32768];
    let mut n = path.len() as u32;
    let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut n) != 0;
    CloseHandle(process);
    ok && PathBuf::from(String::from_utf16_lossy(&path[..n as usize])) == exe
}
unsafe fn profile() -> io::Result<[u8; 32]> {
    use sha2::{Digest, Sha256};
    let mut data = [0u16; 260];
    if SHGetFolderPathW(
        null_mut(),
        CSIDL_PROFILE as i32,
        null_mut(),
        0,
        data.as_mut_ptr(),
    ) < 0
        || data[0] == 0
    {
        return Err(invalid());
    }
    Ok(Sha256::digest(String::from_utf16_lossy(&data).as_bytes()).into())
}
pub struct Change {
    pub after_update: bool,
    name: Vec<u16>,
    parent: u32,
    admin: bool,
    update: bool,
}
pub unsafe fn parse(arg: &str, existing: HWND) -> Option<Change> {
    if arg != ARG || existing.is_null() {
        return None;
    }
    let mut args = std::env::args().skip(2);
    let name = channel(&args.next()?)?;
    let (admin, update, after_update) = match args.next()?.as_str() {
        "admin" => (true, false, false),
        "updated-admin" => (true, false, true),
        "standard" => (false, false, false),
        "update" => (false, true, false),
        _ => return None,
    };
    let mut parent = 0;
    if args.next().is_some()
        || (IsUserAnAdmin() != 0) != admin
        || GetWindowThreadProcessId(existing, &mut parent) == 0
    {
        return None;
    }
    Some(Change {
        after_update,
        name,
        parent,
        admin,
        update,
    })
}
impl Change {
    pub unsafe fn receive(self, h: HWND) -> io::Result<()> {
        let (file, pid) = connect(&self.name, self.admin)?;
        if pid != self.parent
            || ((self.admin || self.update) && !same_exe(pid, &std::env::current_exe()?))
        {
            return Err(invalid());
        }
        let mut reader = End::new(&file);
        let mut writer = End::new(&file);
        writer.write_all(&profile()?)?;
        let update = if self.update {
            Some(updater::DesktopUpdate::read(&mut reader)?)
        } else {
            None
        };
        handoff::receive_from(h, &mut reader, &mut writer)?;
        // Keep the server side alive until the original process reads OK.
        let _ = reader.read_exact(&mut [0]);
        if let Some(update) = update {
            update.resume(h);
        }
        Ok(())
    }
}
unsafe fn desktop_launch(exe: &Path, args: &str) -> windows::core::Result<()> {
    use windows::Win32::UI::Shell::{
        SID_STopLevelBrowser, ShellWindows, SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH,
    };
    let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
    let empty = VARIANT::default();
    let desktop = windows.FindWindowSW(
        &VARIANT::from(0i32),
        &empty,
        SWC_DESKTOP,
        &mut 0,
        SWFO_NEEDDISPATCH,
    )?;
    let provider: IServiceProvider = desktop.cast()?;
    let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
    let folder: IShellFolderViewDual = browser
        .QueryActiveShellView()?
        .GetItemObject::<IDispatch>(SVGIO_BACKGROUND)?
        .cast()?;
    let shell: IShellDispatch2 = folder.Application()?.cast()?;
    shell.ShellExecute(
        &BSTR::from(exe.to_string_lossy().as_ref()),
        &VARIANT::from(args),
        &empty,
        &VARIANT::from("open"),
        &VARIANT::from(1i32),
    )
}
// Use the desktop shell so an elevated copy does not start an elevated browser.
pub(super) unsafe fn open_project(h: HWND) -> io::Result<()> {
    launch(h, Path::new(super::options::PROJECT_URL), "", false).map(|_| ())
}
pub(super) unsafe fn desktop_keyboard_repair(h: HWND, install: bool) -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let args = if install {
        let finish = setup::keyboard::FINISH;
        setup::keyboard::consent::issue()
            .map_or_else(|| finish.to_owned(), |id| format!("{finish} {id}"))
    } else {
        setup::keyboard::ARG.to_owned()
    };
    launch(h, &exe, &args, false).map(|_| ())
}
unsafe fn launch(h: HWND, exe: &Path, args: &str, enable: bool) -> io::Result<Option<u32>> {
    if !enable {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(io::Error::other)?;
        let result = desktop_launch(exe, args);
        CoUninitialize();
        result.map_err(io::Error::other)?;
        return Ok(Some(0));
    }
    let path: Vec<_> = exe.as_os_str().encode_wide().chain([0]).collect();
    let args = wide(args);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        hwnd: h,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: w!("runas"),
        lpFile: path.as_ptr(),
        lpParameters: args.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    if ShellExecuteExW(&mut info) == 0 {
        return if GetLastError() == ERROR_CANCELLED {
            Ok(None)
        } else {
            Err(io::Error::last_os_error())
        };
    }
    let pid = GetProcessId(info.hProcess);
    CloseHandle(info.hProcess);
    if pid == 0 {
        return Err(invalid());
    }
    Ok(Some(pid))
}

pub(super) unsafe fn desktop_update(h: HWND, manual: bool, bytes: &[u8]) -> io::Result<()> {
    if IsUserAnAdmin() == 0 {
        return Err(invalid());
    }
    EnableWindow(h, 0);
    let result = transfer(h, Action::Update(manual, bytes));
    if !matches!(result, Ok(true)) {
        EnableWindow(h, 1);
        return Err(invalid());
    }
    Ok(())
}

enum Action<'a> {
    Set(bool),
    Update(bool, &'a [u8]),
    RestoreAdmin,
}
unsafe fn transfer(h: HWND, action: Action<'_>) -> io::Result<bool> {
    let enable = matches!(action, Action::Set(true) | Action::RestoreAdmin);
    let persist = matches!(action, Action::Set(_));
    let data = handoff::snapshot(h).map_err(|_| invalid())?;
    let exe = std::env::current_exe()?;
    let id = format!(
        "{:032x}",
        CoCreateGuid().map_err(io::Error::other)?.to_u128()
    );
    let mode = if matches!(action, Action::Update(..)) {
        "update"
    } else if matches!(action, Action::RestoreAdmin) {
        "updated-admin"
    } else if enable {
        "admin"
    } else {
        "standard"
    };
    let args = format!("{ARG} {id} {mode}");
    let Some(expected) = launch(h, &exe, &args, enable)? else {
        return Ok(false);
    };
    let (file, pid) = connect(&channel(&id).ok_or_else(invalid)?, !enable)?;
    if (enable && expected != pid) || (!enable && !same_exe(pid, &exe)) {
        return Err(invalid());
    }
    let mut stream = End::new(&file);
    let mut identity = [0; 32];
    stream.read_exact(&mut identity)?;
    if identity != profile()? {
        return Err(invalid());
    }
    if let Action::Update(manual, bytes) = action {
        updater::DesktopUpdate::write(&mut stream, manual, bytes)?;
    }
    stream.write_all(&data)?;
    let mut ready = [0; 5];
    stream.read_exact(&mut ready)?;
    if &ready != b"READY" {
        return Err(invalid());
    }
    let previous = startup::admin_requested();
    if persist && !settings::local::save(settings::local::ADMIN, enable as u64) {
        return Err(invalid());
    }
    let was_on = portable::enabled();
    AllowSetForegroundWindow(pid);
    portable::stop();
    let mut ok = [0; 2];
    if stream.write_all(b"GO").is_err() || stream.read_exact(&mut ok).is_err() || &ok != b"OK" {
        if persist {
            settings::local::save(settings::local::ADMIN, previous as u64);
        }
        if was_on {
            portable::start(h);
        }
        return Err(invalid());
    }
    let _ = stream.write_all(b".");
    Ok(true)
}
// The new version has already acknowledged the old instance. A declined
// UAC prompt must never roll it back or change the persisted preference.
pub unsafe fn restore_admin(h: HWND) -> bool {
    if IsUserAnAdmin() != 0 {
        return false;
    }
    EnableWindow(h, 0);
    let result = transfer(h, Action::RestoreAdmin);
    finish_restore(h, result)
}
unsafe fn finish_restore(h: HWND, result: io::Result<bool>) -> bool {
    if matches!(result, Ok(true)) {
        DestroyWindow(h);
        return true;
    }
    EnableWindow(h, 1);
    refresh(h);
    if result.is_err() {
        notice(h,ui("Đã cập nhật. Không thể trở về quyền quản trị, Gõ Việt tiếp tục chạy với quyền thường.","Updated. Administrator access could not be restored. Gõ Việt is running with standard privileges."));
    }
    false
}
pub unsafe fn change(h: HWND, enable: bool) -> Result<(), String> {
    options::flush(h);
    if options::pending() {
        return Err(ui(
            "Hoàn tất hoặc xóa hàng gõ tắt chưa lưu trước khi đổi quyền.",
            "Complete or remove unfinished expansion rows before switching privileges.",
        )
        .into());
    }
    // Do not nest another launch while the Windows prompt is active.
    EnableWindow(h, 0);
    let result = transfer(h, Action::Set(enable));
    if matches!(result, Ok(true)) {
        DestroyWindow(h);
        return Ok(());
    }
    EnableWindow(h, 1);
    refresh(h);
    if result.is_err() {
        return Err(ui("Chưa chuyển được quyền. Gõ Việt giữ phiên hiện tại và bản nháp. Hãy dùng cùng tài khoản Windows và thử lại.","Could not switch privileges. Your current session and draft remain open. Use the same Windows account and try again.").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "needs the local release build and Windows Explorer, no elevation"]
    fn shell_resume() {
        unsafe {
            use std::time::Duration;
            assert_eq!(IsUserAnAdmin(), 0);
            assert!(FindWindowW(RELEASE_CLASS, null()).is_null());
            let h = create();
            SetWindowTextW(
                GetDlgItem(h, EDIT),
                wide(&"Ánh sao đêm 🪴\r\n".repeat(12000)).as_ptr(),
            );
            panels::open(h, OPTIONS);
            let data = handoff::snapshot(h).unwrap();
            // Simulate a previous instance, without opening a UAC prompt or
            // writing the real administrator preference on this account.
            let owner = WNDCLASSW {
                lpfnWndProc: Some(DefWindowProcW),
                hInstance: GetModuleHandleW(null()),
                lpszClassName: RELEASE_CLASS,
                ..Default::default()
            };
            assert_ne!(RegisterClassW(&owner), 0);
            let host = CreateWindowExW(
                0,
                RELEASE_CLASS,
                TITLE,
                WS_POPUP,
                0,
                0,
                1,
                1,
                null_mut(),
                null_mut(),
                owner.hInstance,
                null(),
            );
            assert!(!host.is_null());
            let exe = std::env::current_dir()
                .unwrap()
                .parent()
                .unwrap()
                .join("target")
                .join("release")
                .join("goviet.exe");
            let id = format!("{:032x}", CoCreateGuid().unwrap().to_u128());
            let args = format!("{ARG} {id} standard");
            launch(h, &exe, &args, false).unwrap().unwrap();
            let (file, pid) = connect(&channel(&id).unwrap(), true).unwrap();
            assert!(same_exe(pid, &exe));
            let mut io = End::new(&file);
            let mut identity = [0; 32];
            io.read_exact(&mut identity).unwrap();
            assert_eq!(identity, profile().unwrap());
            io.write_all(&data).unwrap();
            let mut ready = [0; 5];
            io.read_exact(&mut ready).unwrap();
            assert_eq!(&ready, b"READY");
            io.write_all(b"GO").unwrap();
            let mut ack = [0; 2];
            io.read_exact(&mut ack).unwrap();
            assert_eq!(&ack, b"OK");
            io.write_all(b".").unwrap();
            DestroyWindow(host);
            let child = FindWindowW(RELEASE_CLASS, null());
            let mut actual = 0;
            GetWindowThreadProcessId(child, &mut actual);
            assert_eq!(actual, pid);
            let proc = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            assert!(!proc.is_null());
            std::thread::sleep(Duration::from_millis(100));
            PostMessageW(child, WM_SYSCOMMAND, SYSTEM_EXIT, 0);
            assert_eq!(WaitForSingleObject(proc, 4000), WAIT_OBJECT_0);
            CloseHandle(proc);
            DestroyWindow(h);
        }
    }
    #[test]
    fn cancelled_restore_keeps_running_and_preserves_setting() {
        unsafe {
            let h = create();
            for saved in [true, false] {
                assert!(settings::local::save(settings::local::ADMIN, saved as u64));
                EnableWindow(h, 0);
                assert!(!finish_restore(h, Ok(false)));
                assert_ne!(IsWindowEnabled(h), 0);
                assert_eq!(startup::admin_requested(), saved);
            }
            assert!(finish_restore(h, Ok(true)));
            assert_eq!(IsWindow(h), 0);
        }
    }
    #[test]
    fn private_channel() {
        assert!(channel("bad/path").is_none());
        unsafe {
            let id = format!("{:032x}", CoCreateGuid().unwrap().to_u128());
            let name = channel(&id).unwrap();
            let server = name.clone();
            let t = std::thread::spawn(move || {
                let (file, pid) = connect(&server, false).unwrap();
                assert_eq!(pid, std::process::id());
                let mut io = End::new(&file);
                let mut msg = vec![0; 2000040];
                io.read_exact(&mut msg).unwrap();
                assert!(msg.iter().all(|&b| b == 45));
                io.write_all(b"OK").unwrap();
                io.read_exact(&mut [0]).unwrap();
            });
            let (file, pid) = connect(&name, true).unwrap();
            assert!(same_exe(pid, &std::env::current_exe().unwrap()));
            let mut io = End::new(&file);
            io.write_all(&vec![45; 2000040]).unwrap();
            let mut ack = [0; 2];
            io.read_exact(&mut ack).unwrap();
            assert_eq!(&ack, b"OK");
            io.write_all(b".").unwrap();
            t.join().unwrap();
        }
    }
}
