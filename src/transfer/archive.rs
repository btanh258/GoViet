use super::*;
use settings::local;
use startup::Mode;

const HEADER: &[u8] = b"GVB\x02";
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
    fn login_mode(self) -> Mode {
        match self.login {
            Mode::Tray => Mode::Portable,
            mode => mode,
        }
    }
    pub(super) fn description(self) -> String {
        let yes = ui("Bật", "On");
        let no = ui("Tắt", "Off");
        let admin = if self.admin { yes } else { no };
        let updates = if self.updates { yes } else { no };
        let login = if self.login_mode() == Mode::Off {
            no
        } else {
            yes
        };
        let portable = match self.portable {
            1 => yes,
            2 => no,
            _ => ui("Bật mặc định", "On by default"),
        };
        ui_format!("Quyền quản trị · {admin}\nKhởi động cùng Windows · {login}\nBộ gõ · {portable}\nTự động cập nhật · {updates}\n\nÁp dụng ngay. Nếu đổi quyền, Gõ Việt tự mở lại và giữ bản nháp. Windows có thể hỏi UAC. Chọn Hủy để chỉ khôi phục dữ liệu và giữ thiết lập hệ thống hiện tại.","Administrator prompts · {admin}\nWindows startup · {login}\nTyping · {portable}\nAutomatic updates · {updates}\n\nApplies immediately. Changing privileges restarts Gõ Việt with your draft. Windows may prompt for approval. Cancel to restore data only and keep current system settings.")
    }
    pub(super) unsafe fn activate(self, h: HWND) -> Outcome<()> {
        {
            let requested = self.portable != 2;
            if !requested {
                portable::stop();
            } else if !portable::start_session(h) {
                return Err(ui(
                    "Đã khôi phục nhưng chưa bật được bộ gõ.",
                    "Restored preferences but typing could not start.",
                )
                .into());
            }
        }
        portable::changed();
        refresh(h);
        panels::tips(h);
        if !cfg!(test) && self.admin != (IsUserAnAdmin() != 0) {
            relaunch::change(h, self.admin)?;
            if IsWindow(h) != 0 {
                return Err(ui("Đã khôi phục. Bạn chưa xác nhận đổi quyền nên phiên này vẫn giữ quyền hiện tại.","Restored. The privilege change was declined for this session.").into());
            }
        }
        Ok(())
    }
    pub(super) unsafe fn apply(self, h: HWND) -> Outcome<()> {
        let mut ok = startup::save(self.login_mode());
        ok &= local::save(local::PORTABLE, self.portable.into());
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
        for k in &p.keys[shortcuts::RESTORE..=shortcuts::HIDE] {
            raw.extend(k.to_le_bytes());
        }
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
        let legacy = bytes.starts_with(b"GVB\x01");
        let compressed = bytes
            .strip_prefix(if legacy { &b"GVB\x01"[..] } else { HEADER })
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
        let mut flags = u32::from_le_bytes(take(&mut data)?);
        // Drop obsolete local preview options. Preserve all typing preferences.
        flags &= !(0xf << 17);
        if legacy {
            flags &= !(4 | 256);
            take::<2>(&mut data)?;
        }
        let mut keys = shortcuts::DEFAULT;
        for key in &mut keys[shortcuts::RESTORE..=shortcuts::HIDE] {
            *key = u16::from_le_bytes(take(&mut data)?);
        }
        // Skip obsolete fields without loading or restoring learned data.
        if legacy {
            take::<6>(&mut data)?;
            let size = u32::from_le_bytes(take(&mut data)?) as usize;
            let n = u32::from_le_bytes(take(&mut data)?) as usize;
            if n > size || size > 65536 {
                return Err(invalid());
            }
            data = data.get(n..).ok_or_else(invalid)?;
        }
        let text = data;
        let table = std::str::from_utf8(text).map_err(|_| invalid())?.to_owned();
        let profile = Profile { flags, keys, table }.validated()?;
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
fn backup_has_only_active_shortcuts_and_no_dictionary_payload() {
    let mut a = Archive::current();
    a.profile.table = "đc=được".into();
    a.profile.keys[shortcuts::COPY_ALL] = 115;
    let packed = a.pack().unwrap();
    let raw = miniz_oxide::inflate::decompress_to_vec_zlib(&packed[HEADER.len()..]).unwrap();
    assert_eq!(
        u32::from_le_bytes(raw[4..8].try_into().unwrap()) & (4 | 256),
        0
    );
    assert_eq!(&raw[8 + 14 * 2..], a.profile.table.as_bytes());
    // A 1.7.3 backup can be imported, but its obsolete fields are never restored.
    let mut old = raw[..4].to_vec();
    old.extend((a.profile.flags | 4 | 256).to_le_bytes());
    old.extend(288u16.to_le_bytes());
    old.extend(&raw[8..36]);
    old.extend([49, 0, 50, 0, 51, 0]);
    old.extend(4096u32.to_le_bytes());
    old.extend(3u32.to_le_bytes());
    old.extend([0, 1, 2]);
    old.extend(a.profile.table.as_bytes());
    let mut encoded = b"GVB\x01".to_vec();
    encoded.extend(miniz_oxide::deflate::compress_to_vec_zlib(&old, 9));
    let restored = Archive::unpack(&encoded).unwrap();
    assert_eq!(restored, a);
    assert_eq!(restored.pack().unwrap(), packed);
}
#[test]
fn compact_roundtrip() {
    let mut a = Archive::current();
    let small = a.pack().unwrap();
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
    assert_eq!(a.system.login_mode(), Mode::Portable);
    assert_eq!(
        System {
            login: Mode::Off,
            ..a.system
        }
        .login_mode(),
        Mode::Off
    );
    let bomb = miniz_oxide::deflate::compress_to_vec_zlib(&vec![0; LIMIT + 1], 6);
    assert!(Archive::unpack(&[HEADER, &bomb].concat()).is_err());
}

#[test]
fn restored_portable_session_is_applied_immediately() {
    unsafe {
        let h = create();
        let prefs = System {
            admin: false,
            login: Mode::Portable,
            portable: 1,
            updates: true,
        };
        assert!(!portable::enabled());
        prefs.activate(h).unwrap();
        assert!(portable::enabled());
        System {
            portable: 2,
            ..prefs
        }
        .activate(h)
        .unwrap();
        assert!(!portable::enabled());
        DestroyWindow(h);
    }
}
#[test]
fn restore_sign_in_as_portable_even_on_a_fresh_machine() {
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
    unsafe {
        portable.apply(null_mut()).unwrap();
    }
    assert_eq!(System::current(), portable);
    assert!(startup::save(Mode::Off));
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
}

#[test]
#[ignore = "read-only validation of a local backup, without applying settings"]
fn validate_local_backup() {
    let path = std::env::var_os("GOVIET_TEST_BACKUP").unwrap();
    let bytes = std::fs::read(path).unwrap();
    let archive = Archive::unpack(&bytes).unwrap();
    let copy = archive.pack().unwrap();
    assert!(Archive::unpack(&copy).unwrap() == archive);
}

#[test]
fn local_preview_migrates_to_seasonal() {
    let original = Archive::current();
    let packed = original.pack().unwrap();
    let mut raw = miniz_oxide::inflate::decompress_to_vec_zlib(&packed[HEADER.len()..]).unwrap();
    for obsolete in [1 << 17, 1 << 18, (1 << 18) | (1 << 19), 1 << 20] {
        raw[4..8].copy_from_slice(&(original.profile.flags | obsolete).to_le_bytes());
        let mut encoded = HEADER.to_vec();
        encoded.extend(miniz_oxide::deflate::compress_to_vec_zlib(&raw, 9));
        assert_eq!(Archive::unpack(&encoded).unwrap(), original);
    }
}
