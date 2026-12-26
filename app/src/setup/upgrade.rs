//! Keep the registered COM paths, TSF profile and per-user settings intact.
//! Never download or register a DLL here. Only use the verified embedded pair.
use super::*;
#[cfg(test)]
use cleanup::staged;
use cleanup::{backups, retire, verified, wide_path};
use std::os::windows::fs::MetadataExt;
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, ReplaceFileW, FILE_ATTRIBUTE_REPARSE_POINT,
};

pub(crate) const ARG: &str = "--update-installed-ime";
const RECOVERY: u32 = 108;
const OLD_LOCKED: u32 = 109;

pub(super) fn incoming(path: &Path) -> PathBuf {
    path.with_extension("dll.updating")
}
fn rename(from: &Path, to: &Path) -> bool {
    unsafe { MoveFileExW(wide_path(from).as_ptr(), wide_path(to).as_ptr(), 0) != 0 }
}
// Keep the displaced image under a private name until both files verify.
// On ERROR_UNABLE_TO_MOVE_REPLACEMENT_2 Windows may already have moved it.
fn swap(live: &Path, new: &Path, old: &Path) -> Result<(), u32> {
    if unsafe {
        ReplaceFileW(
            wide_path(live).as_ptr(),
            wide_path(new).as_ptr(),
            wide_path(old).as_ptr(),
            0,
            null(),
            null(),
        )
    } != 0
    {
        return Ok(());
    }
    if !live.try_exists().unwrap_or(true) && !rename(old, live) {
        return Err(RECOVERY);
    }
    Err(IN_USE)
}

struct Slot {
    live: PathBuf,
    backup: PathBuf,
    package: Package,
    current: bool,
}
impl Slot {
    fn inspect(home: &Path, package: Package) -> Result<Self, u32> {
        let (system, name, _, expected) = package;
        let live = home.join(name);
        let current = verified(&live, system, expected)?.ok_or(UNVERIFIED)?;
        let mut free = None;
        for old in backups(&live) {
            if verified(&old, system, expected)?.is_none() && free.is_none() {
                free = Some(old);
            }
        }
        let backup = free.unwrap_or_else(|| cleanup::staged(&live));
        verified(&incoming(&live), system, expected)?;
        Ok(Self {
            backup,
            live,
            package,
            current,
        })
    }
    fn check(&self, path: &Path) -> Result<Option<bool>, u32> {
        verified(path, self.package.0, self.package.3)
    }
    fn clear_temp(&self) -> Result<(), u32> {
        let temp = incoming(&self.live);
        if self.check(&temp)?.is_some() {
            fs::remove_file(temp).map_err(|_| IN_USE)?;
        }
        Ok(())
    }
    fn prepare(&mut self, schedule: &impl Fn(&Path) -> bool) -> Result<(), u32> {
        self.clear_temp()?;
        if self.current {
            return Ok(());
        }
        if self.check(&self.backup)?.is_some() {
            // All slots were occupied at preflight. Reuse the first released one.
            let mut available = None;
            for path in backups(&self.live) {
                if self.check(&path)?.is_none() || retire(&path, true, schedule).is_ok() {
                    available = Some(path);
                    break;
                }
            }
            self.backup = available.ok_or(IN_USE)?;
        }
        let bytes = unpack(self.package.2, self.package.3).map_err(|_| UNVERIFIED)?;
        let temp = incoming(&self.live);
        let mut file = fs::File::create_new(&temp).map_err(|_| IN_USE)?;
        if file
            .write_all(&bytes)
            .and_then(|_| file.sync_all())
            .is_err()
        {
            drop(file);
            let _ = fs::remove_file(temp);
            return Err(FAILURE);
        }
        drop(file);
        if self.check(&temp)? != Some(true) {
            return Err(UNVERIFIED);
        }
        Ok(())
    }
    fn rollback(&self) -> Result<(), u32> {
        let old = &self.backup;
        let temp = incoming(&self.live);
        if self.check(old)? != Some(false)
            || self.check(&self.live)? != Some(true)
            || self.check(&temp)?.is_some()
        {
            return Err(RECOVERY);
        }
        // The original image may still be mapped in a running application.
        if !rename(&self.live, &temp) {
            return Err(RECOVERY);
        }
        if !rename(old, &self.live) {
            let _ = rename(&temp, &self.live);
            return Err(RECOVERY);
        }
        Ok(())
    }
}

fn replace_pair(home: &Path, schedule: impl Fn(&Path) -> bool) -> Result<(), u32> {
    let meta = fs::symlink_metadata(home).map_err(|_| UNVERIFIED)?;
    if !meta.is_dir() || meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(UNVERIFIED);
    }
    // Preflight both DLLs and any remnants before writing anything.
    let mut slots = [
        Slot::inspect(home, PACKAGES[0])?,
        Slot::inspect(home, PACKAGES[1])?,
    ];
    let mut changed = Vec::new();
    let result = (|| {
        for slot in &mut slots {
            slot.prepare(&schedule)?;
        }
        for (i, slot) in slots.iter().enumerate().filter(|(_, s)| !s.current) {
            let temp = incoming(&slot.live);
            let backup = &slot.backup;
            if slot.check(&slot.live)? != Some(false)
                || slot.check(&temp)? != Some(true)
                || slot.check(backup)?.is_some()
            {
                return Err(UNVERIFIED);
            }
            swap(&slot.live, &temp, backup)?;
            changed.push(i);
        }
        for slot in &slots {
            if slot.check(&slot.live)? != Some(true) {
                return Err(UNVERIFIED);
            }
        }
        Ok(())
    })();
    if let Err(mut code) = result {
        for i in changed.into_iter().rev() {
            if slots[i].rollback().is_err() {
                code = RECOVERY;
            }
        }
        for slot in &slots {
            let _ = slot.clear_temp();
        }
        return Err(code);
    }
    let mut outcome = Ok(());
    for slot in &slots {
        for old in backups(&slot.live) {
            if slot.check(&old)?.is_some() {
                match retire(&old, true, &schedule) {
                    Ok(()) => (),
                    Err(RESTART) if outcome.is_ok() => outcome = Err(RESTART),
                    Err(RESTART) => (),
                    Err(_) => outcome = Err(OLD_LOCKED),
                }
            }
        }
    }
    outcome
}

pub(super) unsafe fn replace_installed() -> Result<(), u32> {
    if !installed() {
        return Err(UNVERIFIED);
    }
    keyboard::inspect_registered()?;
    replace_pair(&program_folder()?, cleanup::schedule)
}

thread_local! {
    static STATUS: Cell<Option<u32>>=const{Cell::new(None)};
}
pub(crate) fn status() -> Option<&'static str> {
    if matches!(STATUS.get(), None | Some(0 | RESTART | OLD_LOCKED)) {
        if let Some(hint) = usage::hint() {
            return Some(hint);
        }
    }
    STATUS.get().map(|code| match code {
        0 => ui(
            "Đã cập nhật hai DLL. Ứng dụng đang mở sẽ dùng bản mới khi mở lại.",
            "Both DLLs updated. Open apps will pick up the update when reopened.",
        ),
        RESTART => ui(
            "Đã cập nhật hai DLL. Windows sẽ dọn tệp cũ khi khởi động lại.",
            "Both DLLs updated. Windows will clean up old files at restart.",
        ),
        IN_USE => ui(
            "DLL đang bị khóa. Gõ Việt sẽ tự thử lại ở lần đăng nhập tới.",
            "The IME is locked. Gõ Việt will retry at the next sign-in.",
        ),
        OLD_LOCKED => ui(
            "Đã cập nhật hai DLL. Sẽ kiểm tra tệp cũ ở lần đăng nhập tới.",
            "Both DLLs updated. Old files will be checked at the next sign-in.",
        ),
        ERROR_CANCELLED => ui(
            "Chưa có quyền thay DLL. Bấm Cập nhật để thử lại.",
            "Permission required to update DLLs. Click Update to retry.",
        ),
        _ => ui(
            "Đang cập nhật bộ gõ Windows 32 và 64 bit…",
            "Updating the 32-bit and 64-bit input methods…",
        ),
    })
}
pub(crate) fn reset_status() {
    usage::clear();
    STATUS.set(None);
}
pub(super) unsafe fn denied(h: HWND) {
    STATUS.set(Some(ERROR_CANCELLED));
    refresh(h);
}

pub(crate) unsafe fn start(h: HWND, declined: bool) -> bool {
    if cfg!(test) || !installed() || busy() {
        return false;
    }
    reset_status();
    keyboard::invalidate();
    match keyboard::inspect_registered() {
        Ok(true) => return false,
        Err(IN_USE) if !declined => complete(h, IN_USE, true),
        Err(code) if code != IN_USE => notice(h, failure(code)),
        _ if declined => denied(h),
        _ => {
            STATUS.set(Some(u32::MAX));
            launch(h, Operation::Upgrade);
        }
    }
    true
}

pub(super) unsafe fn complete(h: HWND, code: u32, allow_retry: bool) {
    keyboard::invalidate();
    let current = installed() && keyboard::current();
    let done = matches!(code, 0 | RESTART | OLD_LOCKED) && current;
    if done {
        followup::clear_upgrade();
    }
    let retry = allow_retry && matches!(code, IN_USE | OLD_LOCKED) && followup::retry_upgrade();
    let reported = (done && code != OLD_LOCKED) || (retry && (code == IN_USE || done));
    STATUS.set(reported.then_some(code));
    if !h.is_null() {
        mode_key::sync(h);
        refresh(h);
        panels::tips(h);
    }
    if done && !h.is_null() && !cfg!(test) {
        usage::clear();
        if allow_retry && !retry && startup::load() == startup::Mode::Off {
            followup::verify_at_login();
        }
        usage::request(h, false, true);
    }
    if reported {
        return;
    }
    let message=match code {
        OLD_LOCKED if done=>ui("Hai DLL đã cập nhật. Chưa dọn được tệp cũ. Gõ Việt sẽ kiểm tra lại khi cập nhật hoặc gỡ bộ gõ.","Both DLLs updated. Old files could not be removed. Gõ Việt will check again during the next update or removal."),
        UNVERIFIED=>failure(UNVERIFIED),
        CONFLICT=>failure(CONFLICT),
        _=>ui("Chưa xác minh được toàn bộ quá trình cập nhật DLL. Đóng ứng dụng đang dùng bộ gõ rồi bấm Cập nhật để thử lại.",
            "Could not verify the complete IME update. Close apps using the input method and click Update to retry."),
    };
    notice(h, message);
}

pub(super) unsafe fn retry_at_login() {
    if !installed() {
        return;
    }
    let current = match keyboard::inspect_registered() {
        Ok(current) => current,
        Err(code) => {
            notice(null_mut(), failure(code));
            return;
        }
    };
    if current
        && !program_folder().is_ok_and(|home| {
            PACKAGES
                .iter()
                .any(|p| backups(&home.join(p.1)).iter().any(|p| p.is_file()))
        })
    {
        return;
    }
    let h = null_mut();
    let process = match elevated(h, Operation::Upgrade) {
        Ok(p) => p,
        Err(ERROR_CANCELLED) => return,
        Err(_) => {
            notice(h, failure(FAILURE));
            return;
        }
    };
    let mut code = FAILURE;
    if WaitForSingleObject(process, INFINITE) == WAIT_OBJECT_0 {
        GetExitCodeProcess(process, &mut code);
    }
    CloseHandle(process);
    let owner = FindWindowW(CLASS, null());
    if !owner.is_null() {
        PostMessageW(owner, followup::REFRESH, 0, 0);
    }
    complete(h, code, false);
}

#[cfg(test)]
#[path = "upgrade_tests.rs"]
mod tests;
