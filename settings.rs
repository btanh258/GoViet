#[cfg(not(test))]
use std::ptr::{null, null_mut};
use telex::smart;
#[cfg(not(test))]
use telex::smart::ALL;
#[cfg(test)]
thread_local! { pub static TEST_FLAGS:std::cell::Cell<u32>=const{std::cell::Cell::new(smart::DEFAULTS & !smart::CAPS)}; }
#[cfg(not(test))]
use windows_sys::{core::w, Win32::System::Registry::*};

// Read the Windows app color preference only on appearance changes or menu open.
#[cfg(not(test))]
pub fn windows_dark() -> bool {
    let mut light = 1u32;
    let mut bytes = 4;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut light as *mut u32).cast(),
            &mut bytes,
        ) == 0
            && light == 0
    }
}
#[cfg(test)]
thread_local! {pub static TEST_WINDOWS_DARK: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};}
#[cfg(test)]
pub fn windows_dark() -> bool {
    TEST_WINDOWS_DARK.get()
}

pub fn use_dark(flags: u32, system: impl FnOnce() -> bool) -> bool {
    if flags & smart::SYSTEM_THEME != 0 {
        system()
    } else {
        flags & smart::DARK != 0
    }
}
#[cfg(test)]
pub fn read() -> u32 {
    TEST_FLAGS.get()
}
#[cfg(not(test))]
pub fn read() -> u32 {
    let mut value = smart::DEFAULTS;
    let mut bytes = 4;
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\GoViet"),
            w!("Features"),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut value as *mut u32).cast(),
            &mut bytes,
        ) == 0
        {
            if value & 0x10000 == 0 {
                (value & 7) | smart::EXTRA
            } else {
                value & ALL
            }
        } else {
            smart::DEFAULTS
        }
    }
}
#[allow(dead_code)]
pub fn on_saved(callback: Option<fn()>) {
    ON_SAVED.set(callback);
}
// Only the tray application's UI thread subscribes. No filesystem access from TSF.
thread_local! { static ON_SAVED:std::cell::Cell<Option<fn()>>=const{std::cell::Cell::new(None)}; }
#[allow(dead_code)]
pub fn saved(ok: bool) -> bool {
    if ok {
        if let Some(callback) = ON_SAVED.get() {
            callback();
        }
    }
    ok
}
#[allow(dead_code)]
pub fn write(value: u32) -> bool {
    #[cfg(test)]
    {
        TEST_FLAGS.set(value);
        saved(true)
    }
    #[cfg(not(test))]
    saved(set(
        w!("Features"),
        REG_DWORD,
        &((value & ALL) | 0x10000).to_ne_bytes(),
    ))
}
#[cfg(not(test))]
pub fn read_keys(keys: &mut super::shortcuts::Bindings) -> bool {
    unsafe {
        let len = std::mem::size_of_val(keys) as u32;
        let mut bytes = len;
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\GoViet"),
            w!("ShortcutsV1"),
            RRF_RT_REG_BINARY,
            null_mut(),
            keys.as_mut_ptr().cast(),
            &mut bytes,
        ) == 0
            && bytes == len
    }
}
#[cfg(not(test))]
pub fn write_keys(keys: &super::shortcuts::Bindings) -> bool {
    let bytes = keys
        .iter()
        .flat_map(|k| k.to_le_bytes())
        .collect::<Vec<_>>();
    saved(set(w!("ShortcutsV1"), REG_BINARY, &bytes))
}
#[cfg(not(test))]
fn set(name: *const u16, kind: REG_VALUE_TYPE, data: &[u8]) -> bool {
    unsafe {
        let mut key = null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\GoViet"),
            0,
            null(),
            0,
            KEY_SET_VALUE,
            null(),
            &mut key,
            null_mut(),
        ) != 0
        {
            return false;
        }
        let status = RegSetValueExW(key, name, 0, kind, data.as_ptr(), data.len() as u32);
        RegCloseKey(key);
        status == 0
    }
}
// Each UI/TSF thread opens a single one-shot notification on first use.
// Subscribe before reading, so a concurrent update invalidates the snapshot.
// Nothing runs while idle. When watching is unavailable, read through.
#[cfg(not(test))]
mod changes {
    use super::*;
    use windows_sys::Win32::{
        Foundation::{CloseHandle, HANDLE, WAIT_TIMEOUT},
        System::Threading::{CreateEventW, WaitForSingleObject},
    };
    pub struct Watch {
        key: HKEY,
        event: HANDLE,
    }
    impl Watch {
        pub fn start() -> Option<Self> {
            unsafe {
                let mut key = null_mut();
                if RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    w!("Software\\GoViet"),
                    0,
                    KEY_NOTIFY,
                    &mut key,
                ) != 0
                {
                    return None;
                }
                let event = CreateEventW(null(), 1, 0, null());
                let watch = Self { key, event };
                if event.is_null()
                    || RegNotifyChangeKeyValue(key, 0, REG_NOTIFY_CHANGE_LAST_SET, event, 1) != 0
                {
                    return None;
                }
                Some(watch)
            }
        }
        pub fn fresh(&self) -> bool {
            unsafe { WaitForSingleObject(self.event, 0) == WAIT_TIMEOUT }
        }
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            unsafe {
                RegCloseKey(self.key);
                if !self.event.is_null() {
                    CloseHandle(self.event);
                }
            }
        }
    }
}
#[derive(Default)]
struct Snapshot {
    #[cfg(not(test))]
    watch: Option<changes::Watch>,
    table: Option<telex::typing::ExpansionTable>,
    learned: Option<Vec<u8>>,
}
thread_local! {static INPUT:std::cell::RefCell<Snapshot>=std::cell::RefCell::new(Snapshot::default());}
pub fn clear_input_cache() {
    INPUT.with(|s| s.take());
}
fn cached<T>(read_value: impl FnOnce(&mut Snapshot) -> T) -> T {
    INPUT.with_borrow_mut(|state| {
        #[cfg(not(test))]
        if !state.watch.as_ref().is_some_and(changes::Watch::fresh) {
            *state = Snapshot {
                watch: changes::Watch::start(),
                ..Snapshot::default()
            };
            if state.watch.is_none() {
                return read_value(&mut Snapshot::default());
            }
        }
        read_value(state)
    })
}
pub fn expansion(left: &str, raw: &str) -> Option<(smart::Edit, String)> {
    cached(|s| {
        s.table
            .get_or_insert_with(|| telex::typing::ExpansionTable::new(macros()))
            .expand(left, raw)
    })
}
pub fn macros() -> String {
    #[cfg(test)]
    {
        TEST_TABLE.with(|v| v.borrow().clone())
    }
    #[cfg(not(test))]
    unsafe {
        let mut buf = vec![0u16; 8193];
        let mut len = (buf.len() * 2) as u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\GoViet"),
            w!("Abbreviations"),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        ) == 0
        {
            let s = String::from_utf16_lossy(&buf[..(len as usize / 2).saturating_sub(1)]);
            if telex::typing::validate(&s).is_ok() {
                return s;
            }
        }
        telex::typing::EXAMPLES.to_owned()
    }
}
#[cfg(test)]
thread_local! { static TEST_TABLE:std::cell::RefCell<String>=std::cell::RefCell::new(telex::typing::EXAMPLES.to_owned());}
#[allow(dead_code)]
pub fn save_macros(table: &str) -> bool {
    if telex::typing::validate(table).is_err() {
        return false;
    }
    clear_input_cache();
    #[cfg(test)]
    {
        TEST_TABLE.with(|v| v.replace(table.to_owned()));
        saved(true)
    }
    #[cfg(not(test))]
    {
        let bytes = table
            .encode_utf16()
            .chain(Some(0))
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>();
        saved(set(w!("Abbreviations"), REG_SZ, &bytes))
    }
}
#[cfg(test)]
thread_local! { static LEARNING:std::cell::RefCell<Vec<u8>>=std::cell::RefCell::new(vec![0;smart::dictionary_len()]); }
pub fn counts() -> Vec<u8> {
    #[cfg(test)]
    {
        LEARNING.with(|v| v.borrow().clone())
    }
    #[cfg(not(test))]
    unsafe {
        let mut data = vec![0; smart::dictionary_len()];
        let mut n = data.len() as u32;
        if RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\GoViet"),
            w!("ChoicesLex1"),
            RRF_RT_REG_BINARY,
            null_mut(),
            data.as_mut_ptr().cast(),
            &mut n,
        ) != 0
            || n as usize != data.len()
        {
            data.fill(0)
        }
        data
    }
}
pub fn save_counts(data: &[u8]) -> bool {
    clear_input_cache();
    if data.len() != smart::dictionary_len() {
        return false;
    }
    #[cfg(test)]
    {
        LEARNING.with(|v| v.replace(data.to_vec()));
        saved(true)
    }
    #[cfg(not(test))]
    {
        if data.iter().all(|n| *n == 0) {
            saved(erase_value(w!("ChoicesLex1")))
        } else {
            saved(set(w!("ChoicesLex1"), REG_BINARY, data))
        }
    }
}
#[cfg(not(test))]
fn erase_value(name: *const u16) -> bool {
    unsafe {
        matches!(
            RegDeleteKeyValueW(HKEY_CURRENT_USER, w!("Software\\GoViet"), name),
            0 | 2
        )
    }
}
// Keep launch and update preferences independent of typing flags written by older TSF DLLs.
#[allow(dead_code)]
pub mod local {
    #[cfg(not(test))]
    use super::*;
    pub const DISABLED: usize = 0;
    pub const LAST: usize = 1;
    pub const ADMIN: usize = 2;
    pub const PORTABLE: usize = 3;
    pub const AUTO_BACKUP: usize = 4;
    pub const UPDATE_WARNING: usize = 5;
    #[cfg(test)]
    thread_local! {static VALUES:std::cell::Cell<[u64;6]>=const{std::cell::Cell::new([0;6])};}
    #[cfg(not(test))]
    pub fn key(index: usize) -> *const u16 {
        [
            w!("AutoUpdateDisabled"),
            w!("LastUpdateCheck"),
            w!("RequestAdmin"),
            w!("PortableSession"),
            w!("AutoBackupEnabled"),
            w!("BackupBeforeUpdateFailed"),
        ][index]
    }
    pub fn read(index: usize) -> u64 {
        #[cfg(test)]
        {
            VALUES.get()[index]
        }
        #[cfg(not(test))]
        unsafe {
            let mut value = 0u64;
            let result = RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\GoViet"),
                key(index),
                RRF_RT_REG_QWORD,
                null_mut(),
                (&mut value as *mut u64).cast(),
                &mut 8,
            );
            match result {
                0 => value,
                2 => 0,
                _ => u64::from(index == DISABLED),
            }
        }
    }
    pub fn save(index: usize, value: u64) -> bool {
        #[cfg(test)]
        {
            let mut values = VALUES.get();
            values[index] = value;
            VALUES.set(values);
            !matches!(index, DISABLED | ADMIN | PORTABLE) || super::saved(true)
        }
        #[cfg(not(test))]
        {
            let ok = set(key(index), REG_QWORD, &value.to_le_bytes());
            if matches!(index, DISABLED | ADMIN | PORTABLE) {
                super::saved(ok)
            } else {
                ok
            }
        }
    }
}
// Save locations are local to this account and deliberately excluded from
// the transferable Profile. The input method never needs to load them.
#[allow(dead_code)]
pub mod save_folders {
    #[cfg(not(test))]
    use super::*;
    use std::path::{Path, PathBuf};
    #[derive(Clone, Copy, Debug)]
    pub enum Format {
        Backup,
        Txt,
    }

    #[cfg(test)]
    thread_local! {static DIRS:std::cell::RefCell<[Option<PathBuf>;2]>=const{std::cell::RefCell::new([None,None])};}
    #[cfg(test)]
    thread_local! {static EXPORT_NAME:std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
    #[cfg(test)]
    thread_local! {static AUTO_PATH:std::cell::RefCell<Option<PathBuf>>=const{std::cell::RefCell::new(None)};}
    pub fn auto_path() -> Option<PathBuf> {
        #[cfg(test)]
        {
            AUTO_PATH.with(|p| p.borrow().clone())
        }
        #[cfg(not(test))]
        {
            Format::read_path(w!("AutoBackupPath"))
        }
    }
    pub fn save_auto_path(path: &Path) -> bool {
        #[cfg(test)]
        {
            AUTO_PATH.replace(Some(path.to_owned()));
            true
        }
        #[cfg(not(test))]
        {
            store(w!("AutoBackupPath"), path)
        }
    }
    #[cfg(not(test))]
    fn store(key: *const u16, path: &Path) -> bool {
        use std::os::windows::ffi::OsStrExt;
        let bytes: Vec<_> = path
            .as_os_str()
            .encode_wide()
            .chain(Some(0))
            .flat_map(u16::to_le_bytes)
            .collect();
        set(key, REG_SZ, &bytes)
    }
    #[cfg(test)]
    pub fn reset() {
        AUTO_PATH.replace(None);
        EXPORT_NAME.replace(None);
        DIRS.with(|dirs| dirs.replace([None, None]));
    }

    impl Format {
        #[cfg(not(test))]
        pub(super) fn key(self) -> *const u16 {
            match self {
                Self::Backup => w!("LastBackupFolder"),
                Self::Txt => w!("LastExportFolder"),
            }
        }
        #[cfg(not(test))]
        fn saved(self) -> Option<PathBuf> {
            Self::read_path(self.key())
        }
        #[cfg(not(test))]
        fn read_path(key: *const u16) -> Option<PathBuf> {
            use std::os::windows::ffi::OsStringExt;
            let mut size = 0;
            unsafe {
                let read = |buffer: *mut std::ffi::c_void, n: &mut u32| {
                    RegGetValueW(
                        HKEY_CURRENT_USER,
                        w!("Software\\GoViet"),
                        key,
                        RRF_RT_REG_SZ,
                        null_mut(),
                        buffer,
                        n,
                    )
                };
                if read(null_mut(), &mut size) != 0 || !(4..=65536).contains(&size) || size % 2 != 0
                {
                    return None;
                }
                let mut buf = vec![0u16; (size / 2) as usize];
                if read(buf.as_mut_ptr().cast(), &mut size) != 0 {
                    return None;
                }
                let n = buf.iter().position(|&c| c == 0)?;
                Some(std::ffi::OsString::from_wide(&buf[..n]).into())
            }
        }
        #[cfg(test)]
        fn saved(self) -> Option<PathBuf> {
            DIRS.with(|dirs| dirs.borrow()[self as usize].clone())
        }

        pub fn initial(self) -> Option<PathBuf> {
            self.saved()
                .filter(|p| p.is_absolute() && std::fs::read_dir(p).is_ok())
                .or_else(|| {
                    std::env::current_exe()
                        .ok()?
                        .parent()
                        .map(Path::to_owned)
                        .filter(|p| std::fs::read_dir(p).is_ok())
                })
        }
        pub fn export_name() -> String {
            #[cfg(test)]
            let name = EXPORT_NAME.with(|v| v.borrow().clone());
            #[cfg(not(test))]
            let name = Self::read_path(w!("LastExportName"));
            name.filter(|p| {
                p.file_name() == Some(p.as_os_str())
                    && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"))
            })
            .and_then(|p| p.into_os_string().into_string().ok())
            .filter(|s| !s.contains(':'))
            .unwrap_or_else(|| "Go-tat.txt".to_string())
        }
        pub fn remember(self, file: &Path) {
            let Ok(full) = std::path::absolute(file) else {
                return;
            };
            let Some(dir) = full.parent() else { return };
            #[cfg(test)]
            {
                DIRS.with(|dirs| dirs.borrow_mut()[self as usize] = Some(dir.to_owned()));
                if matches!(self, Self::Txt) {
                    EXPORT_NAME.replace(full.file_name().map(PathBuf::from));
                }
            }
            #[cfg(not(test))]
            {
                if store(self.key(), dir) && matches!(self, Self::Txt) {
                    if let Some(name) = full.file_name() {
                        store(w!("LastExportName"), Path::new(name));
                    }
                }
            }
        }
    }
}

#[allow(dead_code)]
pub fn clear() -> bool {
    clear_input_cache();
    #[cfg(test)]
    {
        save_folders::reset();
        local::save(local::DISABLED, 0);
        local::save(local::LAST, 0);
        local::save(local::ADMIN, 0);
        local::save(local::PORTABLE, 0);
        local::save(local::AUTO_BACKUP, 0);
        local::save(local::UPDATE_WARNING, 0);
        true
    }
    #[cfg(not(test))]
    {
        [
            w!("Features"),
            w!("ShortcutsV1"),
            w!("Abbreviations"),
            w!("ChoicesLex1"),
            local::key(local::DISABLED),
            local::key(local::LAST),
            local::key(local::ADMIN),
            local::key(local::PORTABLE),
            local::key(local::AUTO_BACKUP),
            local::key(local::UPDATE_WARNING),
            w!("AutoBackupPath"),
            save_folders::Format::Backup.key(),
            save_folders::Format::Txt.key(),
            w!("LastExportName"),
        ]
        .into_iter()
        .all(erase_value)
    }
}
pub fn learn(word: &str, flags: u32) {
    if flags & smart::PERSONAL == 0 {
        return;
    }
    let id = smart::word_id(word);
    if id == 0 {
        return;
    }
    let mut data = counts();
    if data[id] == 255 {
        for n in &mut data {
            *n /= 2;
        }
    }
    data[id] += 1;
    save_counts(&data);
}
pub fn suggestions(left: &str, flags: u32) -> Vec<smart::Edit> {
    let mut options = smart::suggestions(left, flags);
    if flags & smart::PERSONAL != 0 && options.len() > 1 {
        cached(|s| {
            let data = s.learned.get_or_insert_with(counts);
            options.sort_by_key(|e| std::cmp::Reverse(data[smart::word_id(&e.new)]));
        });
    }
    options
}
#[test]
fn preferences() {
    let flags = smart::ALL;
    let s = "Hôm nay trời ";
    let baseline = suggestions(s, flags);
    learn(&baseline[1].new, flags & !smart::PERSONAL);
    assert_eq!(suggestions(s, flags), baseline);
    learn(&baseline[1].new, flags);
    assert_eq!(suggestions(s, flags)[0], baseline[1]);
    assert_eq!(suggestions(s, flags & !smart::PERSONAL), baseline);
    assert!(save_counts(&vec![0; smart::dictionary_len()]));
    assert_eq!(suggestions(s, flags), baseline);
}

#[test]
fn updated_shortcuts_replace_cached_entries() {
    assert!(save_macros("ddc=phím\nđc=được"));
    assert_eq!(expansion("đc", "ddc").unwrap().0.new, "được");
    assert!(save_macros("ddc=địa chỉ"));
    assert_eq!(expansion("đc", "ddc").unwrap().0.new, "địa chỉ");
    assert!(save_macros(""));
    assert!(expansion("đc", "ddc").is_none());
    clear_input_cache();
}
