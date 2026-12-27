//! Preserve the registry slot numbers of the remaining commands.
#![allow(dead_code)]
pub const RESTORE: usize = 1;
pub const ERASE: usize = 2;
pub const SELECT: usize = 3;
pub const COPY: usize = 4;
pub const CUT: usize = 5;
pub const PASTE: usize = 6;
pub const UNDO: usize = 7;
pub const MODE: usize = 8;
pub const COPY_ALL: usize = 9;
pub const CLEAR: usize = 10;
pub const GUIDE: usize = 11;
pub const KEYS: usize = 12;
pub const HOME: usize = 13;
pub const HIDE: usize = 14;
pub const N: usize = 18;
pub const CTRL: u16 = 256;
pub const SHIFT: u16 = 512;
pub const ALT: u16 = 1024;
pub const ALT_SHIFT: u16 = ALT | SHIFT;

// Recognize a tap only after both modifiers have been released. Left and
// right variants are independent. Any third key cancels this gesture.
#[derive(Default)]
pub struct AltShift(std::cell::Cell<u8>);
impl AltShift {
    pub fn reset(&self) {
        self.0.set(0);
    }
    pub fn event(&self, key: usize, pressed: bool) -> bool {
        const ARMED: u8 = 16;
        const CANCEL: u8 = 32;
        let bit = match key {
            16 | 160 => 1,
            161 => 2,
            18 | 164 => 4,
            165 => 8,
            _ => 0,
        };
        let mut state = self.0.get();
        if bit == 0 {
            if pressed && state != 0 {
                self.0.set(state | CANCEL);
            }
            return false;
        }
        if pressed {
            state |= bit;
            if state & 3 != 0 && state & 12 != 0 {
                state |= ARMED;
            }
        } else {
            state &= !bit;
            if state & 15 == 0 {
                self.reset();
                return state == ARMED;
            }
        }
        self.0.set(state);
        false
    }
}
pub type Bindings = [u16; N];
pub const DEFAULT: Bindings = [
    0,
    27,
    8,
    CTRL | 65,
    CTRL | 67,
    CTRL | 88,
    CTRL | 86,
    CTRL | 90,
    ALT | 90,
    CTRL | SHIFT | 67,
    CTRL | SHIFT | 46,
    112,
    113,
    114,
    CTRL | 77,
    0,
    0,
    0,
];
pub const LABEL: [&str; N] = [
    "",
    "Khôi phục phím gốc",
    "Xóa từng lớp dấu",
    "Chọn tất cả",
    "Sao chép vùng chọn",
    "Cắt",
    "Dán",
    "Hoàn tác",
    "Đổi Việt / Anh",
    "Sao chép tất cả",
    "Xóa hết",
    "Hướng dẫn",
    "Phím tắt",
    "Gõ thử",
    "Thu vào khay",
    "",
    "",
    "",
];
pub fn name(code: u16) -> String {
    if code == ALT_SHIFT {
        return "Alt+Shift".into();
    }
    let mut s = String::new();
    for (flag, n) in [(CTRL, "Ctrl+"), (ALT, "Alt+"), (SHIFT, "Shift+")] {
        if code & flag != 0 {
            s.push_str(n);
        }
    }
    match (code & 255) as u8 {
        8 => s.push_str("Backspace"),
        27 => s.push_str("Esc"),
        32 => s.push_str("Space"),
        46 => s.push_str("Del"),
        n @ 112..=123 => s.push_str(&format!("F{}", n - 111)),
        n => s.push(n as char),
    }
    s
}
pub fn external(mut keys: Bindings) -> Bindings {
    // Legacy Ctrl/Alt bindings are still valid locally and in saved backups.
    for i in [RESTORE, ERASE] {
        if keys[i] > 255 {
            keys[i] = DEFAULT[i];
        }
    }
    keys
}
pub fn check(keys: &Bindings, i: usize, chord: u16) -> Result<(), String> {
    if matches!(i, RESTORE | ERASE) && chord > 255 {
        return Err(super::ui(
            "Chọn phím mặc định hoặc F1–F12 chưa dùng để gõ được ngoài Gõ Việt.",
            "Use the default key or an unused F1–F12 key for typing outside Gõ Việt.",
        )
        .into());
    }
    check_saved(keys, i, chord)
}
fn check_saved(keys: &Bindings, i: usize, chord: u16) -> Result<(), String> {
    let k = chord & 255;
    let m = chord & !255;
    let letter = matches!(k,48..=57|65..=90);
    let valid = (RESTORE..=HIDE).contains(&i) && {
        (i == MODE && chord == ALT_SHIFT)
            || chord == DEFAULT[i]
            || (m == 0 && matches!(k, 112..=123))
            || (matches!(m, 256 | 768 | 1024 | 1536)
                && (letter || matches!(k, 32 | 46 | 112..=123)))
    };
    if !valid || matches!(chord, 1056 | 1139 | 302 | 795) {
        return Err("Chọn F1–F12 hoặc Ctrl / Alt kèm chữ, số hay phím chức năng.".into());
    }
    if let Some((j, _)) = keys
        .iter()
        .enumerate()
        .find(|(j, v)| *j != i && (RESTORE..=HIDE).contains(j) && **v == chord)
    {
        return Err(format!(
            "{} đã dùng cho “{}”. Chọn phím khác.",
            name(chord),
            LABEL[j]
        ));
    }
    Ok(())
}
pub fn valid(keys: &Bindings) -> bool {
    (RESTORE..=HIDE).all(|i| check_saved(keys, i, keys[i]).is_ok())
}
pub fn engine(chord: u16, keys: &Bindings) -> Option<char> {
    if chord == keys[MODE] {
        Some('\u{2}')
    } else if chord == keys[RESTORE] {
        Some('\u{1b}')
    } else if chord == keys[ERASE] {
        Some('\u{8}')
    } else {
        None
    }
}
pub fn read() -> Bindings {
    #[cfg(test)]
    {
        TEMP.get()
    }
    #[cfg(not(test))]
    {
        let mut keys = DEFAULT;
        if super::settings::read_keys(&mut keys) && valid(&keys) {
            keys[0] = 0;
            keys[HIDE + 1..].fill(0);
            keys
        } else {
            DEFAULT
        }
    }
}
#[cfg(test)]
thread_local! {static TEMP:std::cell::Cell<Bindings>=const{std::cell::Cell::new(DEFAULT)};}
pub fn save(keys: &Bindings) -> bool {
    if !valid(keys) {
        return false;
    }
    #[cfg(test)]
    {
        TEMP.set(*keys);
        super::settings::saved(true)
    }
    #[cfg(not(test))]
    {
        super::settings::write_keys(keys)
    }
}
#[test]
fn unique() {
    assert!(valid(&DEFAULT));
    assert!(check(&DEFAULT, SELECT, DEFAULT[CUT]).is_err());
    assert!(check(&DEFAULT, SELECT, 65).is_err());
    assert!(check(&DEFAULT, GUIDE, CTRL | SHIFT | 71).is_ok());
}

#[test]
fn alt_shift_only_on_release() {
    let pair = AltShift::default();
    for (a, b) in [(16, 18), (164, 160), (161, 165), (165, 160)] {
        assert!(!pair.event(a, true));
        assert!(!pair.event(b, true));
        assert!(!pair.event(b, true));
        assert!(!pair.event(a, false));
        assert!(pair.event(b, false));
        assert!(!pair.event(b, false));
        for other in [65, 90, 112, 17, 91] {
            for k in [a, b, other] {
                assert!(!pair.event(k, true));
            }
            for k in [other, b, a] {
                assert!(!pair.event(k, false));
            }
        }
    }
    assert_eq!(name(ALT_SHIFT), "Alt+Shift");
    for i in 0..N {
        assert_eq!(check(&DEFAULT, i, ALT_SHIFT).is_ok(), i == MODE);
    }
}

#[test]
fn legacy_host_keys_fall_back_without_altering_local_bindings() {
    let mut old = DEFAULT;
    old[RESTORE] = CTRL | 75;
    old[ERASE] = ALT | 72;
    assert!(valid(&old));
    for i in [RESTORE, ERASE] {
        assert!(check(&DEFAULT, i, old[i]).is_err());
        assert_eq!(external(old)[i], DEFAULT[i]);
        assert!(check(&DEFAULT, i, 115).is_ok());
    }
    assert_eq!(external(old)[MODE], DEFAULT[MODE]);
}
