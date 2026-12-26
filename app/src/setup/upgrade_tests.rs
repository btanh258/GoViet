use super::*;
use std::os::windows::fs::OpenOptionsExt;
use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;

#[test]
fn report_completed_or_deferred_upgrade_without_blocking() {
    MOCK_INSTALLED.set(true);
    for code in [0, RESTART, OLD_LOCKED, IN_USE] {
        unsafe {
            complete(null_mut(), code, true);
        }
        assert_eq!(STATUS.get(), Some(code));
        assert!(status().is_some());
        followup::clear_upgrade();
    }
    MOCK_INSTALLED.set(false);
    reset_status();
}
#[test]
fn reject_unknown_files_before_any_change() {
    let dir = std::env::temp_dir().join(format!("goviet-untrusted-pair-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for (_, name, compressed, expected) in PACKAGES {
        fs::write(dir.join(name), unpack(compressed, expected).unwrap()).unwrap();
    }
    let a = dir.join(PACKAGES[0].1);
    let b = dir.join(PACKAGES[1].1);
    let no_queue = |_: &Path| panic!("unexpected queue operation");
    assert_eq!(replace_pair(&dir, no_queue), Ok(()));
    fs::write(incoming(&a), b"unknown").unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(UNVERIFIED));
    assert_eq!(fs::read(incoming(&a)).unwrap(), b"unknown");
    fs::remove_file(incoming(&a)).unwrap();
    fs::remove_file(&b).unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(UNVERIFIED));
    assert!(!b.exists());
    fs::write(&b, b"unknown").unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(UNVERIFIED));
    assert_eq!(fs::read(&b).unwrap(), b"unknown");
    fs::remove_file(b).unwrap();
    fs::remove_file(a).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
#[ignore = "read-only COM and file validation on a machine with an official IME"]
fn registered_pair() {
    assert!(!no_server());
    assert!(unsafe { keyboard::installed_files(true) });
}

#[test]
#[ignore = "requires previously verified official DLLs, operates on temporary copies only"]
fn upgrade_previous_pair() {
    let source = PathBuf::from(std::env::var_os("GOVIET_PREVIOUS_DLLS").unwrap());
    let dir = std::env::temp_dir().join(format!("goviet-upgrade-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let [a, b] = PACKAGES.map(|(system, name, _, _)| {
        let bytes = fs::read(source.join(name)).unwrap();
        assert!(previous_package(system, &bytes));
        let file = dir.join(name);
        fs::write(&file, bytes).unwrap();
        file
    });
    let no_queue = |_: &Path| panic!("unexpected queue operation");
    let assert_old = || {
        for (_, name, _, _) in PACKAGES {
            assert!(fs::read(dir.join(name)).unwrap() == fs::read(source.join(name)).unwrap());
        }
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
    };
    let exclusive = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(&b)
        .unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(IN_USE));
    drop(exclusive);
    assert_old();
    // A locked second image must roll back the first and keep both live paths.
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ)
        .open(&b)
        .unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(IN_USE));
    assert_old();
    drop(lock);
    fs::write(staged(&b), b"not GoViet").unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Err(UNVERIFIED));
    fs::remove_file(staged(&b)).unwrap();
    assert_old();
    // Map the actual 64-bit image without running its entry point.
    let module = unsafe {
        LoadLibraryExW(
            wide_path(&b).as_ptr(),
            null_mut(),
            DONT_RESOLVE_DLL_REFERENCES,
        )
    };
    assert!(!module.is_null());
    let result = replace_pair(&dir, |p| {
        assert_eq!(p, staged(&b));
        true
    });
    unsafe {
        FreeLibrary(module);
    }
    eprintln!("Upgrade with a mapped image: {result:?}");
    assert!(matches!(result, Ok(()) | Err(RESTART)));
    if staged(&b).exists() {
        fs::remove_file(staged(&b)).unwrap();
    }
    for (system, name, _, expected) in PACKAGES {
        assert_eq!(verified(&dir.join(name), system, expected), Ok(Some(true)));
    }
    // A repeated request is a no-op. A mixed official pair only needs one new DLL.
    assert_eq!(replace_pair(&dir, no_queue), Ok(()));
    fs::copy(source.join(PACKAGES[0].1), &a).unwrap();
    assert_eq!(replace_pair(&dir, no_queue), Ok(()));
    for (system, name, _, expected) in PACKAGES {
        assert_eq!(verified(&dir.join(name), system, expected), Ok(Some(true)));
    }
    fs::remove_file(a).unwrap();
    fs::remove_file(b).unwrap();
    fs::remove_dir(dir).unwrap();
}
