//! Check public GitHub Releases daily or on request. Workers never access the editor,
//! the user's preferences, clipboard, GitHub login or a URL supplied by a release.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use windows_sys::Win32::Networking::WinHttp::*;
const MAX: usize = 32 * 1024 * 1024;
pub const READY: u32 = WM_APP + 72;
#[derive(Debug)]
enum Failure {
    Network,
    Status(u32),
    Invalid,
    Integrity,
    Write,
    Rollback,
    Launch,
    Interrupted,
    Desktop,
}
type Outcome<T> = Result<T, Failure>;
struct Internet(*mut c_void);
impl Internet {
    fn new(p: *mut c_void) -> Outcome<Self> {
        if p.is_null() {
            Err(Failure::Network)
        } else {
            Ok(Self(p))
        }
    }
}
impl Drop for Internet {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn get(host: &str, path: &str, max: usize) -> Outcome<Vec<u8>> {
    let start = Instant::now();
    unsafe {
        let session = Internet::new(WinHttpOpen(
            w!("GoViet-Updater/1"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        if WinHttpSetTimeouts(session.0, 6000, 8000, 10000, 15000) == 0 {
            return Err(Failure::Network);
        }
        let conn = Internet::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let req = Internet::new(WinHttpOpenRequest(
            conn.0,
            w!("GET"),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        if WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            (&policy as *const u32).cast(),
            4,
        ) == 0
            || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, null_mut()) == 0
        {
            return Err(Failure::Network);
        }
        let mut status = 0u32;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&mut status as *mut u32).cast(),
            &mut 4,
            null_mut(),
        ) == 0
        {
            return Err(Failure::Network);
        }
        if status != 200 {
            return Err(Failure::Status(status));
        }
        let mut out = Vec::new();
        let mut chunk = [0u8; 16384];
        loop {
            let mut got = 0;
            if start.elapsed() > Duration::from_secs(90)
                || WinHttpReadData(
                    req.0,
                    chunk.as_mut_ptr().cast(),
                    chunk.len() as u32,
                    &mut got,
                ) == 0
            {
                return Err(Failure::Network);
            }
            if got == 0 {
                break;
            }
            if out.len() + got as usize > max {
                return Err(Failure::Invalid);
            }
            out.extend_from_slice(&chunk[..got as usize]);
        }
        Ok(out)
    }
}
#[derive(Debug, Clone)]
struct Release {
    tag: String,
    number: (u32, u32),
    size: usize,
    sha: String,
}
fn version(tag: &str) -> Option<(u32, u32)> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut part = || {
        let s = parts.next()?;
        let n = s.parse::<u16>().ok()?;
        (n.to_string() == s).then_some(n as u32)
    };
    let (a, b, c) = (part()?, part()?, part()?);
    parts.next().is_none().then_some(((a << 16) | b, c << 16))
}
fn parse(bytes: &[u8]) -> Option<Release> {
    let meta: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    if meta["draft"].as_bool()? || meta["prerelease"].as_bool()? {
        return None;
    }
    let tag = meta["tag_name"].as_str()?;
    let number = version(tag)?;
    let asset = meta["assets"]
        .as_array()?
        .iter()
        .find(|v| v["name"] == "GoViet.exe" && v["state"] == "uploaded")?;
    let size = usize::try_from(asset["size"].as_u64()?).ok()?;
    let sha = asset["digest"].as_str()?.strip_prefix("sha256:")?;
    if !(1024..=MAX).contains(&size)
        || sha.len() != 64
        || !sha.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return None;
    }
    Some(Release {
        tag: tag.into(),
        number,
        size,
        sha: sha.to_ascii_lowercase(),
    })
}
const META_LIMIT: usize = 512 * 1024;
pub(super) const CHECK_ARG: &str = "--check-release";

fn metadata() -> Outcome<Vec<u8>> {
    get(
        "api.github.com",
        "/repos/btanh258/GoViet/releases/latest",
        META_LIMIT,
    )
}

// The short-lived process owns WinHTTP, proxy and TLS state. It can only
// query this project's public metadata, never install or download an asset.
pub(super) fn serve_check() -> i32 {
    match metadata() {
        Ok(data) => {
            let mut output = io::stdout().lock();
            i32::from(
                output
                    .write_all(&data)
                    .and_then(|_| output.flush())
                    .is_err(),
            )
        }
        Err(Failure::Status(code)) => code as i32,
        Err(Failure::Invalid) => 2,
        Err(_) => 1,
    }
}

fn checked_reply(code: Option<i32>, data: &[u8]) -> Outcome<Release> {
    match code {
        Some(0) if data.len() <= META_LIMIT => parse(data).ok_or(Failure::Invalid),
        Some(0 | 2) => Err(Failure::Invalid),
        Some(status @ 100..=599) => Err(Failure::Status(status as u32)),
        _ => Err(Failure::Network),
    }
}

fn check_in_child(exe: &Path) -> io::Result<Outcome<Release>> {
    use std::process::{Command, Stdio};
    let mut child = Command::new(exe)
        .arg(CHECK_ARG)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    // Bound the read independently of the helper. Close the pipe before
    // waiting, even when the response exceeds the limit.
    let mut data = Vec::new();
    let read = child
        .stdout
        .take()
        .unwrap()
        .take(META_LIMIT as u64 + 1)
        .read_to_end(&mut data);
    Ok(match (read, child.wait()) {
        (Ok(_), Ok(status)) => checked_reply(status.code(), &data),
        _ => Err(Failure::Network),
    })
}

fn latest() -> Outcome<Release> {
    // Test executables run the Rust harness instead of the application.
    // A machine that disallows child processes can still check in-process.
    if !cfg!(test) {
        if let Ok(result) = std::env::current_exe().and_then(|exe| check_in_child(&exe)) {
            return result;
        }
    }
    checked_reply(Some(0), &metadata()?)
}
fn fetch(release: &Release) -> Outcome<Vec<u8>> {
    let path = format!(
        "/btanh258/GoViet/releases/download/{}/GoViet.exe",
        release.tag
    );
    let bytes = get("github.com", &path, release.size)?;
    verify(&bytes, release)?;
    Ok(bytes)
}
fn verify(bytes: &[u8], r: &Release) -> Outcome<()> {
    if bytes.len() != r.size || format!("{:x}", Sha256::digest(bytes)) != r.sha {
        return Err(Failure::Integrity);
    }
    Ok(())
}
fn stage(current: &Path, release: &Release, bytes: &[u8]) -> Outcome<PathBuf> {
    verify(bytes, release)?;
    let temp = current.with_file_name(format!(
        ".GoViet-{}-{}.tmp",
        release.tag,
        std::process::id()
    ));
    let mut output = fs::File::create_new(&temp).map_err(|_| Failure::Write)?;
    let result = output.write_all(bytes).and_then(|_| output.sync_all());
    drop(output);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
        return Err(Failure::Write);
    }
    if transfer::version(&temp) != Some(release.number)
        || !fs::read(&temp).is_ok_and(|b| verify(&b, release).is_ok())
    {
        let _ = fs::remove_file(&temp);
        return Err(Failure::Integrity);
    }
    Ok(temp)
}
// MoveFileW does not replace an existing destination. Keep the running
// image as a rollback copy. Never terminate a running app or discard a draft.
fn move_new(from: &Path, to: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    let wide_path = |p: &Path| {
        p.as_os_str()
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<_>>()
    };
    unsafe {
        windows_sys::Win32::Storage::FileSystem::MoveFileW(
            wide_path(from).as_ptr(),
            wide_path(to).as_ptr(),
        ) != 0
    }
}
// Only a transient rollback image lives beside the new EXE. The new
// process removes it after the previous process releases its image mapping.
pub(crate) fn rollback_path(current: &Path) -> PathBuf {
    let mut name = current.file_name().unwrap_or_default().to_owned();
    name.push(".goviet-rollback.tmp");
    current.with_file_name(name)
}
fn remove_previous(path: &Path) {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_file() || meta.len() > MAX as u64 {
        return;
    }
    let Some(old) = transfer::version(path) else {
        return;
    };
    if Some(old) >= version(concat!("v", env!("CARGO_PKG_VERSION"))) {
        return;
    }
    for _ in 0..40 {
        if fs::remove_file(path).is_ok() || !path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}
pub unsafe fn cleanup() -> Option<std::thread::JoinHandle<()>> {
    if IsUserAnAdmin() != 0 {
        return None;
    }
    let current = std::env::current_exe().ok()?;
    let old = rollback_path(&current);
    if !old.exists() {
        return None;
    }
    std::thread::Builder::new()
        .name("GoViet Cleanup".into())
        .spawn(move || remove_previous(&old))
        .ok()
}
fn swap(current: &Path, temp: &Path) -> Outcome<PathBuf> {
    let old = rollback_path(current);
    if !move_new(current, &old) {
        return Err(Failure::Write);
    }
    if !move_new(temp, current) {
        if !move_new(&old, current) {
            return Err(Failure::Rollback);
        }
        return Err(Failure::Write);
    }
    Ok(old)
}
enum Progress {
    Checked(Release),
    Downloaded(Release, Vec<u8>),
}
type Job = mpsc::Receiver<Outcome<Progress>>;
thread_local! {
    static JOB: RefCell<Option<Job>>=const{RefCell::new(None)};
    static RETURN_ADMIN: Cell<bool>=const{Cell::new(false)};
    static MANUAL: Cell<bool>=const{Cell::new(false)};
    static PENDING: RefCell<Option<(Release,Vec<u8>)>>=const{RefCell::new(None)};
    static AUTO: Cell<bool>=Cell::new(updates::read(updates::DISABLED)==0);
    static LAST: Cell<u64>=Cell::new(updates::read(updates::LAST));
}
use settings::local as updates;
pub const TIMER: usize = 3002;
const DAY: u64 = 86400;
pub fn enabled() -> bool {
    AUTO.get()
}
pub fn busy() -> bool {
    JOB.with(|j| j.borrow().is_some())
}
pub fn waiting() -> bool {
    PENDING.with(|j| j.borrow().is_some())
}
fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
fn delay(last: u64, now: u64) -> u64 {
    if last == 0 || last > now {
        0
    } else {
        DAY.saturating_sub(now - last)
    }
}
// Consistent across dispatch, file replacement and child acknowledgement.
pub unsafe fn can_switch() -> bool {
    if MANUAL.get() {
        return true;
    }
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    GetLastInputInfo(&mut info) != 0
        && windows_sys::Win32::System::SystemInformation::GetTickCount().wrapping_sub(info.dwTime)
            >= 10_000
}
unsafe fn blocked(h: HWND) -> bool {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    IsWindowEnabled(h) == 0
        || panels::RECORD.get().is_some()
        || (GetGUIThreadInfo(0, &mut info) != 0
            && info.flags & (GUI_INMENUMODE | GUI_INMOVESIZE | GUI_POPUPMENUMODE) != 0)
}
pub unsafe fn schedule(h: HWND) {
    KillTimer(h, TIMER);
    if cfg!(test) {
        return;
    }
    if waiting() {
        SetTimer(h, TIMER, if MANUAL.get() { 250 } else { 2000 }, None);
    } else if enabled() && !busy() {
        SetTimer(
            h,
            TIMER,
            (delay(LAST.get(), now()).max(15) * 1000) as u32,
            None,
        );
    }
}
pub unsafe fn reset(h: HWND) {
    LAST.set(0);
    AUTO.set(true);
    schedule(h);
}
pub unsafe fn toggle(h: HWND) -> Result<(), String> {
    let was_on = enabled();
    if !updates::save(updates::DISABLED, u64::from(was_on)) {
        return Err(ui(
            "Không lưu được chế độ cập nhật.",
            "Could not save the update setting.",
        )
        .into());
    }
    AUTO.set(!was_on);
    if was_on && !MANUAL.get() {
        JOB.with(|j| j.take());
        transfer::auto::cancel_update();
        PENDING.with(|j| j.take());
    }
    schedule(h);
    refresh(h);
    Ok(())
}
fn newer(r: &Release) -> bool {
    Some(r.number) > version(concat!("v", env!("CARGO_PKG_VERSION")))
}
fn download(r: Release) -> Outcome<Progress> {
    let bytes = fetch(&r)?;
    Ok(Progress::Downloaded(r, bytes))
}
pub unsafe fn tick(h: HWND) {
    KillTimer(h, TIMER);
    let explicit = waiting() && MANUAL.get();
    let unavailable = if explicit {
        IsWindowEnabled(h) == 0
    } else {
        blocked(h)
    };
    if unavailable {
        SetTimer(h, TIMER, if explicit { 250 } else { 5000 }, None);
        return;
    }
    if waiting() {
        if explicit && options::pending() {
            options::flush(h);
            if options::pending() {
                // Preserve unfinished rows. Keep the verified download for the next click.
                refresh(h);
                notice(h,ui("Bảng gõ tắt chưa lưu được. Hãy hoàn tất hoặc xóa hàng còn dở rồi bấm Cập nhật ngay. Bản mới đã tải xong.","Text expansions could not be saved. Complete or remove unfinished rows and click Update now. The download is ready."));
                return;
            }
        }
        if !options::pending() && can_switch() && transfer::auto::ready_for_update(h) {
            let (r, bytes) = PENDING.with(|p| p.take()).unwrap();
            transfer::auto::before_update(h);
            match apply_update(h, &r, &bytes) {
                Ok(()) => {
                    DestroyWindow(h);
                    return;
                }
                Err(Failure::Interrupted) => {
                    PENDING.with(|p| p.replace(Some((r, bytes))));
                }
                Err(e) if MANUAL.get() || matches!(e, Failure::Rollback) => report(h, e),
                Err(_) => (),
            }
            refresh(h);
        }
    } else if enabled() && !busy() && delay(LAST.get(), now()) == 0 {
        run(h, false, || latest().map(Progress::Checked));
    }
    schedule(h);
}
unsafe fn run(h: HWND, manual: bool, f: impl FnOnce() -> Outcome<Progress> + Send + 'static) {
    if busy() || waiting() {
        return;
    }
    MANUAL.set(manual);
    let (tx, rx) = mpsc::channel();
    let host = h as usize;
    JOB.with(|j| j.replace(Some(rx)));
    if std::thread::Builder::new()
        .name("GoViet Update".into())
        .spawn(move || {
            if tx.send(f()).is_ok() {
                PostMessageW(host as HWND, READY, 0, 0);
            }
        })
        .is_err()
    {
        JOB.with(|j| j.take());
        if manual {
            report(h, Failure::Network);
        }
    }
    refresh(h);
}
pub unsafe fn check(h: HWND) {
    if waiting() {
        MANUAL.set(true);
        tick(h);
    } else if busy() {
        MANUAL.set(true);
    } else {
        run(h, true, || latest().map(Progress::Checked))
    }
}
unsafe fn report(h: HWND, e: Failure) {
    let msg=match e{
        Failure::Status(code)=>ui_format!("GitHub trả về HTTP {code}. Vui lòng thử lại sau.","GitHub returned HTTP {code}. Please try again later."),
        Failure::Desktop=>ui("Không thể chuyển bước cập nhật sang phiên Windows hiện tại. Hãy kiểm tra Explorer và dùng cùng tài khoản Windows. Bản cũ và bản nháp được giữ nguyên.","Cannot continue the update in your Windows desktop session. Check Explorer and use the same Windows account. Your original app and draft are unchanged.").into(),
        Failure::Network=>ui("Không kết nối được GitHub. Kiểm tra kết nối mạng và thử lại.","Could not reach GitHub. Check your connection and try again.").into(),
        Failure::Invalid|Failure::Integrity=>ui("Không xác minh được phiên bản hoặc SHA-256. Đã hủy cập nhật.","Version or SHA-256 verification failed. Update cancelled.").into(),
        Failure::Write=>ui("Không thể thay tệp. Kiểm tra quyền ghi và tệp tạm .goviet-rollback.tmp. Bản cũ vẫn được giữ.","Could not replace the app. Check directory permissions and the .goviet-rollback.tmp file. Your current version was kept.").into(),
        Failure::Launch|Failure::Interrupted=>ui("Bản mới chưa mở được. Gõ Việt đã khôi phục bản cũ và giữ bản nháp.","Could not start the new version. Your original app and draft have been kept.").into(),
        Failure::Rollback=>ui("Không khôi phục được tên tệp. Hãy đổi đuôi .goviet-rollback.tmp thành .exe trong thư mục ứng dụng để khôi phục.","Could not restore the filename. Rename the .goviet-rollback.tmp file to an EXE to recover it.").into()
    };
    notice(h, &msg);
}
fn launch_verified(h: HWND, current: &Path, release: &Release) -> Outcome<()> {
    use std::os::windows::fs::OpenOptionsExt;
    // Keep the file locked against writes and renames until handoff finishes.
    let file = fs::OpenOptions::new()
        .read(true)
        .share_mode(windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ)
        .open(current)
        .map_err(|_| Failure::Write)?;
    let mut bytes = Vec::with_capacity(release.size);
    (&file)
        .take(release.size as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Failure::Integrity)?;
    verify(&bytes, release)?;
    unsafe {
        if !can_switch() {
            return Err(Failure::Interrupted);
        }
        handoff::launch(h, current, RETURN_ADMIN.get()).map_err(|_| {
            if can_switch() {
                Failure::Launch
            } else {
                Failure::Interrupted
            }
        })
    }
}
fn replace_and_run(
    current: &Path,
    temp: &Path,
    launch: impl FnOnce() -> Outcome<()>,
) -> Outcome<()> {
    let old = swap(current, temp)?;
    if let Err(e) = launch() {
        if !move_new(current, temp) || !move_new(&old, current) {
            return Err(Failure::Rollback);
        }
        return Err(e);
    }
    Ok(())
}
// Only the regular desktop session writes or starts a downloaded image.
// Transport the already downloaded bytes in memory. The receiver looks up
// the official release independently and never trusts a path, URL or digest
// from an IPC peer. No change to the user's saved administrator preference.
pub(super) struct DesktopUpdate {
    manual: bool,
    bytes: Vec<u8>,
}
impl DesktopUpdate {
    pub(super) fn write(stream: &mut impl Write, manual: bool, bytes: &[u8]) -> io::Result<()> {
        if !(1024..=MAX).contains(&bytes.len()) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        stream.write_all(&[u8::from(manual)])?;
        stream.write_all(&(bytes.len() as u32).to_le_bytes())?;
        stream.write_all(bytes)
    }
    pub(super) fn read(stream: &mut impl Read) -> io::Result<Self> {
        let mut header = [0; 5];
        stream.read_exact(&mut header)?;
        let len = u32::from_le_bytes(header[1..].try_into().unwrap()) as usize;
        if header[0] > 1 || !(1024..=MAX).contains(&len) {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let mut bytes = vec![0; len];
        stream.read_exact(&mut bytes)?;
        Ok(Self {
            manual: header[0] != 0,
            bytes,
        })
    }
    fn validated(self, release: Release) -> Outcome<Progress> {
        if !newer(&release) {
            return Err(Failure::Invalid);
        }
        verify(&self.bytes, &release)?;
        Ok(Progress::Downloaded(release, self.bytes))
    }
    pub(super) unsafe fn resume(self, h: HWND) {
        if IsUserAnAdmin() != 0 || (!self.manual && !enabled()) {
            return;
        }
        RETURN_ADMIN.set(true);
        run(h, self.manual, move || self.validated(latest()?));
    }
}
unsafe fn apply_update(h: HWND, release: &Release, bytes: &[u8]) -> Outcome<()> {
    let current = std::env::current_exe().map_err(|_| Failure::Write)?;
    if transfer::version(&current) != version(concat!("v", env!("CARGO_PKG_VERSION")))
        || !newer(release)
    {
        return Err(Failure::Invalid);
    }
    if IsUserAnAdmin() != 0 {
        verify(bytes, release)?;
        return relaunch::desktop_update(h, MANUAL.get(), bytes).map_err(|_| Failure::Desktop);
    }
    let temp = stage(&current, release, bytes)?;
    let result = replace_and_run(&current, &temp, || launch_verified(h, &current, release));
    if result.is_err() {
        let _ = fs::remove_file(temp);
        transfer::auto::warn_if_needed(h);
    }
    result
}
pub unsafe fn complete(h: HWND) {
    let result = JOB.with(|j| {
        let mut job = j.borrow_mut();
        let value = match job.as_ref()?.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(_) => Err(Failure::Network),
        };
        job.take();
        Some(value)
    });
    let Some(result) = result else { return };
    let manual = MANUAL.get();
    if !manual && !enabled() {
        return;
    }
    LAST.set(now());
    updates::save(updates::LAST, LAST.get());
    refresh(h);
    match result {
        Err(e) if manual => report(h, e),
        Err(_) => (),
        Ok(Progress::Checked(r)) => {
            let current = env!("CARGO_PKG_VERSION");
            if !newer(&r) {
                if manual {
                    notice(
                        h,
                        &ui_format!(
                            "Bạn đang dùng Gõ Việt {current}. Chưa có bản mới hơn trên GitHub.",
                            "Gõ Việt {current} is running. No newer release is available on GitHub."
                        ),
                    );
                }
            } else {
                let tag = &r.tag;
                let size = r.size as f64 / 1048576.0;
                let mut message=ui_format!("Tải {tag} từ GitHub ({size:.2} MiB)? Gõ Việt kiểm tra SHA-256, thay EXE và chuyển sang bản mới ngay khi tải xong. Bản nháp được giữ lại.","Download {tag} from GitHub ({size:.2} MiB)? Gõ Việt verifies SHA-256, replaces the EXE and switches as soon as the download is verified. Your draft stays open.");
                if IsUserAnAdmin() != 0 {
                    message.push_str(ui("\n\nWindows sẽ hỏi UAC để trở về quyền quản trị. Chọn Không để dùng bản mới với quyền thường.","\n\nWindows will ask to restore administrator access. Select No to keep using the update with standard privileges."));
                }
                if !manual
                    || popup::confirm(
                        h,
                        ui("Cập nhật Gõ Việt", "Update Gõ Việt"),
                        &message,
                        ui("Tải và cập nhật", "Update now"),
                    )
                {
                    run(h, manual, move || download(r));
                }
            }
        }
        Ok(Progress::Downloaded(r, bytes)) => {
            PENDING.with(|p| p.replace(Some((r, bytes))));
            if manual {
                tick(h);
                return;
            }
            refresh(h);
        }
    }
    schedule(h);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires the local release build, with no instance of that version open"]
    fn release_handoff() {
        unsafe {
            assert!(FindWindowW(RELEASE_CLASS, null()).is_null());
            let h = create();
            let edit = GetDlgItem(h, EDIT);
            let text = wide(&"Ánh sao đêm cho con sáng ✨\r\n".repeat(4000));
            SetWindowTextW(edit, text.as_ptr());
            SendMessageW(edit, EM_SETSEL, 12, 101);
            let dir = std::env::temp_dir().join(format!("GoViet thử {}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("GoViet.exe");
            let bytes = fs::read("target/release/goviet.exe").unwrap();
            let release = Release {
                tag: concat!("v", env!("CARGO_PKG_VERSION")).into(),
                number: version(concat!("v", env!("CARGO_PKG_VERSION"))).unwrap(),
                sha: format!("{:x}", Sha256::digest(&bytes)),
                size: bytes.len(),
            };
            let old = PathBuf::from(
                std::env::var_os("GOVIET_TEST_PREVIOUS").expect("path to a previous Gõ Việt EXE"),
            );
            assert_eq!(
                transfer::version(Path::new("target/release/goviet.exe")),
                Some(release.number)
            );
            let previous = transfer::version(&old).unwrap();
            assert!(previous < release.number);
            // Keep the previous window class present through READY, even on a
            // machine where the old application is not currently running.
            let (line, patch) = previous;
            let prior = if Some(previous) == version("v2.1.7") {
                wide("GoViet.Telex.2.1.6")
            } else {
                wide(&format!(
                    "GoViet.Telex.{}.{}.{}",
                    line >> 16,
                    line & 0xffff,
                    patch >> 16
                ))
            };
            let instance = GetModuleHandleW(null());
            let stub = if FindWindowW(prior.as_ptr(), null()).is_null() {
                let wc = WNDCLASSW {
                    lpfnWndProc: Some(DefWindowProcW),
                    hInstance: instance,
                    lpszClassName: prior.as_ptr(),
                    ..Default::default()
                };
                assert_ne!(RegisterClassW(&wc), 0);
                let window = CreateWindowExW(
                    0,
                    prior.as_ptr(),
                    null(),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    instance,
                    null(),
                );
                assert!(!window.is_null());
                Some(window)
            } else {
                None
            };
            assert!(FindWindowW(RELEASE_CLASS, null()).is_null());
            fs::copy(old, &path).unwrap();
            MANUAL.set(true);
            assert!(can_switch());
            let temp = stage(&path, &release, &bytes).unwrap();
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
            replace_and_run(&path, &temp, || {
                // Simulate the old image staying locked beyond the acknowledgement.
                let lock = fs::OpenOptions::new()
                    .share_mode(FILE_SHARE_READ)
                    .read(true)
                    .open(rollback_path(&path))
                    .unwrap();
                launch_verified(h, &path, &release)?;
                std::thread::sleep(Duration::from_millis(300));
                drop(lock);
                Ok(())
            })
            .unwrap();
            if let Some(window) = stub {
                DestroyWindow(window);
                UnregisterClassW(prior.as_ptr(), instance);
            }
            let new = FindWindowW(RELEASE_CLASS, null());
            assert!(!new.is_null());
            for _ in 0..80 {
                if !rollback_path(&path).exists() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            let hidden = IsWindowVisible(new) == 0;
            let mut pid = 0;
            GetWindowThreadProcessId(new, &mut pid);
            use windows_sys::Win32::System::Threading::*;
            let proc = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                0,
                pid,
            );
            let mut file = vec![0u16; 4096];
            let mut len = file.len() as u32;
            assert_ne!(
                QueryFullProcessImageNameW(proc, 0, file.as_mut_ptr(), &mut len),
                0
            );
            assert_eq!(
                PathBuf::from(String::from_utf16_lossy(&file[..len as usize])),
                path
            );
            PostMessageW(new, WM_SYSCOMMAND, SYSTEM_EXIT, 0);
            assert_eq!(WaitForSingleObject(proc, 4000), WAIT_OBJECT_0);
            CloseHandle(proc);
            DestroyWindow(h);
            assert!(hidden);
            assert_eq!(fs::read(&path).unwrap(), bytes);
            fs::remove_file(path).unwrap();
            fs::remove_dir(dir).unwrap();
        }
    }
    #[test]
    fn cancelling_automatic_update_drops_pending_bytes() {
        unsafe {
            let h = create();
            let next = Release {
                tag: "v9.0.0".into(),
                number: version("v9.0.0").unwrap(),
                size: 1024,
                sha: String::new(),
            };
            let (tx, rx) = mpsc::channel();
            JOB.with(|j| j.replace(Some(rx)));
            tx.send(Ok(Progress::Downloaded(next, vec![0; 1024])))
                .unwrap();
            complete(h);
            assert!(waiting() && !busy());
            assert!(updates::read(updates::LAST) > 0);
            EnableWindow(h, 0);
            assert!(blocked(h));
            EnableWindow(h, 1);
            toggle(h).unwrap();
            assert!(!enabled() && !waiting());
            toggle(h).unwrap();
            assert!(enabled() && !waiting());
            DestroyWindow(h);
        }
    }
    #[test]
    fn manual_download_dispatches_without_idle_timer() {
        unsafe {
            let h = create();
            let next = Release {
                tag: "v9.0.0".into(),
                number: version("v9.0.0").unwrap(),
                size: 1024,
                sha: String::new(),
            };
            let (tx, rx) = mpsc::channel();
            JOB.with(|j| j.replace(Some(rx)));
            MANUAL.set(true);
            // A modal owner must remain alive until its dialog closes.
            EnableWindow(h, 0);
            tx.send(Ok(Progress::Downloaded(next, vec![0; 1024])))
                .unwrap();
            complete(h);
            assert!(waiting() && can_switch());
            // Only the immediate dispatch path arms a retry for a disabled owner.
            assert_ne!(KillTimer(h, TIMER), 0);
            assert_eq!(
                view::caption(options::UPDATE),
                ui("Cập nhật ngay", "Update now")
            );
            EnableWindow(h, 1);
            PENDING.with(|p| p.take());
            DestroyWindow(h);
        }
    }
    #[test]
    fn desktop_updates_are_bounded_and_reverified() {
        let bytes = vec![55; 2_700_000];
        let release = Release {
            tag: "v9.9.9".into(),
            number: version("v9.9.9").unwrap(),
            sha: format!("{:x}", Sha256::digest(&bytes)),
            size: bytes.len(),
        };
        for manual in [true, false] {
            let mut wire = Vec::new();
            DesktopUpdate::write(&mut wire, manual, &bytes).unwrap();
            let job = DesktopUpdate::read(&mut wire.as_slice()).unwrap();
            assert_eq!(job.manual, manual);
            assert!(
                matches!(job.validated(release.clone()),Ok(Progress::Downloaded(_,payload)) if payload==bytes)
            );
            wire[15] ^= 1;
            assert!(matches!(
                DesktopUpdate::read(&mut wire.as_slice())
                    .unwrap()
                    .validated(release.clone()),
                Err(Failure::Integrity)
            ));
            assert!(DesktopUpdate::read(&mut &wire[..32]).is_err());
            wire[0] = 3;
            assert!(DesktopUpdate::read(&mut wire.as_slice()).is_err());
        }
        assert!(DesktopUpdate::read(&mut &[0, 255, 255, 255, 255][..]).is_err());
        let mut old = release;
        old.number = version("v1.5.3").unwrap();
        assert!(matches!(
            (DesktopUpdate {
                manual: true,
                bytes
            })
            .validated(old),
            Err(Failure::Invalid)
        ));
    }
    #[test]
    fn daily_interval() {
        assert_eq!(delay(0, 42), 0);
        assert_eq!(delay(300, 200), 0);
        assert_eq!(delay(100, 101), DAY - 1);
        assert_eq!(delay(100, 100 + DAY), 0);
    }
    #[test]
    fn release_check_rejects_untrusted_or_partial_replies() {
        let data = serde_json::to_vec(&serde_json::json!({
            "draft":false, "prerelease":false, "tag_name":"v2.1.6",
            "assets":[{"name":"GoViet.exe","state":"uploaded","size":4096,
            "digest":format!("sha256:{}", "a".repeat(64))}]
        }))
        .unwrap();
        assert_eq!(checked_reply(Some(0), &data).unwrap().tag, "v2.1.6");
        assert!(matches!(
            checked_reply(Some(403), &data),
            Err(Failure::Status(403))
        ));
        for code in [None, Some(1), Some(2), Some(-1)] {
            assert!(checked_reply(code, &data).is_err());
        }
        assert!(checked_reply(Some(0), &data[1..]).is_err());
        let mut large = data;
        large.resize(META_LIMIT + 1, b' ');
        assert!(checked_reply(Some(0), &large).is_err());
    }

    #[test]
    fn validate_release() {
        for bad in [
            "1.5.0",
            "v1.0.0-rc",
            "v1.0.0/..",
            "v1.0",
            "v1.0.1.0",
            "v001.0.0",
            "v1.65536.1",
        ] {
            assert!(version(bad).is_none());
        }
        let bytes = fs::read(std::env::current_exe().unwrap()).unwrap();
        let sha = format!("sha256:{:x}", Sha256::digest(&bytes));
        let mut meta = serde_json::json!({"tag_name":concat!("v",env!("CARGO_PKG_VERSION")),"prerelease":false,"draft":false,"assets":[{"name":"GoViet.exe","size":bytes.len(),"state":"uploaded","digest":sha}]});
        let r = parse(meta.to_string().as_bytes()).unwrap();
        assert!(verify(&bytes, &r).is_ok());
        let mut corrupt = bytes.clone();
        corrupt[2] ^= 1;
        assert!(verify(&corrupt, &r).is_err());
        meta["prerelease"] = true.into();
        assert!(parse(meta.to_string().as_bytes()).is_none());
        meta["prerelease"] = false.into();
        meta["assets"][0]["digest"] = "".into();
        assert!(parse(meta.to_string().as_bytes()).is_none());
        let dir = std::env::temp_dir().join(format!(
            "goviet-check-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let current = dir.join("test.exe");
        fs::write(&current, b"old").unwrap();
        assert!(swap(&current, &dir.join("missing")).is_err());
        assert_eq!(fs::read(&current).unwrap(), b"old");
        let temp = stage(&current, &r, &bytes).unwrap();
        assert!(matches!(
            replace_and_run(&current, &temp, || Err(Failure::Launch)),
            Err(Failure::Launch)
        ));
        assert_eq!(fs::read(&current).unwrap(), b"old");
        let old = swap(&current, &temp).unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"old");
        assert_eq!(fs::read(&current).unwrap(), bytes);
        assert!(swap(&current, &old).is_err());
        fs::remove_file(old).unwrap();
        fs::remove_file(current).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    #[ignore = "requires the public GitHub release"]
    fn published() {
        let r = latest().unwrap();
        assert_eq!(r.tag, concat!("v", env!("CARGO_PKG_VERSION")));
        let bytes = fetch(&r).unwrap();
        assert_eq!(bytes, fs::read("dist/GoViet.exe").unwrap());
    }
}
