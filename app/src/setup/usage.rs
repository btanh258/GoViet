//! Ask Windows who holds our verified files. No process shutdown, code injection,
//! forced unload or periodic enumeration on the input path.
use super::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::mpsc,
};
use windows_sys::Win32::System::RestartManager::*;

pub(crate) const READY: u32 = WM_APP + 79;

struct Session(u32);
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            RmEndSession(self.0);
        }
    }
}

fn app_name(p: &RM_PROCESS_INFO) -> String {
    let pid = p.Process.dwProcessId;
    // Restart Manager may supply a window title. Use just the executable
    // basename instead so no document names enter the report.
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !h.is_null() {
            let mut path = [0u16; 1024];
            let mut n = path.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, path.as_mut_ptr(), &mut n);
            CloseHandle(h);
            if ok != 0 {
                let path = String::from_utf16_lossy(&path[..n as usize]);
                if let Some(name) = Path::new(&path).file_stem() {
                    let name = name.to_string_lossy();
                    return match name.as_ref() {
                        "SearchHost" | "SearchApp" => "Windows Search".into(),
                        "explorer" => "Windows Explorer".into(),
                        _ => name.chars().filter(|c| !c.is_control()).take(40).collect(),
                    };
                }
            }
        }
    }
    format!("PID {pid}")
}

fn holders(files: &[PathBuf]) -> Result<BTreeSet<String>, ()> {
    let paths: Vec<_> = files.iter().map(|p| cleanup::wide_path(p)).collect();
    let ptrs: Vec<_> = paths.iter().map(|p| p.as_ptr()).collect();
    unsafe {
        let mut session_id = 0;
        if windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId(
            GetCurrentProcessId(),
            &mut session_id,
        ) == 0
        {
            return Err(());
        }
        let mut id = 0;
        let mut key = [0; 33];
        if RmStartSession(&mut id, 0, key.as_mut_ptr()) != ERROR_SUCCESS {
            return Err(());
        }
        let session = Session(id);
        if RmRegisterResources(
            session.0,
            ptrs.len() as u32,
            ptrs.as_ptr(),
            0,
            null(),
            0,
            null(),
        ) != ERROR_SUCCESS
        {
            return Err(());
        }
        let mut entries = vec![RM_PROCESS_INFO::default(); 32];
        for _ in 0..4 {
            let mut n = entries.len() as u32;
            let (mut needed, mut reasons) = (0, 0);
            match RmGetList(
                session.0,
                &mut needed,
                &mut n,
                entries.as_mut_ptr(),
                &mut reasons,
            ) {
                ERROR_SUCCESS if n as usize <= entries.len() => {
                    return Ok(entries[..n as usize]
                        .iter()
                        .filter(|p| p.TSSessionId == session_id)
                        .map(app_name)
                        .collect())
                }
                ERROR_MORE_DATA if needed as usize > entries.len() && needed <= 4096 => {
                    entries.resize(needed as usize, RM_PROCESS_INFO::default())
                }
                _ => return Err(()),
            }
        }
        Err(())
    }
}

#[derive(Clone, Copy)]
enum Health {
    Mismatch,
    Old,
    Incomplete,
    Pending,
}
impl Health {
    fn hint(self) -> &'static str {
        match self {
            Health::Mismatch => ui(
                "Chưa xác nhận được phiên bản DLL. Vào Dữ liệu và phiên bản → Cập nhật.",
                "IME version not verified. Go to Data and updates → Update.",
            ),
            Health::Old => ui(
                "Còn ứng dụng giữ DLL cũ. Vào Dữ liệu và phiên bản → Kiểm tra DLL.",
                "Some apps still hold old DLLs. Go to Data and updates → Check DLLs.",
            ),
            Health::Incomplete => ui(
                "Chưa kiểm tra được hết ứng dụng. Bấm Kiểm tra DLL để thử lại.",
                "Could not check all apps. Select Check DLLs to retry.",
            ),
            Health::Pending => ui(
                "Không thấy ứng dụng giữ DLL cũ. Có tệp chờ dọn khi khởi động lại.",
                "No old DLL users found in this session. File cleanup is pending.",
            ),
        }
    }
}
#[derive(Default, Debug)]
struct Report {
    disk: [String; 2],
    current: bool,
    incomplete: bool,
    pending: bool,
    // Same app may hold more than one version in different processes.
    apps: BTreeSet<(bool, String, String)>,
}
impl Report {
    fn old(&self) -> bool {
        self.apps.iter().any(|(current, _, _)| !current)
    }
    fn health(&self) -> Option<Health> {
        if !self.current {
            Some(Health::Mismatch)
        } else if self.old() {
            Some(Health::Old)
        } else if self.incomplete {
            Some(Health::Incomplete)
        } else if self.pending {
            Some(Health::Pending)
        } else {
            None
        }
    }
    fn hint(&self) -> &'static str {
        self.health().map(Health::hint).unwrap_or_else(|| {
            ui(
                "Hai DLL khớp phiên bản Gõ Việt.",
                "Both DLLs match your Gõ Việt version.",
            )
        })
    }
    fn advice(&self) -> &'static str {
        if !self.current {
            return ui(
                "Chưa xác nhận được cả hai DLL khớp với Gõ Việt. Bấm Cập nhật rồi kiểm tra lại.",
                "Registration or file verification failed. Select Update and check again.",
            );
        }
        if self.old() {
            ui("Lưu công việc rồi mở lại ứng dụng giữ DLL cũ. Với ứng dụng nền, bạn có thể đăng xuất rồi đăng nhập lại.",
               "Save your work and reopen apps holding old DLLs. For background apps, sign out and back in.")
        } else {
            self.hint()
        }
    }
    fn into_list(self) -> popup::DllList {
        let advice = self.advice();
        popup::DllList {
            disk: self.disk,
            advice,
            incomplete: self.incomplete,
            apps: self.apps.into_iter().collect(),
        }
    }
}
fn scan() -> Report {
    let mut report = Report {
        current: unsafe { keyboard::inspect_registered() } == Ok(true),
        disk: ["?".into(), "?".into()],
        ..Default::default()
    };
    let Ok(home) = program_folder() else {
        report.incomplete = true;
        return report;
    };
    let mut groups: BTreeMap<(bool, String), Vec<PathBuf>> = BTreeMap::new();
    for (i, (system, name, _, expected)) in PACKAGES.into_iter().enumerate() {
        let live = home.join(name);
        for path in std::iter::once(live.clone()).chain(cleanup::backups(&live)) {
            let current = match cleanup::verified(&path, system, expected) {
                Ok(Some(current)) => current,
                Ok(None) if path != live => continue,
                _ => {
                    report.incomplete = true;
                    continue;
                }
            };
            // Version APIs may resolve a module that was loaded before replacement.
            // An exact match to the embedded DLL identifies this build directly.
            let version = if current {
                Some(env!("CARGO_PKG_VERSION").to_owned())
            } else {
                transfer::ime_version(&path)
            };
            let Some(version) = version else {
                report.incomplete = true;
                continue;
            };
            if path == live {
                report.disk[i] = version.clone();
                report.current &= current;
            } else {
                report.pending = true;
            }
            groups.entry((current, version)).or_default().push(path);
        }
    }
    for ((current, version), paths) in groups {
        match holders(&paths) {
            Ok(names) => report
                .apps
                .extend(names.into_iter().map(|n| (current, version.clone(), n))),
            Err(()) => report.incomplete = true,
        }
    }
    report
}

struct Job {
    rx: mpsc::Receiver<Report>,
    manual: bool,
    notify: bool,
}
thread_local! {
    static JOB:RefCell<Option<Job>>=const{RefCell::new(None)};
    static LAST:Cell<Option<Health>>=const{Cell::new(None)};
}
pub(crate) fn clear() {
    JOB.take();
    LAST.set(None);
}
pub(crate) fn hint() -> Option<&'static str> {
    LAST.get().map(|health| health.hint())
}
pub(crate) fn running() -> bool {
    JOB.with_borrow(Option::is_some)
}

pub(crate) unsafe fn request(h: HWND, manual: bool, notify: bool) {
    if cfg!(test) || h.is_null() || !installed() || busy() {
        return;
    }
    if JOB.with_borrow_mut(|job| {
        if let Some(job) = job {
            job.manual |= manual;
            job.notify |= notify;
            true
        } else {
            false
        }
    }) {
        return;
    }
    let (tx, rx) = mpsc::channel();
    let hwnd = h as usize;
    JOB.replace(Some(Job { rx, manual, notify }));
    if std::thread::Builder::new()
        .spawn(move || {
            let report = scan();
            if tx.send(report).is_ok() {
                PostMessageW(hwnd as HWND, READY, 0, 0);
            }
        })
        .is_err()
    {
        JOB.take();
        if manual {
            notice(
                h,
                ui(
                    "Không thể bắt đầu kiểm tra DLL.",
                    "Could not start the DLL check.",
                ),
            )
        }
    }
    refresh(h);
}

unsafe fn balloon(h: HWND, text: &str) {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_INFO,
        dwInfoFlags: NIIF_INFO,
        ..Default::default()
    };
    let title = wide("Gõ Việt");
    data.szInfoTitle[..title.len()].copy_from_slice(&title);
    for (to, from) in data.szInfo.iter_mut().take(255).zip(text.encode_utf16()) {
        *to = from;
    }
    Shell_NotifyIconW(NIM_MODIFY, &data);
}

pub(crate) unsafe fn ready(h: HWND) {
    let Some(job) = JOB.take() else { return };
    let report = match job.rx.try_recv() {
        Ok(r) => r,
        Err(mpsc::TryRecvError::Empty) => {
            JOB.replace(Some(job));
            return;
        }
        Err(_) => {
            refresh(h);
            return;
        }
    };
    if !installed() || busy() {
        refresh(h);
        return;
    }
    keyboard::invalidate();
    let manual = job.manual && IsWindowEnabled(h) != 0 && IsWindowVisible(h) != 0;
    if job.notify && !manual && report.health().is_some() {
        balloon(h, report.hint());
    }
    // Keep only the summary flags once the modal closes.
    LAST.set(report.health());
    refresh(h);
    if manual {
        popup::dlls(h, report.into_list());
    }
}

// Standalone RunOnce path when normal tray startup is disabled.
pub(super) unsafe fn login() {
    if !installed() {
        return;
    }
    let owner = FindWindowW(CLASS, null());
    if !owner.is_null() {
        PostMessageW(owner, followup::REFRESH, 0, 0);
        return;
    }
    let report = scan();
    if !report.current || report.old() || report.incomplete {
        notice(null_mut(), report.hint());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "read-only Windows Restart Manager check on a machine with an installed IME"]
    fn local_versions() {
        let report = scan();
        eprintln!(
            "disk={:?}, groups={}, old={}, incomplete={}",
            report.disk,
            report.apps.len(),
            report.old(),
            report.incomplete
        );
        assert!(!report.incomplete);
        assert!(!report.disk.contains(&"?".into()));
        for (_, version, name) in report.apps {
            assert!(!name.is_empty());
            assert!(!name.contains(['/', '\\']));
            assert_eq!(version.split('.').count(), 3);
        }
    }
    #[test]
    fn split_versions_and_partial_results() {
        let mut r = Report {
            current: true,
            disk: ["1.7.9".into(), "1.7.9".into()],
            ..Default::default()
        };
        let ok = r.hint();
        for i in 0..24 {
            r.apps.insert((true, "1.7.9".into(), format!("New{i}")));
        }
        assert!(!r.old());
        r.apps.insert((false, "1.7.3".into(), "SearchHost".into()));
        assert_ne!(r.hint(), ok);
        let apps = std::mem::take(&mut r.apps);
        let list = Report {
            apps,
            ..Default::default()
        }
        .into_list();
        assert_eq!(list.apps.len(), 25);
        assert_eq!(list.apps[0].2, "SearchHost");
        assert!(list.apps[1..].iter().all(|row| row.0));
        r.apps.clear();
        r.incomplete = true;
        assert_ne!(r.hint(), ok);
        r.current = false;
        assert!(r.advice().contains("DLL") || r.advice().contains("file"));
    }
}
