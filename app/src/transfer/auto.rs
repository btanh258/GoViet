//! One destination per Windows account. Only the UI thread snapshots preferences.
//! Serialize file replacements and coalesce rapid edits without idle polling.
use super::*;
use settings::{local, save_folders};
use std::thread::JoinHandle;

pub const TIMER: usize = 3006;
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
    WINDOW.set(h);
    ENABLED.set(local::read(local::AUTO_BACKUP) == 1);
    settings::on_saved(Some(changed));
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
            .map(|p| p.display().to_string())
            .unwrap_or_default();
    }
    ui(
        "Bật để chọn nơi lưu một tệp .gvbackup.",
        "Enable to choose one .gvbackup file.",
    )
    .into()
}
fn destination() -> Outcome<PathBuf> {
    let path = save_folders::auto_path()
        .ok_or_else(|| ui("Chưa chọn nơi lưu.", "Missing destination.").to_owned())?;
    check_destination(&path)?;
    Ok(path)
}
fn save(path: &Path, data: Archive) -> Outcome<()> {
    check_destination(path)?;
    atomic_write(path, &data.pack()?)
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
        return save(&destination()?, Archive::current());
    }
    previous
}
unsafe fn status(h: HWND, ok: bool) {
    let failed = !ok;
    if FAILED.replace(failed) != failed {
        refresh(h);
        if !ok {
            notice(h,ui("Chưa ghi được bản sao lưu tự động. Kiểm tra thư mục hoặc ổ đĩa đã chọn. Gõ Việt sẽ thử lại khi bạn thay đổi thiết lập.","Automatic backup failed. Check the folder or drive. Gõ Việt will retry on the next settings change."));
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
        std::thread::Builder::new()
            .spawn(move || save(&path, data))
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
    let failed = flush(true).is_err();
    FAILED.set(failed);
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
        notice(h, warning());
    }
}
pub unsafe fn detach(h: HWND) {
    settings::on_saved(None);
    WINDOW.set(null_mut());
    KillTimer(h, TIMER);
    if flush(false).is_err() && !FAILED.get() {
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
    KillTimer(h, TIMER);
    DIRTY.set(false);
    ENABLED.set(false);
    FAILED.set(false);
    let _ = finish();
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
        ui("Ghi đè một tệp sau mỗi lần lưu thiết lập và trước khi cập nhật. Tệp chứa cả gõ tắt và số lần chọn gợi ý, không mã hóa. Hãy chọn nơi riêng tư.","Replace one file after settings changes and before updates. It contains expansions and suggestion counts and is not encrypted. Choose a private location."),
        ui("Chọn nơi lưu","Choose file")){return Ok(());}
    let prior = save_folders::auto_path();
    let name = prior
        .as_deref()
        .and_then(Path::file_name)
        .and_then(|s| s.to_str())
        .unwrap_or("GoViet-Auto.gvbackup");
    let dir = prior
        .as_deref()
        .and_then(Path::parent)
        .filter(|p| p.is_dir())
        .map(Path::to_owned)
        .or_else(|| Format::Backup.initial());
    let Some(path) = popup::file(h, title, "gvbackup", name, dir) else {
        return Ok(());
    };
    save(&path, Archive::current())?;
    if !save_folders::save_auto_path(&path) || !local::save(local::AUTO_BACKUP, 1) {
        return Err(err.into());
    }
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
    let path = root.join("Dữ liệu.gvbackup");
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
    keys[0] = 115;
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
    let path = root.join("Tự động.gvbackup");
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
        fs::remove_file(&path).unwrap();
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
