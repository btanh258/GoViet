//! The first three commands are also available in TSF. Menu mnemonics use
//! their own scope because they are active only while the menu is open.
#![allow(dead_code)]
pub const SUGGEST: usize = 0;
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
pub const MENU: usize = 15;
pub const N: usize = 18;
pub const CTRL: u16 = 256;
pub const SHIFT: u16 = 512;
pub const ALT: u16 = 1024;
pub type Bindings = [u16; N];
pub const DEFAULT: Bindings = [
    CTRL | 32,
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
    49,
    50,
    51,
];
pub const LABEL: [&str; N] = [
    "Gọi gợi ý",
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
    "Mục 1 trong menu",
    "Mục 2 trong menu",
    "Mục 3 trong menu",
];
pub fn name(code: u16) -> String {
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
pub fn check(keys: &Bindings, i: usize, chord: u16) -> Result<(), String> {
    let k = chord & 255;
    let m = chord & !255;
    let letter = matches!(k,48..=57|65..=90);
    let valid = if i >= MENU {
        letter && m == 0
    } else {
        chord == DEFAULT[i]
            || (m == 0 && matches!(k, 112..=123))
            || (matches!(m, 256 | 768 | 1024 | 1536)
                && (letter || matches!(k, 32 | 46 | 112..=123)))
    };
    if !valid || matches!(chord, 1056 | 1139 | 302 | 795) {
        return Err(if i >= MENU {
            "Chọn một chữ cái hoặc chữ số, không kèm Ctrl, Alt hay Shift."
        } else {
            "Chọn F1–F12 hoặc Ctrl / Alt kèm chữ, số hay phím chức năng."
        }
        .into());
    }
    if let Some((j, _)) = keys
        .iter()
        .enumerate()
        .find(|(j, v)| *j != i && (*j >= MENU) == (i >= MENU) && **v == chord)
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
    (0..N).all(|i| check(keys, i, keys[i]).is_ok())
}
pub fn engine(chord: u16, keys: &Bindings) -> Option<char> {
    if chord == keys[MODE] {
        Some('\u{2}')
    } else if chord == keys[SUGGEST] {
        Some('\t')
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
        true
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
    assert!(check(&DEFAULT, MENU, 50).is_err());
    assert!(check(&DEFAULT, MENU, 65).is_ok());
    assert!(check(&DEFAULT, GUIDE, CTRL | SHIFT | 71).is_ok());
}
