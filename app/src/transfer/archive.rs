use super::*;
use settings::local;
use startup::Mode;

const HEADER: &[u8] = b"GVB\x01";
pub(super) const MAX_FILE: u64 = 65536;
const LIMIT: usize = 49_152;
fn invalid() -> String {
    ui(
        "Tệp sao lưu bị hỏng hoặc khác phiên bản.",
        "Damaged or incompatible backup.",
    )
    .into()
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub(super) struct System {
    admin: bool,
    login: Mode,
    portable: u8,
    updates: bool,
}
impl System {
    fn current() -> Self {
        Self {
            admin: startup::admin_requested(),
            login: startup::load(),
            portable: local::read(local::PORTABLE).min(2) as u8,
            updates: local::read(local::DISABLED) == 0,
        }
    }
    // Startup modes depend on which keyboard is installed on the destination.
    fn compatible(self, installed: bool) -> Option<Mode> {
        match (self.login, installed) {
            (Mode::Portable, true) | (Mode::Tray, false) => None,
            _ => Some(self.login),
        }
    }
    pub(super) fn description(self, installed: bool) -> String {
        let yes = ui("Bật", "On");
        let no = ui("Tắt", "Off");
        let skip = ui("Bỏ qua", "Skipped");
        let admin = if self.admin { yes } else { no };
        let updates = if self.updates { yes } else { no };
        let login = match self.compatible(installed) {
            Some(Mode::Tray) => ui("Mở ở khay", "Tray"),
            Some(Mode::Portable) => "Portable",
            Some(Mode::Off) => no,
            None => skip,
        };
        let portable = match (installed, self.portable) {
            (true, _) => skip,
            (_, 1) => yes,
            (_, 2) => no,
            _ => ui("Theo khởi động", "Follow startup"),
        };
        ui_format!("Quyền quản trị · {admin}\nKhởi động cùng Windows · {login}\nPortable · {portable}\nTự động cập nhật · {updates}\n\nQuyền và Portable áp dụng từ lần mở sau. Chọn Hủy để chỉ khôi phục dữ liệu và giữ thiết lập hệ thống hiện tại.","Administrator prompts · {admin}\nWindows startup · {login}\nPortable · {portable}\nAutomatic updates · {updates}\n\nAdmin and Portable apply on next launch. Cancel to restore data only and keep current system settings.")
    }
    pub(super) unsafe fn apply(self, h: HWND) -> Outcome<()> {
        let installed = INSTALLED.get();
        let mut ok = true;
        if let Some(login) = self.compatible(installed) {
            ok &= startup::save(login);
        }
        if !installed {
            ok &= local::save(local::PORTABLE, self.portable.into());
        }
        ok &= local::save(local::ADMIN, self.admin.into());
        if self.updates != updater::enabled() {
            ok &= updater::toggle(h).is_ok();
        }
        if !ok {
            return Err(ui("Đã khôi phục dữ liệu. Một số tùy chọn hệ thống chưa lưu được. Hãy kiểm tra Cài đặt.","Data restored. Some system preferences could not be saved. Please check Settings.").into());
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
pub(super) struct Archive {
    pub profile: Profile,
    pub system: System,
}
impl Archive {
    pub fn current() -> Self {
        Self {
            profile: Profile::current(),
            system: System::current(),
        }
    }
    // All numbers are little-endian. The zlib checksum covers every preference.
    // Omit the unused zero tail of the dictionary, retaining its versioned size.
    pub fn pack(&self) -> Outcome<Vec<u8>> {
        let p = &self.profile;
        let sys = self.system;
        let mut raw = vec![
            sys.admin.into(),
            match sys.login {
                Mode::Off => 0,
                Mode::Tray => 1,
                Mode::Portable => 2,
            },
            sys.portable,
            sys.updates.into(),
        ];
        raw.extend(p.flags.to_le_bytes());
        for k in p.keys {
            raw.extend(k.to_le_bytes());
        }
        let n = p.counts.iter().rposition(|&v| v != 0).map_or(0, |i| i + 1);
        raw.extend((p.counts.len() as u32).to_le_bytes());
        raw.extend((n as u32).to_le_bytes());
        raw.extend(&p.counts[..n]);
        raw.extend(p.table.as_bytes());
        if raw.len() > LIMIT {
            return Err(invalid());
        }
        let mut data = HEADER.to_vec();
        data.extend(miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9));
        if Self::unpack(&data)? != *self {
            return Err(invalid());
        }
        Ok(data)
    }
    pub fn unpack(bytes: &[u8]) -> Outcome<Self> {
        let compressed = bytes
            .strip_prefix(HEADER)
            .filter(|_| bytes.len() <= MAX_FILE as usize)
            .ok_or_else(invalid)?;
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(compressed, LIMIT)
            .map_err(|_| invalid())?;
        let mut data = raw.as_slice();
        fn take<const N: usize>(s: &mut &[u8]) -> Outcome<[u8; N]> {
            let (a, b) = s.split_first_chunk().ok_or_else(invalid)?;
            *s = b;
            Ok(*a)
        }
        let [admin, login, portable, updates] = take(&mut data)?;
        if admin > 1 || portable > 2 || updates > 1 {
            return Err(invalid());
        }
        let login = match login {
            0 => Mode::Off,
            1 => Mode::Tray,
            2 => Mode::Portable,
            _ => return Err(invalid()),
        };
        let flags = u32::from_le_bytes(take(&mut data)?);
        let mut keys = shortcuts::DEFAULT;
        for key in &mut keys {
            *key = u16::from_le_bytes(take(&mut data)?);
        }
        let size = u32::from_le_bytes(take(&mut data)?) as usize;
        let n = u32::from_le_bytes(take(&mut data)?) as usize;
        if size != smart::dictionary_len() || n > size {
            return Err(invalid());
        }
        let (counts, text) = data.split_at_checked(n).ok_or_else(invalid)?;
        let mut counts = counts.to_vec();
        counts.resize(size, 0);
        let table = std::str::from_utf8(text).map_err(|_| invalid())?.to_owned();
        let profile = Profile {
            flags,
            keys,
            counts,
            table,
        }
        .validated()?;
        Ok(Self {
            profile,
            system: System {
                admin: admin != 0,
                login,
                portable,
                updates: updates != 0,
            },
        })
    }
}

#[test]
fn compact_roundtrip() {
    let mut a = Archive::current();
    let small = a.pack().unwrap();
    a.profile.counts[10] = 12;
    a.profile.table = "đc=được\r\nct=công ty".into();
    a.system = System {
        admin: true,
        login: Mode::Portable,
        portable: 1,
        updates: false,
    };
    let bytes = a.pack().unwrap();
    println!(
        "default {} bytes, two expansions {} bytes",
        small.len(),
        bytes.len()
    );
    assert!(small.len() < 160 && bytes.len() < 256);
    assert_eq!(Archive::unpack(&bytes).unwrap(), a);
    for i in 0..bytes.len() {
        assert!(Archive::unpack(&bytes[..i]).is_err());
    }
    let mut bad = bytes;
    *bad.last_mut().unwrap() ^= 1;
    assert!(Archive::unpack(&bad).is_err());
    let sys = a.system;
    assert_eq!(sys.compatible(true), None);
    assert_eq!(sys.compatible(false), Some(Mode::Portable));
    assert_eq!(
        System {
            login: Mode::Tray,
            ..sys
        }
        .compatible(false),
        None
    );
    let bomb = miniz_oxide::deflate::compress_to_vec_zlib(&vec![0; LIMIT + 1], 6);
    assert!(Archive::unpack(&[HEADER, &bomb].concat()).is_err());
}

#[test]
fn restore_system_group_and_skip_incompatible_modes() {
    let portable = System {
        admin: true,
        login: Mode::Portable,
        portable: 1,
        updates: false,
    };
    let tray = System {
        admin: false,
        login: Mode::Tray,
        portable: 2,
        updates: true,
    };
    let _ = updater::enabled();
    INSTALLED.set(false);
    unsafe {
        portable.apply(null_mut()).unwrap();
    }
    assert_eq!(System::current(), portable);
    unsafe {
        tray.apply(null_mut()).unwrap();
    }
    assert_eq!(
        System::current(),
        System {
            login: Mode::Portable,
            ..tray
        }
    );
    INSTALLED.set(true);
    unsafe {
        tray.apply(null_mut()).unwrap();
    }
    assert_eq!(System::current(), tray);
    unsafe {
        portable.apply(null_mut()).unwrap();
    }
    assert_eq!(
        System::current(),
        System {
            login: Mode::Tray,
            portable: 2,
            ..portable
        }
    );
}
