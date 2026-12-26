//! Check public GitHub Releases on request. Workers never access the editor,
//! the user's preferences, clipboard, GitHub login or a URL supplied by a release.
use super::*;
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    fs,
    io::Write,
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
fn latest() -> Outcome<Release> {
    parse(&get(
        "api.github.com",
        "/repos/btanh258/GoViet/releases/latest",
        512 * 1024,
    )?)
    .ok_or(Failure::Invalid)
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
fn swap(current: &Path, temp: &Path) -> Outcome<PathBuf> {
    let old = current.with_file_name(format!("GoViet-{}-previous.exe", env!("CARGO_PKG_VERSION")));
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
thread_local! {static JOB:RefCell<Option<mpsc::Receiver<Outcome<Progress>>>>=const{RefCell::new(None)};}
pub fn busy() -> bool {
    JOB.with(|j| j.borrow().is_some())
}
unsafe fn run(h: HWND, f: impl FnOnce() -> Outcome<Progress> + Send + 'static) {
    if busy() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let host = h as usize;
    JOB.with(|j| j.replace(Some(rx)));
    if std::thread::Builder::new()
        .name("GoViet Update".into())
        .spawn(move || {
            let _ = tx.send(f());
            PostMessageW(host as HWND, READY, 0, 0);
        })
        .is_err()
    {
        JOB.with(|j| j.take());
        report(h, Failure::Network);
    }
    refresh(h);
}
pub unsafe fn check(h: HWND) {
    run(h, || latest().map(Progress::Checked))
}
unsafe fn report(h: HWND, e: Failure) {
    let msg=match e{
        Failure::Status(code)=>ui_format!("GitHub trả về HTTP {code}. Thử lại sau hoặc dùng Cập nhật từ tệp.","GitHub returned HTTP {code}. Try later or use Update from file."),
        Failure::Network=>ui("Không kết nối được GitHub. Kiểm tra mạng hoặc dùng Cập nhật từ tệp.","Could not reach GitHub. Check your connection or use Update from file.").into(),
        Failure::Invalid|Failure::Integrity=>ui("Không xác minh được phiên bản hoặc SHA-256. Đã hủy cập nhật.","Version or SHA-256 verification failed. Update cancelled.").into(),
        Failure::Write=>ui("Không thể thay tệp. Kiểm tra quyền ghi và xem thư mục có bản sao -previous.exe cùng phiên bản hay không. Bản cũ vẫn được giữ.","Could not replace the app. Check folder permissions and whether a -previous.exe backup already exists. Your current version was kept.").into(),
        Failure::Rollback=>ui("Không khôi phục được tên tệp. Hãy mở bản -previous.exe trong thư mục ứng dụng.","Could not restore the filename. Open the -previous.exe copy in the app folder.").into()
    };
    notice(h, &msg);
}
unsafe fn install(release: &Release, bytes: &[u8]) -> Outcome<PathBuf> {
    let current = std::env::current_exe().map_err(|_| Failure::Write)?;
    if transfer::version(&current) != version(concat!("v", env!("CARGO_PKG_VERSION")))
        || release.number <= transfer::version(&current).ok_or(Failure::Invalid)?
    {
        return Err(Failure::Invalid);
    }
    let temp = stage(&current, release, bytes)?;
    let result = swap(&current, &temp);
    if result.is_err() {
        let _ = fs::remove_file(temp);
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
    refresh(h);
    match result {
        Err(e) => report(h, e),
        Ok(Progress::Checked(r)) => {
            let current = env!("CARGO_PKG_VERSION");
            if Some(r.number) <= version(&format!("v{current}")) {
                notice(
                    h,
                    &ui_format!(
                        "Gõ Việt {current} đang là bản mới nhất trên GitHub.",
                        "Gõ Việt {current} is up to date on GitHub."
                    ),
                );
                return;
            }
            let tag = &r.tag;
            let size = r.size as f64 / 1048576.0;
            let message=ui_format!("Có {tag} trên GitHub ({size:.2} MiB). Tải và thay tệp chạy của bản {current}? Gõ Việt kiểm tra SHA-256, giữ bản cũ cạnh tệp mới và không đóng bản nháp. Khởi động lại để dùng bản mới.","GitHub has {tag} ({size:.2} MiB). Download it and replace version {current}? Gõ Việt verifies SHA-256 and keeps a copy of this version. Your draft stays open. Restart to use the update.");
            if popup::confirm(
                h,
                ui("Cập nhật Gõ Việt", "Update Gõ Việt"),
                &message,
                ui("Tải và cập nhật", "Update now"),
            ) {
                run(h, move || {
                    let bytes = fetch(&r)?;
                    Ok(Progress::Downloaded(r, bytes))
                });
            }
        }
        Ok(Progress::Downloaded(r, bytes)) => match install(&r, &bytes) {
            Ok(old) => {
                let name = old.file_name().unwrap_or_default().to_string_lossy();
                let tag = &r.tag;
                let mut msg=ui_format!("Đã cập nhật lên {tag}. Lưu bản nháp, thoát từ khay rồi mở lại ứng dụng. Bản cũ là {name}.","Updated to {tag}. Save your draft, exit from the tray and reopen the app. The previous version is {name}.");
                if INSTALLED.get() {
                    msg.push_str(ui("\n\nBộ gõ Windows vẫn dùng bản cũ. Chuyển sang ENG, gỡ bằng bản cũ rồi cài bằng bản mới.","\n\nThe Windows input method is unchanged. Switch to ENG, uninstall with the previous version and reinstall with the new app."));
                }
                notice(h, &msg)
            }
            Err(e) => report(h, e),
        },
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
        assert_eq!(bytes, fs::read("../dist/GoViet.exe").unwrap());
    }
}
