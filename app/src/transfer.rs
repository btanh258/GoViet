use super::*;
use settings::save_folders::Format;
use std::{
    fs,
    io::{Cursor, Read, Write},
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
};
use telex::{smart, typing};
use windows_sys::Win32::Storage::FileSystem::*;
type Outcome<T> = Result<T, String>;
#[derive(Debug, PartialEq)]
struct Profile {
    flags: u32,
    keys: shortcuts::Bindings,
    counts: Vec<u8>,
    table: String,
}
impl Profile {
    fn current() -> Self {
        Self {
            flags: assist::FLAGS.get(),
            keys: panels::BINDINGS.get(),
            counts: settings::counts(),
            table: settings::macros(),
        }
    }
    fn save(&self) -> bool {
        settings::save_counts(&self.counts)
            && settings::save_macros(&self.table)
            && shortcuts::save(&self.keys)
            && settings::write(self.flags)
    }
    fn encode(&self) -> String {
        let keys = self
            .keys
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let counts = self
            .counts
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(",");
        format!("GoViet/1\n{}\n{keys}\n{counts}\n{}", self.flags, self.table)
    }
    fn parse(text: &str) -> Outcome<Self> {
        let err = ui(
            "Cấu hình không hợp lệ hoặc khác phiên bản.",
            "This configuration is invalid or incompatible.",
        );
        let mut parts = text.splitn(5, '\n');
        if parts.next() != Some("GoViet/1") {
            return Err(err.into());
        }
        let flags = parts.next().ok_or(err)?.parse::<u32>().map_err(|_| err)?;
        let keys: shortcuts::Bindings = parts
            .next()
            .ok_or(err)?
            .split(',')
            .map(str::parse::<u16>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| err)?
            .try_into()
            .map_err(|_| err)?;
        if flags & !(smart::ALL | smart::LEGACY) != 0 || !shortcuts::valid(&keys) {
            return Err(err.into());
        }
        let counts = parts
            .next()
            .ok_or(err)?
            .split(',')
            .map(str::parse::<u8>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| err)?;
        if counts.len() != smart::dictionary_len() || counts[0] != 0 {
            return Err(err.into());
        }
        let table = parts.next().ok_or(err)?.to_owned();
        typing::validate_localized(&table, english_ui())?;
        Ok(Self {
            flags: flags & smart::ALL,
            keys,
            table,
            counts,
        })
    }
}
fn bundle(profile: &Profile, exe: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let config = profile.encode();
    for (name, bytes) in [
        ("GoViet.exe", exe),
        ("GoViet.cfg", config.as_bytes()),
        ("Go-tat.txt", profile.table.as_bytes()),
        (
            "Huong-dan.txt",
            include_bytes!("../../dist/Huong-dan.txt").as_slice(),
        ),
        (
            "Guide-English.txt",
            include_bytes!("../../dist/Guide-English.txt").as_slice(),
        ),
        (
            "Nguon-du-lieu.txt",
            include_bytes!("../../dist/Nguon-du-lieu.txt").as_slice(),
        ),
    ] {
        zip.start_file(name, opts)?;
        zip.write_all(bytes)?;
    }
    Ok(zip.finish()?.into_inner())
}
fn decode(data: &[u8]) -> Outcome<Profile> {
    let err = ui(
        "Chọn đúng ZIP tạo bằng nút Sao lưu của Gõ Việt.",
        "Choose a backup ZIP created by Gõ Việt.",
    );
    if data.len() > 32 * 1024 * 1024 {
        return Err(err.into());
    }
    let mut zip = zip::ZipArchive::new(Cursor::new(data)).map_err(|_| err)?;
    let entry = zip.by_name("GoViet.cfg").map_err(|_| err)?;
    if entry.size() > 49152 || entry.compression() != zip::CompressionMethod::Stored {
        return Err(err.into());
    }
    let mut text = String::new();
    entry
        .take(49153)
        .read_to_string(&mut text)
        .map_err(|_| err)?;
    if text.len() > 49152 {
        return Err(err.into());
    }
    Profile::parse(&text)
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
        (true, Format::Zip) => (
            ui("Sao lưu Gõ Việt", "Back up Gõ Việt"),
            "zip",
            "GoViet-Sao-luu.zip",
        ),
        (false, Format::Txt) => (ui("Nhập bảng gõ tắt", "Import text expansions"), "txt", ""),
        _ => (ui("Khôi phục Gõ Việt", "Restore Gõ Việt"), "zip", ""),
    };
    let initial = format.initial();
    popup::file(h, title, ext, file, initial)
}
pub unsafe fn backup(h: HWND) -> Outcome<()> {
    let Some(path) = choose(h, true, Format::Zip) else {
        return Ok(());
    };
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
    {
        return Err(ui(
            "Hãy lưu với đuôi .zip.",
            "Save the file with a .zip extension.",
        )
        .into());
    }
    let executable = std::env::current_exe()
        .and_then(fs::read)
        .map_err(|e| e.to_string())?;
    let profile = Profile::current();
    let bytes = bundle(&profile, &executable).map_err(|e| e.to_string())?;
    if decode(&bytes)? != profile {
        return Err(ui(
            "Không kiểm tra được bản sao lưu.",
            "Could not verify the backup.",
        )
        .into());
    }
    write_file(&path, &bytes, Format::Zip)?;
    notice(h,ui("Đã sao lưu ứng dụng, bảng Go-tat.txt và cấu hình. Trên máy mới, giải nén để mở GoViet.exe rồi chọn Khôi phục và chọn ZIP gốc.","The app, Go-tat.txt and preferences were backed up. On the new PC, unzip the archive, run GoViet.exe, click Restore and select the original ZIP."));
    Ok(())
}
fn write_file(path: &Path, bytes: &[u8], format: Format) -> Outcome<()> {
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut output = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    let result = output.write_all(bytes).and_then(|_| output.sync_all());
    drop(output);
    if let Err(e) = result.and_then(|_| fs::rename(&temp, path)) {
        let _ = fs::remove_file(temp);
        return Err(e.to_string());
    }
    format.remember(path);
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
    let Some(path) = choose(h, false, Format::Zip) else {
        return Ok(());
    };
    let mut data = Vec::new();
    fs::File::open(path)
        .and_then(|f| f.take(32 * 1024 * 1024 + 1).read_to_end(&mut data))
        .map_err(|e| e.to_string())?;
    let profile = decode(&data)?;
    if !popup::confirm(h,ui("Khôi phục Gõ Việt","Restore Gõ Việt"),&ui_format!("Thay các tùy chọn, phím tắt, dữ liệu cá nhân hóa và bảng gõ tắt hiện tại bằng bản sao lưu có {} dòng? Bản nháp và trạng thái cài đặt Windows vẫn giữ nguyên.","Replace preferences, shortcuts, learned data and expansions using this backup with {} rows? Your draft and Windows installation will be kept.",profile.table.lines().count()),ui("Khôi phục","Restore")){return Ok(())}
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
    options::reload(h);
    notice(
        h,
        if INSTALLED.get() {
            ui(
                "Đã khôi phục thiết lập. Chọn Gõ Việt bằng Win + Space để gõ.",
                "Preferences restored. Use Win + Space to select Gõ Việt.",
            )
        } else {
            ui("Đã khôi phục thiết lập. Để gõ trong ứng dụng khác, bật Portable với ENG (US) hoặc cài bộ gõ Windows.","Preferences restored. Start Portable with ENG (US) or install the Windows input method to type in other apps.")
        },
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
        // Stable update identity, independent of the Windows keyboard name.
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
    assert!(decode(&bundle(&profile, b"MZ").unwrap()).unwrap() == profile);
    println!("{} rows parsed and verified", table.lines().count());
}
#[test]
fn roundtrip() {
    let mut p = Profile::current();
    p.counts[12] = 3;
    p.keys[0] = 115;
    p.flags |= smart::PERSONAL | smart::VNI | smart::UI_EN | smart::JOINED | smart::DARK;
    p.table = "ct=công ty\r\nng=người\r\ndc=khác\r\nđc=được".into();
    let mut old = Profile::current();
    old.flags = smart::LEGACY;
    assert_eq!(Profile::parse(&old.encode()).unwrap().flags, 0);
    let mut system = Profile::current();
    system.flags = (p.flags & !smart::THEME_MASK) | smart::SYSTEM_THEME;
    assert_eq!(decode(&bundle(&system, b"MZ").unwrap()).unwrap(), system);
    let bytes = bundle(&p, b"MZ").unwrap();
    assert_eq!(decode(&bytes).unwrap(), p);
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes.as_slice())).unwrap();
    let mut txt = Vec::new();
    zip.by_name("Go-tat.txt")
        .unwrap()
        .read_to_end(&mut txt)
        .unwrap();
    assert_eq!(parse_table(&txt).unwrap(), p.table);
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
    assert!(decode(b"garbage").is_err());
    assert!(Profile::parse("GoViet/1\n1000\n1,2,3\n").is_err());
    assert!(version(&std::env::current_exe().unwrap()).is_some());
}

#[test]
fn save_folder_history() {
    use Format::{Txt, Zip};
    let exe_dir = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    settings::save_folders::reset();
    for kind in [Zip, Txt] {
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
    let backup = root.join("bản sao.zip");
    let txt = exports.join("mã.txt");
    let profile = Profile::current().encode();
    assert_eq!(Format::export_name(), "Go-tat.txt");
    write_file(&backup, b"sample", Zip).unwrap();
    assert_eq!(Zip.initial().as_ref(), Some(&root));
    assert_eq!(Txt.initial().as_ref(), Some(&exe_dir));
    write_file(&txt, b"ct=test", Txt).unwrap();
    assert_eq!(Txt.initial().as_ref(), Some(&exports));
    assert_eq!(Zip.initial().as_ref(), Some(&root));
    assert_eq!(profile, Profile::current().encode());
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
    assert!(write_file(&root.join("missing").join("other.zip"), b"", Zip).is_err());
    assert_eq!(Zip.initial().as_ref(), Some(&root));
    fs::remove_file(&txt).unwrap();
    fs::remove_dir(&exports).unwrap();
    assert_eq!(Txt.initial().as_ref(), Some(&exe_dir));
    assert!(settings::clear());
    assert_eq!(Format::export_name(), "Go-tat.txt");
    assert_eq!(Zip.initial().as_ref(), Some(&exe_dir));
    fs::remove_file(backup).unwrap();
    fs::remove_dir(root).unwrap();
}
