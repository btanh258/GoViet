//! One destination per Windows account. Only the UI thread snapshots preferences.
//! Serialize file replacements and coalesce rapid edits without idle polling.
use super::*;
use settings::{local, save_folders};
use std::thread::JoinHandle;

pub const TIMER: usize = 3006;
pub const EXIT_TIMER: usize = 3098;
thread_local! {
    static EXIT_REQUEST:Cell<Option<std::time::Instant>>=const{Cell::new(None)};
    static PREPARING:Cell<bool>=const{Cell::new(false)};
}
fn busy() -> bool {
    JOB.with_borrow(Option::is_some)
}
pub fn exiting() -> bool {
    EXIT_REQUEST.get().is_some()
}

// Keep processing window messages while the last snapshot is being written.
// Never let a slow drive turn a later user edit into an unexpected exit.
pub unsafe fn request_exit(h: HWND) {
    if exiting() {
        return;
    }
    if !enabled() || (!busy() && !DIRTY.get()) {
        DestroyWindow(h);
        return;
    }
    if SetTimer(h, EXIT_TIMER, 100, None) == 0 {
        notice(
            h,
            ui(
                "Chưa thể thoát trong lúc sao lưu. Hãy thử lại.",
                "A backup is in progress. Please retry exiting.",
            ),
        );
        return;
    }
    EXIT_REQUEST.set(Some(std::time::Instant::now()));
    tick(h);
}
pub unsafe fn poll_exit(h: HWND) {
    let Some(start) = EXIT_REQUEST.get() else {
        KillTimer(h, EXIT_TIMER);
        return;
    };
    if IsWindowEnabled(h) == 0 {
        return;
    }
    let cancel = options::pending() || start.elapsed() >= std::time::Duration::from_secs(5);
    if !cancel && (busy() || DIRTY.get()) {
        return;
    }
    KillTimer(h, EXIT_TIMER);
    EXIT_REQUEST.set(None);
    if cancel {
        notice(
            h,
            ui(
                "Đã hoãn thoát để giữ thay đổi hoặc chờ sao lưu. Hãy kiểm tra và thoát lại.",
                "Exit postponed while edits or a backup are pending. Check them and try again.",
            ),
        );
    } else if !FAILED.get()
        || popup::confirm(
            h,
            ui("Chưa sao lưu được", "Backup failed"),
            ui(
                "Các thiết lập đã lưu trên máy. Thoát dù bản sao lưu chưa cập nhật?",
                "Preferences are saved locally. Exit without updating the backup?",
            ),
            ui("Thoát", "Exit"),
        )
    {
        DestroyWindow(h);
    }
}

pub unsafe fn ready_for_update(h: HWND) -> bool {
    if exiting() {
        return false;
    }
    if !enabled() {
        return true;
    }
    if !PREPARING.replace(true) {
        DIRTY.set(true);
        tick(h);
    }
    !busy() && !DIRTY.get()
}
pub fn cancel_update() {
    PREPARING.set(false);
}

thread_local! {
    static WINDOW:Cell<HWND>=const{Cell::new(null_mut())};
    static ENABLED:Cell<bool>=const{Cell::new(false)};
    static DIRTY:Cell<bool>=const{Cell::new(false)};
    static FAILED:Cell<bool>=const{Cell::new(false)};
    static JOB:RefCell<Option<JoinHandle<Outcome<()>>>>=const{RefCell::new(None)};
}
pub fn enabled() -> bool {
    ENABLED.get()
}
pub fn attach(h: HWND) {
    EXIT_REQUEST.set(None);
    cancel_update();
    WINDOW.set(h);
    ENABLED.set(local::read(local::AUTO_BACKUP) == 1);
    settings::on_saved(Some(changed));
    if enabled()
        && (local::read(local::BACKUP_PENDING) == 1
            || save_folders::auto_path().is_some_and(|p| p != p.with_file_name(BACKUP_NAME)))
    {
        FAILED.set(local::read(local::BACKUP_PENDING) == 1);
        changed();
    }
}
// Reuse the normal coalescing timer. No polling while the drive is absent.
pub fn reconnected() {
    if enabled() && (FAILED.get() || JOB.with_borrow(Option::is_some)) {
        changed();
    }
}
pub fn changed() {
    if enabled() {
        DIRTY.set(true);
        let h = WINDOW.get();
        if !h.is_null() {
            unsafe {
                SetTimer(h, TIMER, 350, None);
            }
        }
    }
}
pub fn label() -> String {
    if FAILED.get() {
        return ui(
            "Chưa ghi được tệp. Kiểm tra nơi lưu.",
            "Backup failed. Check the destination.",
        )
        .into();
    }
    if enabled() {
        return save_folders::auto_path()
            .map(|p| p.with_file_name(BACKUP_NAME).display().to_string())
            .unwrap_or_default();
    }
    ui(
        "Chọn thư mục lưu GoViet.gvbackup.",
        "Choose a folder for GoViet.gvbackup.",
    )
    .into()
}
fn destination() -> Outcome<PathBuf> {
    let path = save_folders::auto_path()
        .ok_or_else(|| ui("Chưa chọn nơi lưu.", "Missing destination.").to_owned())?;
    check_destination(&path)?;
    Ok(path)
}
// Remember the volume, not just a drive letter that another USB stick may reuse.
// Query it on the writer thread, and allow existing UNC destinations.
fn volume(path: &Path) -> Option<u64> {
    let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut root = [0u16; 1024];
    let mut serial = 0;
    unsafe {
        if GetVolumePathNameW(path.as_ptr(), root.as_mut_ptr(), root.len() as u32) == 0
            || GetVolumeInformationW(
                root.as_ptr(),
                null_mut(),
                0,
                &mut serial,
                null_mut(),
                null_mut(),
                null_mut(),
                0,
            ) == 0
        {
            return None;
        }
    }
    Some(u64::from(serial) + 1)
}
fn write_backup(path: &Path, data: Archive, expected: u64) -> Outcome<u64> {
    check_destination(path)?;
    let actual = volume(path).unwrap_or_default();
    if expected != 0 && expected != actual {
        return Err(ui(
            "Chưa có đúng ổ đĩa đã chọn.",
            "The selected backup volume is unavailable.",
        )
        .into());
    }
    let target = path.with_file_name(BACKUP_NAME);
    atomic_write(&target, &data.pack()?, path == target)?;
    if path != target && !save_folders::save_auto_path(&target) {
        return Err(ui(
            "Không lưu được đường dẫn mới.",
            "Could not save the new path.",
        )
        .into());
    }
    Ok(actual)
}
fn save(path: &Path, data: Archive, expected: u64) -> Outcome<()> {
    let actual = write_backup(path, data, expected)?;
    if expected == 0 && actual != 0 {
        local::save(local::BACKUP_VOLUME, actual);
    }
    Ok(())
}
fn finish() -> Outcome<()> {
    if let Some(job) = JOB.take() {
        job.join()
            .unwrap_or_else(|_| Err(ui("Sao lưu bị gián đoạn.", "Backup interrupted.").into()))
    } else {
        Ok(())
    }
}
fn flush(force: bool) -> Outcome<()> {
    let previous = finish();
    if enabled() && (DIRTY.replace(false) || force) {
        return save(
            &destination()?,
            Archive::current(),
            local::read(local::BACKUP_VOLUME),
        );
    }
    previous
}
pub(super) unsafe fn manual(h: HWND, path: &Path) -> Outcome<()> {
    check_destination(path)?;
    if path != path.with_file_name(BACKUP_NAME) {
        return Err(ui(
            "Hãy chọn thư mục lưu GoViet.gvbackup.",
            "Choose a folder for GoViet.gvbackup.",
        )
        .into());
    }
    // Wait for an older snapshot even if the two paths are aliases.
    let writing = JOB.with_borrow(Option::is_some);
    let previous = finish();
    if enabled() && destination().is_ok_and(|p| p.with_file_name(BACKUP_NAME) == path) {
        KillTimer(h, TIMER);
        DIRTY.set(false);
        let result = save(path, Archive::current(), local::read(local::BACKUP_VOLUME));
        let failed = result.is_err();
        FAILED.set(failed);
        local::save(local::BACKUP_PENDING, failed.into());
        refresh(h);
        result?;
        if !save_folders::save_auto_path(path) {
            return Err(ui(
                "Đã sao lưu nhưng không lưu được đường dẫn tự động.",
                "Backup saved but the automatic path could not be stored.",
            )
            .into());
        }
        Format::Backup.remember(path);
    } else {
        if writing {
            status(h, previous.is_ok());
        }
        write_file(path, &Archive::current().pack()?, Format::Backup)?;
    }
    Ok(())
}
unsafe fn status(h: HWND, ok: bool) {
    let failed = !ok;
    if FAILED.replace(failed) != failed {
        local::save(local::BACKUP_PENDING, failed.into());
        refresh(h);
        if !ok && !exiting() && !PREPARING.get() {
            notice(h,ui("Chưa ghi được bản sao lưu tự động. Kiểm tra thư mục hoặc ổ đĩa đã chọn. Gõ Việt sẽ thử lại khi kết nối lại ổ đĩa hoặc thay đổi thiết lập.","Automatic backup failed. Check the folder or drive. Gõ Việt will retry on drive reconnection or the next settings change."));
        }
    }
}
pub unsafe fn tick(h: HWND) {
    if !enabled() {
        KillTimer(h, TIMER);
        return;
    }
    if IsWindowEnabled(h) == 0
        || JOB.with(|job| job.borrow().as_ref().is_some_and(|j| !j.is_finished()))
    {
        return;
    }
    KillTimer(h, TIMER);
    let prior = finish();
    if !DIRTY.replace(false) {
        status(h, prior.is_ok());
        return;
    }
    let result = destination().and_then(|path| {
        let data = Archive::current();
        let expected = local::read(local::BACKUP_VOLUME);
        std::thread::Builder::new()
            .spawn(move || save(&path, data, expected))
            .map_err(|e| e.to_string())
    });
    match result {
        Ok(handle) => {
            JOB.replace(Some(handle));
            SetTimer(h, TIMER, 150, None);
        }
        Err(_) => status(h, false),
    }
}
pub unsafe fn before_update(h: HWND) {
    if !enabled() {
        return;
    }
    KillTimer(h, TIMER);
    let failed = if PREPARING.replace(false) {
        FAILED.get()
    } else {
        flush(true).is_err()
    };
    FAILED.set(failed);
    local::save(local::BACKUP_PENDING, failed.into());
    // A disconnected drive must not hold up an unattended update.
    if failed && !local::save(local::UPDATE_WARNING, 1) {
        notice(h, warning());
    }
}
fn warning() -> &'static str {
    ui("Không ghi được bản sao lưu trước khi cập nhật. Quá trình cập nhật vẫn tiếp tục. Kiểm tra nơi lưu trong Cài đặt.","The pre-update backup failed. The update was allowed to proceed. Check the destination in Settings.")
}
pub unsafe fn warn_if_needed(h: HWND) {
    if local::read(local::UPDATE_WARNING) == 1 {
        local::save(local::UPDATE_WARNING, 0);
        FAILED.set(enabled());
        reconnected();
        notice(h, warning());
    }
}
pub unsafe fn detach(h: HWND) {
    KillTimer(h, EXIT_TIMER);
    EXIT_REQUEST.set(None);
    cancel_update();
    settings::on_saved(None);
    WINDOW.set(null_mut());
    KillTimer(h, TIMER);
    let writing = DIRTY.get() || JOB.with_borrow(Option::is_some);
    let failed = flush(false).is_err();
    if writing && enabled() {
        local::save(local::BACKUP_PENDING, failed.into());
    }
    if failed && !FAILED.get() {
        notice(
            null_mut(),
            ui(
                "Chưa ghi được bản sao lưu tự động khi thoát.",
                "Automatic backup failed on exit.",
            ),
        );
    }
    ENABLED.set(false);
    FAILED.set(false);
}
pub unsafe fn reset(h: HWND) {
    cancel_update();
    KillTimer(h, TIMER);
    DIRTY.set(false);
    ENABLED.set(false);
    FAILED.set(false);
    let _ = finish();
    local::save(local::BACKUP_PENDING, 0);
}
pub unsafe fn toggle(h: HWND) -> Outcome<()> {
    let err = ui(
        "Không lưu được tùy chọn sao lưu.",
        "Could not store backup preferences.",
    );
    if enabled() {
        let result = flush(false);
        if !local::save(local::AUTO_BACKUP, 0) {
            return Err(err.into());
        }
        reset(h);
        refresh(h);
        return result;
    }
    let title = ui("Sao lưu tự động", "Automatic backup");
    if !popup::confirm(h,title,
        ui("Ghi đè GoViet.gvbackup khi lưu thiết lập và trước khi cập nhật. Tệp chứa cả bảng gõ tắt, không mã hóa. Hãy chọn nơi riêng tư.","Replace GoViet.gvbackup after settings changes and before updates. It contains expansions and is not encrypted. Choose a private location."),
        ui("Chọn nơi lưu","Choose folder")){return Ok(());}
    let dir = Format::Backup.initial();
    let Some(path) = popup::file(h, title, "gvbackup", BACKUP_NAME, dir) else {
        return Ok(());
    };
    let volume = write_backup(&path, Archive::current(), 0)?;
    if !save_folders::save_auto_path(&path)
        || !local::save(local::BACKUP_VOLUME, volume)
        || !local::save(local::BACKUP_PENDING, 0)
        || !local::save(local::AUTO_BACKUP, 1)
    {
        return Err(err.into());
    }
    Format::Backup.remember(&path);
    ENABLED.set(true);
    FAILED.set(false);
    refresh(h);
    Ok(())
}

#[test]
fn one_file_changes_failure_and_reset() {
    use std::os::windows::fs::OpenOptionsExt;
    let root = std::env::temp_dir().join(format!(
        "goviet-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join(BACKUP_NAME);
    assert!(check_destination(&path.with_extension("exe")).is_err());
    assert!(check_destination(&path.with_extension("exe:bad.gvbackup")).is_err());
    attach(null_mut());
    assert!(!enabled());
    assert!(save_folders::save_auto_path(&path));
    assert!(settings::save_macros("dc=được"));
    flush(false).unwrap();
    assert!(!path.exists());
    assert!(local::save(local::AUTO_BACKUP, 1));
    attach(null_mut());
    assert!(enabled());
    let read = || Archive::unpack(&fs::read(&path).unwrap()).unwrap();
    assert!(settings::save_macros("dc=được\r\nct=công ty"));
    flush(false).unwrap();
    assert_eq!(read().profile.table, settings::macros());
    assert!(settings::write(smart::DEFAULTS | smart::VNI));
    let mut keys = shortcuts::DEFAULT;
    keys[shortcuts::COPY_ALL] = 115;
    assert!(shortcuts::save(&keys));
    flush(false).unwrap();
    assert_eq!(read().profile.flags, smart::DEFAULTS | smart::VNI);
    assert_eq!(read().profile.keys, keys);
    let prior = fs::read(&path).unwrap();
    let lock = fs::OpenOptions::new()
        .read(true)
        .share_mode(1)
        .open(&path)
        .unwrap();
    assert!(settings::save_macros("đc=được"));
    assert!(flush(false).is_err());
    assert_eq!(fs::read(&path).unwrap(), prior);
    drop(lock);
    assert!(local::save(local::ADMIN, 1));
    assert!(local::save(local::DISABLED, 1));
    assert!(startup::remember_portable(true));
    assert!(startup::save(startup::Mode::Portable));
    flush(false).unwrap();
    assert_eq!(read(), Archive::current());
    assert_eq!(read().profile.table, "đc=được");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
    assert!(save_folders::save_auto_path(
        &root.join("missing").join("x.gvbackup")
    ));
    unsafe {
        before_update(null_mut());
    }
    assert_eq!(local::read(local::UPDATE_WARNING), 1);
    assert!(save_folders::save_auto_path(&path));
    unsafe {
        detach(null_mut());
    }
    assert!(settings::clear());
    assert_eq!(save_folders::auto_path(), None);
    assert!(path.is_file());
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn retry_only_after_failure_and_only_on_selected_volume() {
    let root = std::env::temp_dir().join(format!("goviet-reconnect-{}", std::process::id()));
    let path = root.join(BACKUP_NAME);
    fs::create_dir(&root).unwrap();
    let serial = volume(&path).unwrap();
    assert!(write_backup(&path, Archive::current(), serial + 1).is_err());
    assert!(!path.exists());
    assert!(save_folders::save_auto_path(&path));
    assert!(local::save(local::AUTO_BACKUP, 1));
    assert!(local::save(local::BACKUP_VOLUME, serial));
    unsafe {
        TRAY_ONLY.set(true);
        let h = create();
        SendMessageW(h, WM_DEVICECHANGE, DBT_DEVICEARRIVAL as usize, 0);
        assert!(!DIRTY.get());
        fs::remove_dir(&root).unwrap();
        assert!(settings::save_macros("dc=được"));
        before_update(h);
        assert!(FAILED.get());
        assert_eq!(local::read(local::BACKUP_PENDING), 1);
        assert!(!DIRTY.get());
        fs::create_dir(&root).unwrap();
        SendMessageW(h, WM_DEVICECHANGE, DBT_DEVICEARRIVAL as usize, 0);
        assert!(DIRTY.get());
        tick(h);
        finish().unwrap();
        tick(h);
        assert!(!FAILED.get());
        assert_eq!(local::read(local::BACKUP_PENDING), 0);
        assert_eq!(
            Archive::unpack(&fs::read(&path).unwrap())
                .unwrap()
                .profile
                .table,
            "dc=được"
        );
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        DestroyWindow(h);
    }
    fs::remove_file(&path).unwrap();
    fs::remove_dir(&root).unwrap();
}
#[test]
fn background_save_keeps_newest_edits_and_flushes_on_exit() {
    let root = std::env::temp_dir().join(format!(
        "goviet-save-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let path = root.join(BACKUP_NAME);
    let read = || Archive::unpack(&fs::read(&path).unwrap()).unwrap();
    assert!(save_folders::save_auto_path(&path));
    assert!(local::save(local::AUTO_BACKUP, 1));
    unsafe {
        TRAY_ONLY.set(true);
        let h = create();
        assert!(!h.is_null() && enabled());
        command(h, HIDE);
        assert!(enabled());
        command(h, VNI);
        SendMessageW(h, WM_TIMER, TIMER, 0);
        assert!(JOB.with(|j| j.borrow().is_some()));
        assert!(settings::save_macros("cn=chủ nhật"));
        command(h, EN);
        finish().unwrap();
        SendMessageW(h, WM_TIMER, TIMER, 0);
        finish().unwrap();
        assert_eq!(read().profile.table, "cn=chủ nhật");
        assert_eq!(
            read().profile.flags & (smart::VNI | smart::ENGLISH),
            smart::VNI | smart::ENGLISH
        );
        assert!(settings::save_macros("cn=chủ nhật mới"));
        tick(h);
        assert!(JOB.with_borrow(Option::is_some));
        assert!(settings::save_macros("cn=chủ nhật cuối"));
        manual(h, &path).unwrap();
        assert!(!DIRTY.get() && JOB.with_borrow(Option::is_none));
        assert_eq!(read(), Archive::current());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 1);
        fs::remove_file(&path).unwrap();
        assert!(!ready_for_update(h));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while busy() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
            tick(h);
        }
        assert!(ready_for_update(h));
        before_update(h);
        assert_eq!(local::read(local::UPDATE_WARNING), 0);
        assert_eq!(read(), Archive::current());
        toggle(h).unwrap();
        assert!(!enabled());
        assert_eq!(save_folders::auto_path().as_ref(), Some(&path));
        command(h, VI);
        assert!(!DIRTY.get());
        assert_ne!(read().profile.flags & smart::ENGLISH, 0);
        assert!(local::save(local::AUTO_BACKUP, 1));
        attach(h);
        command(h, TELEX);
        DestroyWindow(h);
        assert_eq!(read().profile.flags & (smart::VNI | smart::ENGLISH), 0);
    }
    fs::remove_file(path).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn legacy_path_switches_once_and_preserves_existing_backups() {
    let root = std::env::temp_dir().join(format!("goviet-legacy-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let prior = root.join("Tên cũ.gvbackup");
    let path = root.join("GoViet.gvbackup");
    fs::write(&prior, b"original").unwrap();
    fs::write(&path, b"other").unwrap();
    assert!(save_folders::save_auto_path(&prior));
    assert!(local::save(local::AUTO_BACKUP, 1));
    attach(null_mut());
    assert!(DIRTY.get());
    assert!(flush(false).is_err());
    assert_eq!(fs::read(&path).unwrap(), b"other");
    assert_eq!(destination().unwrap(), prior);
    fs::remove_file(&path).unwrap();
    flush(true).unwrap();
    assert_eq!(destination().unwrap(), path);
    assert!(settings::save_macros("ch=chào"));
    flush(false).unwrap();
    assert_eq!(
        Archive::unpack(&fs::read(&path).unwrap()).unwrap(),
        Archive::current()
    );
    assert_eq!(fs::read(&prior).unwrap(), b"original");
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    unsafe {
        detach(null_mut());
    }
    fs::remove_file(path).unwrap();
    fs::remove_file(prior).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn exit_waits_for_writer_without_joining_on_ui_thread() {
    unsafe {
        let h = create();
        ENABLED.set(true);
        let (tx, rx) = std::sync::mpsc::channel();
        JOB.set(Some(std::thread::spawn(move || {
            rx.recv_timeout(std::time::Duration::from_secs(3))
                .map_err(|_| "timeout".to_owned())?;
            Ok(())
        })));
        request_exit(h);
        poll_exit(h);
        assert_ne!(IsWindow(h), 0);
        assert!(exiting());
        tx.send(()).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while busy() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
            tick(h);
        }
        poll_exit(h);
        assert_eq!(IsWindow(h), 0);
    }
}
