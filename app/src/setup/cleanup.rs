//! Never queue a live DLL name for deletion. A reinstall before the reboot
//! must not put a new DLL in the path Windows is going to remove.
use super::*;
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, FILE_ATTRIBUTE_REPARSE_POINT, MOVEFILE_DELAY_UNTIL_REBOOT,
};

pub(super) const RESTART: u32 = 106;
pub(super) const QUEUE_FAILED: u32 = 107;

pub(super) fn staged(path: &Path) -> PathBuf {
    path.with_extension("dll.pending-delete")
}

// A previous upgrade may still be mapped while another update arrives.
// Only these fixed, non-live names can ever be queued for deletion.
pub(super) fn backups(live: &Path) -> [PathBuf; 4] {
    [
        staged(live),
        live.with_extension("dll.pending-delete-2"),
        live.with_extension("dll.pending-delete-3"),
        live.with_extension("dll.pending-delete-4"),
    ]
}

fn absent(path: &Path) -> bool {
    matches!(fs::symlink_metadata(path), Err(e) if e.kind() == io::ErrorKind::NotFound)
}

pub(super) fn clear(home: &Path) -> bool {
    PACKAGES.iter().all(|(_, name, _, _)| {
        let path = home.join(name);
        absent(&path)
            && backups(&path).iter().all(|p| absent(p))
            && absent(&upgrade::incoming(&path))
    })
}

pub(super) fn verified(path: &Path, system: u32, expected: &[u8; 32]) -> Result<Option<bool>, u32> {
    let meta = match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(IN_USE),
        Ok(m) => m,
    };
    if !meta.is_file()
        || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || meta.len() > 4 * 1024 * 1024
    {
        return Err(UNVERIFIED);
    }
    let bytes = fs::read(path).map_err(|_| IN_USE)?;
    let current = Sha256::digest(&bytes)[..] == expected[..];
    if !current && !previous_package(system, &bytes) {
        return Err(UNVERIFIED);
    }
    Ok(Some(current))
}

pub(super) fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

// Entries are source/destination pairs. An empty destination means delete.
// Repeated clicks on Clean up should not append the same request again.
fn contains_delete(data: &[u16], path: &Path) -> bool {
    let needle = format!(r"\??\{}", path.display());
    let mut fields = data.split(|&u| u == 0);
    while let (Some(from), Some(to)) = (fields.next(), fields.next()) {
        // Windows 11 can prefix a queued operation with *1.
        let from = String::from_utf16_lossy(from);
        if to.is_empty()
            && from
                .strip_prefix("*1")
                .unwrap_or(&from)
                .eq_ignore_ascii_case(&needle)
        {
            return true;
        }
    }
    false
}

fn queued(path: &Path) -> bool {
    use windows_sys::Win32::System::Registry::*;
    let mut data = vec![0u16; 32768];
    let mut size = (data.len() * 2) as u32;
    let rc = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!("SYSTEM\\CurrentControlSet\\Control\\Session Manager"),
            w!("PendingFileRenameOperations"),
            RRF_RT_REG_MULTI_SZ,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut size,
        )
    };
    rc == ERROR_SUCCESS && contains_delete(&data[..size as usize / 2], path)
}

pub(super) fn waiting(home: &Path) -> bool {
    let mut found = false;
    for (_, name, _, _) in PACKAGES {
        let live = home.join(name);
        if !absent(&live) || !absent(&upgrade::incoming(&live)) {
            return false;
        }
        for pending in backups(&live) {
            if absent(&pending) {
                continue;
            }
            if !queued(&pending) {
                return false;
            }
            found = true;
        }
    }
    found
}

pub(super) fn schedule(path: &Path) -> bool {
    if !PACKAGES.iter().any(|(_, name, _, _)| {
        backups(Path::new(name))
            .iter()
            .any(|p| p.file_name() == path.file_name())
    }) {
        return false;
    }
    queue_delete(path)
}

fn queue_delete(path: &Path) -> bool {
    queued(path)
        || unsafe {
            MoveFileExW(
                wide_path(path).as_ptr(),
                null(),
                MOVEFILE_DELAY_UNTIL_REBOOT,
            ) != 0
        }
}

// Windows processes queued operations in order. Queue this exact directory
// last and only when all remaining entries are verified staged files. Windows
// never removes a nonempty directory, including a later installation.
pub(super) fn finish_folder(home: &Path, result: Result<(), u32>) -> Result<(), u32> {
    if result.is_ok() {
        let _ = fs::remove_dir(home);
    } else if result == Err(RESTART)
        && waiting(home)
        && program_folder().is_ok_and(|fixed| fixed == home)
        && fs::read_dir(home).is_ok_and(|mut files| {
            files.all(|entry| {
                entry.is_ok_and(|e| {
                    PACKAGES
                        .iter()
                        .any(|(_, name, _, _)| backups(&home.join(name)).contains(&e.path()))
                })
            })
        })
    {
        let _ = queue_delete(home);
    }
    result
}

fn remove_now(path: &Path) -> bool {
    for attempt in 0..3 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        let _ = fs::remove_file(path);
        if absent(path) {
            return true;
        }
    }
    false
}

pub(super) fn retire(
    path: &Path,
    pending: bool,
    schedule: &impl Fn(&Path) -> bool,
) -> Result<(), u32> {
    if remove_now(path) {
        return Ok(());
    }
    let renamed;
    let target = if pending {
        path
    } else {
        renamed = backups(path)
            .into_iter()
            .find(|p| absent(p))
            .ok_or(REMNANTS)?;
        // No replacement, no copy and no cross-volume fallback.
        if unsafe { MoveFileExW(wide_path(path).as_ptr(), wide_path(&renamed).as_ptr(), 0) } == 0 {
            return Err(REMNANTS);
        }
        if remove_now(&renamed) {
            return Ok(());
        }
        &renamed
    };
    if schedule(target) {
        Err(RESTART)
    } else {
        Err(QUEUE_FAILED)
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Action {
    Install,
    Check,
    Remove,
}

pub(super) fn process(
    home: &Path,
    action: Action,
    unregistered: bool,
    schedule: impl Fn(&Path) -> bool,
) -> Result<(), u32> {
    if action != Action::Check && !unregistered {
        return Err(REGISTERED);
    }
    // Validate both architectures and any staged files before the first change.
    let mut targets = Vec::new();
    for (system, name, _, expected) in PACKAGES {
        let live = home.join(name);
        for (path, pending) in std::iter::once((upgrade::incoming(&live), true))
            .chain(backups(&live).into_iter().map(|p| (p, true)))
            .chain([(live, false)])
        {
            if let Some(current) = verified(&path, system, expected)? {
                if action == Action::Remove || (action == Action::Install && (pending || !current))
                {
                    targets.push((path, pending));
                }
            }
        }
    }
    let mut result = Ok(());
    for (path, pending) in targets {
        if let Err(code) = retire(&path, pending, &schedule) {
            // Finish both architectures in this pass even when preparing to
            // install. A file that could not be staged outranks a queued one.
            let code = if action == Action::Install && code == REMNANTS {
                IN_USE
            } else {
                code
            };
            if result.is_ok()
                || result == Err(RESTART)
                || (result == Err(QUEUE_FAILED) && code != RESTART)
            {
                result = Err(code);
            }
        }
    }
    if action == Action::Remove && result.is_ok() && !clear(home) {
        return Err(REMNANTS);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguish_queued_deletes_from_renames() {
        let live = Path::new(r"C:\Program Files\GoViet\GoViet64.dll");
        let target = staged(live);
        assert!(!schedule(live));
        let queue: Vec<u16> = format!(
            "\\??\\{}\0\\??\\{}\0\\??\\{}\0\0\0",
            live.display(),
            target.display(),
            target.display()
        )
        .encode_utf16()
        .collect();
        let win11: Vec<u16> = format!("*1\\??\\{}\0\0\0", target.display())
            .encode_utf16()
            .collect();
        assert!(contains_delete(&win11, &target));
        assert!(!contains_delete(&queue, live));
        assert!(contains_delete(&queue, &target));
        assert!(!contains_delete(&queue[..queue.len() / 2], &target));
    }

    #[test]
    #[ignore = "read-only check on a machine with both old DLLs queued"]
    fn pending_removal_visible() {
        let home = program_folder().unwrap();
        assert!(no_server() && !clear(&home) && waiting(&home));
        for (_, name, _, _) in PACKAGES {
            assert!(queued(&staged(&home.join(name))));
        }
    }

    #[test]
    fn refuses_unknown_staged_files_and_registered_dlls() {
        let home = std::env::temp_dir().join(format!("goviet-staged-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let (_, name, packed, expected) = PACKAGES[0];
        let live = home.join(name);
        let unknown = staged(&home.join(PACKAGES[1].1));
        let other = home.join("notes.txt");
        fs::write(&other, b"preserve").unwrap();
        fs::write(&live, unpack(packed, expected).unwrap()).unwrap();
        fs::write(&unknown, b"unknown").unwrap();
        let never = |_: &Path| panic!("unexpected scheduling");
        assert_eq!(
            process(&home, Action::Remove, false, never),
            Err(REGISTERED)
        );
        assert_eq!(process(&home, Action::Remove, true, never), Err(UNVERIFIED));
        assert_eq!(
            process(&home, Action::Install, true, never),
            Err(UNVERIFIED)
        );
        assert!(live.is_file());
        assert_eq!(fs::read(&unknown).unwrap(), b"unknown");
        fs::remove_file(unknown).unwrap();
        process(&home, Action::Remove, true, never).unwrap();
        process(&home, Action::Remove, true, never).unwrap();
        assert!(clear(&home));
        assert_eq!(fs::read(&other).unwrap(), b"preserve");
        fs::remove_file(other).unwrap();
        fs::remove_dir(home).unwrap();
    }

    #[test]
    fn install_preflight_retires_both_slots_before_waiting() {
        let home = std::env::temp_dir().join(format!("goviet-two-pending-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let paths = PACKAGES.map(|(_, name, packed, expected)| {
            let file = staged(&home.join(name));
            fs::write(&file, unpack(packed, expected).unwrap()).unwrap();
            file
        });
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
        let locks = paths.each_ref().map(|file| {
            fs::OpenOptions::new()
                .read(true)
                .share_mode(FILE_SHARE_READ)
                .open(file)
                .unwrap()
        });
        let seen = RefCell::new(Vec::new());
        let outcome = process(&home, Action::Install, true, |p| {
            seen.borrow_mut().push(p.to_owned());
            p == paths[0]
        });
        assert_eq!(outcome, Err(QUEUE_FAILED));
        assert_eq!(*seen.borrow(), paths);
        drop(locks);
        process(&home, Action::Install, true, |_| panic!()).unwrap();
        assert!(clear(&home));
        fs::remove_dir(home).unwrap();
    }
    #[test]
    fn mapped_dll_waits_for_restart_and_only_queues_staged_name() {
        let home = std::env::temp_dir().join(format!("goviet-mapped-{}", std::process::id()));
        fs::create_dir(&home).unwrap();
        let (_, name, packed, expected) = PACKAGES[1];
        let live = home.join(name);
        let pending = staged(&live);
        fs::write(&live, unpack(packed, expected).unwrap()).unwrap();
        // Map our verified local x64 image without executing the DLL or registering it.
        let module = unsafe {
            LoadLibraryExW(
                wide_path(&live).as_ptr(),
                null_mut(),
                DONT_RESOLVE_DLL_REFERENCES,
            )
        };
        assert!(!module.is_null());
        let result = process(&home, Action::Remove, true, |p| {
            assert_eq!(p, pending);
            false
        });
        let retry = process(&home, Action::Remove, true, |p| {
            assert_eq!(p, pending);
            true
        });
        let install = process(&home, Action::Install, true, |p| {
            assert_eq!(p, pending);
            true
        });
        unsafe {
            FreeLibrary(module);
        }
        assert_eq!(result, Err(QUEUE_FAILED));
        assert_eq!(retry, Err(RESTART));
        assert_eq!(install, Err(RESTART));
        assert!(!clear(&home));
        assert!(absent(&live));
        assert!(pending.is_file());
        process(&home, Action::Remove, true, |_| panic!("no longer mapped")).unwrap();
        assert!(clear(&home));
        fs::remove_dir(home).unwrap();
    }
}
