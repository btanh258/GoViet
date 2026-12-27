use super::*;
mod archive;
pub mod auto;
use archive::Archive;
use settings::save_folders::Format;
use std::{
    fs,
    io::{Read, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
#[cfg(test)]
use telex::smart;
use telex::typing;
use windows_sys::Win32::Storage::FileSystem::*;
pub const BACKUP_NAME: &str = "GoViet.gvbackup";
type Outcome<T> = Result<T, String>;
#[derive(Debug, PartialEq)]
struct Profile {
    flags: u32,
    keys: shortcuts::Bindings,
    table: String,
}
impl Profile {
    fn current() -> Self {
        Self {
            flags: settings::read(),
            keys: shortcuts::read(),
            table: settings::macros(),
        }
    }
    fn save(&self) -> bool {
        settings::save_macros(&self.table)
            && shortcuts::save(&self.keys)
            && settings::write(self.flags)
    }
    fn validated(self) -> Outcome<Self> {
        if self.flags & !settings::ALL != 0
            || (self.flags & settings::PALETTE).count_ones() > 1
            || !shortcuts::valid(&self.keys)
        {
            return Err(ui(
                "Cấu hình không hợp lệ hoặc khác phiên bản.",
                "Invalid or incompatible preferences.",
            )
            .into());
        }
        typing::validate_localized(&self.table, english_ui())?;
        Ok(self)
    }
}
unsafe fn choose(h: HWND, save: bool, format: Format) -> Option<PathBuf> {
    let export_name;
    let (title, ext, file) = match (save, format) {
        (true, Format::Txt) => (
            ui("Xuất bảng gõ tắt", "Export text expansions"),
            "txt",
            {
                export_name = Format::export_name();
                export_name.as_str()
            },
        ),
        (true, Format::Backup) => (
            ui("Sao lưu Gõ Việt", "Back up Gõ Việt"),
            "gvbackup",
            BACKUP_NAME,
        ),
        (false, Format::Txt) => (ui("Nhập bảng gõ tắt", "Import text expansions"), "txt", ""),
        _ => (ui("Khôi phục Gõ Việt", "Restore Gõ Việt"), "gvbackup", ""),
    };
    let initial = if matches!(format, Format::Backup) && auto::enabled() {
        settings::save_folders::auto_path()
            .and_then(|p| p.parent().filter(|dir| dir.is_dir()).map(Path::to_owned))
    } else {
        None
    }
    .or_else(|| format.initial());
    popup::file(h, title, ext, file, initial)
}
pub unsafe fn backup(h: HWND) -> Outcome<()> {
    let Some(path) = choose(h, true, Format::Backup) else {
        return Ok(());
    };
    auto::manual(h, &path)?;
    notice(h,ui("Đã sao lưu dữ liệu. Trên máy mới, mở Gõ Việt, chọn Khôi phục rồi chọn tệp .gvbackup.","Data saved. On the new PC, open Gõ Việt, choose Restore and select the .gvbackup file."));
    Ok(())
}
fn check_destination(path: &Path) -> Outcome<()> {
    use std::path::{Component, Prefix};
    if !path.is_absolute()
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gvbackup"))
        || path.components().any(|part| match part {
            Component::Prefix(p) => !matches!(
                p.kind(),
                Prefix::Disk(_)
                    | Prefix::UNC(..)
                    | Prefix::VerbatimDisk(_)
                    | Prefix::VerbatimUNC(..)
            ),
            Component::Normal(name) => name.as_encoded_bytes().contains(&b':'),
            _ => false,
        })
    {
        return Err(ui(
            "Chọn đường dẫn đầy đủ tới tệp .gvbackup.",
            "Choose a full path to a .gvbackup file.",
        )
        .into());
    }
    Ok(())
}
fn write_file(path: &Path, bytes: &[u8], format: Format) -> Outcome<()> {
    atomic_write(path, bytes, true)?;
    format.remember(path);
    Ok(())
}
fn atomic_write(path: &Path, bytes: &[u8], replace: bool) -> Outcome<()> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let temp = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let mut output = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    let result = output.write_all(bytes).and_then(|_| output.sync_all());
    drop(output);
    let commit = || {
        if replace {
            return fs::rename(&temp, path);
        }
        // An old auto-backup preference never authorized replacing a different file.
        let wide_path = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
        if unsafe { MoveFileW(wide_path(&temp).as_ptr(), wide_path(path).as_ptr()) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    };
    if let Err(e) = result.and_then(|_| commit()) {
        let _ = fs::remove_file(temp);
        return Err(e.to_string());
    }
    Ok(())
}
fn parse_table(data: &[u8]) -> Outcome<String> {
    let text = std::str::from_utf8(data)
        .map_err(|_| ui("Hãy lưu TXT bằng UTF-8.", "Save the TXT file as UTF-8."))?
        .trim_start_matches('\u{feff}');
    let mut rows = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let (k, v) = line.split_once('=').ok_or_else(|| {
            ui_format!(
                "Dòng {} thiếu dấu bằng. Ví dụ ct=công ty.",
                "Line {} needs an equals sign, for example ct=công ty.",
                i + 1
            )
        })?;
        rows.push(format!("{}={}", k.trim(), v.trim()));
    }
    let table = rows.join("\r\n");
    typing::validate_localized(&table, english_ui())?;
    Ok(table)
}
pub unsafe fn import_txt(h: HWND) -> Outcome<Option<String>> {
    let Some(path) = choose(h, false, Format::Txt) else {
        return Ok(None);
    };
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(65537).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    if data.len() > 65536 {
        return Err(ui(
            "Chọn tệp TXT nhỏ hơn 64 KiB.",
            "Choose a TXT file smaller than 64 KiB.",
        )
        .into());
    }
    let table = parse_table(&data)?;
    if table.is_empty() {
        return Err(ui(
            "Tệp không có mã gõ tắt nào.",
            "No shortcuts found in this file.",
        )
        .into());
    }
    let msg=ui_format!("Đã đọc {} mã. Thay bảng đang sửa, kể cả các hàng chưa lưu? Xác nhận sẽ tự lưu toàn bộ bảng mới.","Found {} shortcuts. Replace the current table, including unfinished rows? The new table will be saved immediately.",table.lines().count());
    Ok(popup::confirm(
        h,
        ui("Nhập bảng gõ tắt", "Import text expansions"),
        &msg,
        ui("Thay bảng", "Replace"),
    )
    .then_some(table))
}
pub unsafe fn export_txt(h: HWND, table: &str) -> Outcome<()> {
    let Some(path) = choose(h, true, Format::Txt) else {
        return Ok(());
    };
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"))
    {
        return Err(ui(
            "Hãy lưu với đuôi .txt.",
            "Save the file with a .txt extension.",
        )
        .into());
    }
    write_file(&path, table.as_bytes(), Format::Txt)?;
    notice(
        h,
        &ui_format!(
            "Đã xuất {} mã ra TXT UTF-8.",
            "Exported {} shortcuts to a UTF-8 TXT file.",
            table.lines().count()
        ),
    );
    Ok(())
}
pub unsafe fn restore(h: HWND) -> Outcome<()> {
    let Some(path) = choose(h, false, Format::Backup) else {
        return Ok(());
    };
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(archive::MAX_FILE + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    let Archive { profile, system } = Archive::unpack(&data)?;
    if !popup::confirm(h,ui("Khôi phục Gõ Việt","Restore Gõ Việt"),&ui_format!("Thay các tùy chọn, phím tắt và bảng gõ tắt hiện tại bằng bản sao lưu có {} dòng? Bản nháp vẫn được giữ.","Replace preferences, shortcuts and expansions using this backup with {} rows? Your draft will be kept.",profile.table.lines().count()),ui("Khôi phục","Restore")){return Ok(())}
    let apply = popup::confirm(
        h,
        ui("Thiết lập trên máy này", "Settings on this PC"),
        &system.description(),
        ui("Áp dụng", "Apply"),
    );
    let old = Profile::current();
    if !profile.save() {
        if !old.save() {
            return Err(ui(
                "Chỉ lưu được một phần. Hãy kiểm tra quyền ghi thiết lập.",
                "Only some preferences could be saved. Check write permissions.",
            )
            .into());
        }
        return Err(ui(
            "Chưa lưu được. Đã giữ cấu hình cũ.",
            "Could not save. Previous preferences retained.",
        )
        .into());
    }
    assist::FLAGS.set(profile.flags);
    panels::BINDINGS.set(profile.keys);
    let result = if apply { system.apply(h) } else { Ok(()) };
    options::reload(h);
    result?;
    if apply {
        system.activate(h)?;
        if IsWindow(h) == 0 {
            return Ok(());
        }
    }
    notice(
        h,
        ui(
            "Đã khôi phục và áp dụng thiết lập.",
            "Preferences restored and applied.",
        ),
    );
    Ok(())
}
pub(super) fn version(path: &Path) -> Option<(u32, u32)> {
    let path = path
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if !(1..=1024 * 1024).contains(&size) {
            return None;
        }
        let mut data = vec![0u32; size.div_ceil(4) as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut v = null_mut();
        let mut len = 0;
        if VerQueryValueW(data.as_ptr().cast(), w!("\\"), &mut v, &mut len) == 0
            || len < size_of::<VS_FIXEDFILEINFO>() as u32
        {
            return None;
        }
        let info = v.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        // Stable update identity, independent of the display name.
        let label = "Gõ Việt Telex"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        if !std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), size as usize)
            .windows(label.len())
            .any(|w| w == label)
        {
            return None;
        }
        Some((info.dwProductVersionMS, info.dwProductVersionLS))
    }
}
#[test]
#[ignore = "reads a local UTF-8 expansion table without importing preferences"]
fn validate_local_table() {
    let bytes = fs::read(std::env::var_os("GOVIET_TEST_TABLE").unwrap()).unwrap();
    let table = parse_table(&bytes).expect("invalid expansion table");
    assert!(settings::save_macros(&table));
    let profile = Profile::current();
    assert!(profile.table == table);
    assert_eq!(
        Archive::unpack(&Archive::current().pack().unwrap())
            .unwrap()
            .profile,
        profile
    );
    println!("{} rows parsed and verified", table.lines().count());
}
#[test]
fn roundtrip() {
    let mut p = Profile::current();
    p.keys[shortcuts::COPY_ALL] = 115;
    p.flags |= smart::VNI | smart::UI_EN | smart::JOINED | smart::DARK;
    p.table = "ct=công ty\r\nng=người\r\ndc=khác\r\nđc=được".into();
    let mut example = Archive::current();
    example.profile = p;
    for flags in [
        example.profile.flags,
        (example.profile.flags & !smart::THEME_MASK) | smart::SYSTEM_THEME,
    ] {
        example.profile.flags = flags;
        assert_eq!(Archive::unpack(&example.pack().unwrap()).unwrap(), example);
    }
    for style in settings::STYLES {
        example.profile.flags = (example.profile.flags & !settings::PALETTE) | style;
        assert_eq!(Archive::unpack(&example.pack().unwrap()).unwrap(), example);
    }
    let input = "\u{feff}ct = công ty\n vd=Ví dụ, \"a=b\" \n";
    let normalized = "ct=công ty\r\nvd=Ví dụ, \"a=b\"";
    assert_eq!(parse_table(input.as_bytes()).unwrap(), normalized);
    assert_eq!(
        parse_table("dc=được\nĐc = Được".as_bytes()).unwrap(),
        "dc=được\r\nĐc=Được"
    );
    assert!(parse_table("đc=được\nĐC=khác".as_bytes()).is_err());
    assert!(parse_table(b"a=one\nA=two").is_err());
    assert!(parse_table(b"broken").is_err());
    let path = std::env::temp_dir().join(format!(
        "goviet-txt-{}-{}.txt",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    write_file(&path, normalized.as_bytes(), Format::Txt).unwrap();
    assert_eq!(parse_table(&fs::read(&path).unwrap()).unwrap(), normalized);
    fs::remove_file(path).unwrap();
    assert!(Archive::unpack(b"garbage").is_err());
    assert!(Archive::unpack(b"PK\x03\x04").is_err());
    assert!(version(&std::env::current_exe().unwrap()).is_some());
}

#[test]
fn save_folder_history() {
    use Format::{Backup, Txt};
    let exe_dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    settings::save_folders::reset();
    for kind in [Backup, Txt] {
        assert_eq!(kind.initial().as_ref(), Some(&exe_dir));
    }
    let root = std::env::temp_dir().join(format!(
        "go-viet-dir-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let exports = root.join("Gõ tắt tiếng Việt");
    fs::create_dir(&exports).unwrap();
    let backup = root.join("bản sao.gvbackup");
    let txt = exports.join("mã.txt");
    let profile = Archive::current().pack().unwrap();
    assert_eq!(Format::export_name(), "Go-tat.txt");
    write_file(&backup, b"sample", Backup).unwrap();
    assert_eq!(Backup.initial().as_ref(), Some(&root));
    assert_eq!(Txt.initial().as_ref(), Some(&exe_dir));
    write_file(&txt, b"ct=test", Txt).unwrap();
    assert_eq!(Txt.initial().as_ref(), Some(&exports));
    assert_eq!(Backup.initial().as_ref(), Some(&root));
    assert_eq!(profile, Archive::current().pack().unwrap());
    assert_eq!(Format::export_name(), "mã.txt");
    assert!(write_file(&root.join("missing").join("other.txt"), b"", Txt).is_err());
    assert_eq!(Format::export_name(), "mã.txt");
    // Test file dialogs close via WM_CLOSE without choosing an output.
    unsafe {
        assert!(choose(null_mut(), true, Txt).is_none());
        assert!(choose(null_mut(), false, Txt).is_none());
        assert_eq!(Format::export_name(), "mã.txt");
    }
    assert_eq!(Txt.initial().as_ref(), Some(&exports));
    assert!(write_file(&root.join("missing").join("other.gvbackup"), b"", Backup).is_err());
    assert_eq!(Backup.initial().as_ref(), Some(&root));
    fs::remove_file(&txt).unwrap();
    fs::remove_dir(&exports).unwrap();
    assert_eq!(Txt.initial().as_ref(), Some(&exe_dir));
    assert!(settings::clear());
    assert_eq!(Format::export_name(), "Go-tat.txt");
    assert_eq!(Backup.initial().as_ref(), Some(&exe_dir));
    fs::remove_file(backup).unwrap();
    fs::remove_dir(root).unwrap();
}
