//! Offline detection of Telex collisions. Plain Telex checks only exact
//! roots at a boundary. Joined typing can also recover inflected forms.
use super::{plausible, smart, LIMIT};

// Sorted ASCII roots, one per line. Generate the index at compile time so
// the keyboard path needs neither a heap dictionary nor a Windows service.
const DATA: &[u8] = include_bytes!("english.txt");
use super::wordlist;
const COUNT: usize = wordlist::count(DATA);
static OFFSETS: [u16; COUNT + 1] = wordlist::index(DATA);
fn root(key: &[u8]) -> bool {
    key.len() >= 3 && wordlist::contains(DATA, &OFFSETS, key)
}

// Exclude most Vietnamese keystrokes with a compile-time table of
// possible first and last letters before touching the sorted dictionary.
const ENDINGS: [u32; 26] = {
    let mut bits = [0; 26];
    let mut start = 0;
    let mut i = 0;
    while i < DATA.len() {
        if DATA[i] == b'\n' {
            let end = if DATA[i - 1] == b'\r' { i - 2 } else { i - 1 };
            bits[(DATA[start] - b'a') as usize] |= 1 << (DATA[end] - b'a');
            start = i + 1;
        }
        i += 1;
    }
    bits
};

pub(super) fn exact_root(raw: &str, shown: &str) -> bool {
    is_root(raw) && (!plausible(shown) || !smart::known(&shown.to_lowercase()))
}

pub(super) fn is_root(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    if !(3..=LIMIT).contains(&bytes.len()) {
        return false;
    }
    let first = bytes[0].to_ascii_lowercase().wrapping_sub(b'a');
    let last = bytes[bytes.len() - 1]
        .to_ascii_lowercase()
        .wrapping_sub(b'a');
    if first >= 26 || last >= 26 || ENDINGS[first as usize] & (1 << last) == 0 {
        return false;
    }
    let mut lower = [0; LIMIT];
    let key = &mut lower[..bytes.len()];
    key.copy_from_slice(bytes);
    key.make_ascii_lowercase();
    root(key)
}

fn inflected(buf: &mut [u8], len: usize) -> bool {
    if root(&buf[..len]) {
        return true;
    }
    if len < 5 {
        return false;
    }
    for ending in [
        "s", "es", "d", "ed", "ing", "er", "ers", "ly", "ment", "ness", "ies", "ied",
    ] {
        if !buf[..len].ends_with(ending.as_bytes()) {
            continue;
        }
        let n = len - ending.len();
        if n < 3 {
            continue;
        }
        if root(&buf[..n]) {
            return true;
        }
        // copy → copied, release → releasing, stop → stopped.
        let replacement = match ending {
            "ies" | "ied" => b'y',
            "ing" | "ed" | "er" | "ers" => b'e',
            _ => continue,
        };
        if buf[n - 1] == buf[n - 2] && root(&buf[..n - 1]) {
            return true;
        }
        let old = std::mem::replace(&mut buf[n], replacement);
        let found = root(&buf[..=n]);
        buf[n] = old;
        if found {
            return true;
        }
    }
    false
}
pub(super) fn recognises(raw: &str, shown: &str) -> bool {
    if !(3..=LIMIT).contains(&raw.len()) || !raw.is_ascii() {
        return false;
    }
    let mut buf = [0; LIMIT];
    let len = raw.len();
    buf[..len].copy_from_slice(raw.as_bytes());
    buf[..len].make_ascii_lowercase();
    if !inflected(&mut buf, len) {
        // Compounds such as screen + recorder. Require both parts to match.
        if len < 8 || !(4..=len - 4).any(|i| root(&buf[..i]) && inflected(&mut buf[i..], len - i)) {
            return false;
        }
    }
    // Prefer a real Vietnamese syllable if both readings are possible.
    !plausible(shown) || !smart::known(&shown.to_lowercase())
}

pub(super) fn file_extension(prefix: &str, raw: &str) -> bool {
    prefix
        .strip_suffix('.')
        .is_some_and(|stem| stem.ends_with(char::is_alphanumeric))
        && (2..=5).contains(&raw.len())
        && [
            "exe", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "pdf", "csv", "txt", "html", "htm",
            "js", "ts", "css", "rs", "py", "dll", "zip", "rar", "log", "md", "png", "jpg", "jpeg",
            "gif", "svg", "webp", "json", "xml", "yaml", "yml", "sql", "bat", "ini", "toml", "msi",
            "com", "org", "net", "vn", "io",
        ]
        .iter()
        .any(|ext| raw.eq_ignore_ascii_case(ext))
}

// Only completed tokens. Never change a prefix while the user is typing.
pub(super) fn address(prefix: &str, raw: &str, separator: char) -> bool {
    if separator == '@' && raw.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return true;
    }
    if prefix.ends_with([
        '.', '/', '\\', '@', '=', '?', '&', '-', '_', '#', '!', '+', ':',
    ]) && raw.is_ascii()
    {
        let token = prefix.rsplit(char::is_whitespace).next().unwrap_or("");
        if super::typing::web_token(token)
            || token.contains('@')
            || file_extension(token, raw)
            || (token.ends_with(['/', '\\'])
                && is_root(raw)
                && (token.starts_with(['/', '\\'])
                    || token.starts_with("./")
                    || token.starts_with("../")
                    || token.contains(":\\")
                    || token.contains(":/")
                    || token.starts_with("src/")))
        {
            return true;
        }
    }
    false
}
pub(super) fn literal(raw: &str) -> bool {
    if raw == "iOS" {
        return true;
    }
    let words: &[&str] = match raw.len() {
        4 => &["tour", "soft"],
        5 => &["cajon", "inbox", "jeans", "photo"],
        6 => &["guitar"],
        7 => &["aerobic"],
        9 => &["harmonica"],
        _ => return false,
    };
    words.iter().any(|w| raw.eq_ignore_ascii_case(w))
}

// A plausible Vietnamese syllable normally wins. Reconsider only exact
// raw collisions once the user has committed a whole word. Keep the
// preceding token intact (no accent folding, URLs or sentence crossing).
pub(super) fn contextual(prefix: &str, raw: &str) -> bool {
    let hints: &[&str] = if raw.eq_ignore_ascii_case("theme") {
        &[
            "thêm",
            "vài",
            "các",
            "những",
            "mẫu",
            "dark",
            "light",
            "default",
            "custom",
            "color",
            "windows",
            "the",
            "new",
            "this",
            "bộ",
            "thư viện",
            "giao diện",
            "quản lý",
            "danh sách",
            "nút chọn",
            "màu của",
            "nền của",
            "tùy chọn",
            "thiết kế",
        ]
    } else if raw.eq_ignore_ascii_case("test") {
        &[
            "unit",
            "integration",
            "regression",
            "smoke",
            "speed",
            "beta",
            "stress",
            "a/b",
            "chạy",
            "viết",
            "bản",
            "file",
            "log",
            "bộ",
            "nút",
            "chế độ",
            "màn hình",
            "luồng",
            "trang",
            "môi trường",
            "danh sách",
            "api",
            "phiên bản",
            "sửa",
            "bổ sung",
            "thêm",
        ]
    } else if raw.eq_ignore_ascii_case("docs")
        || raw.eq_ignore_ascii_case("maps")
        || raw.eq_ignore_ascii_case("photos")
    {
        &["google"]
    } else if raw == "Ox" {
        &["trục"]
    } else if raw.eq_ignore_ascii_case("tree") {
        &[
            "family",
            "binary",
            "directory",
            "file",
            "source",
            "component",
        ]
    } else if raw.eq_ignore_ascii_case("reset") {
        &[
            "git",
            "factory",
            "hard",
            "soft",
            "lệnh",
            "nút",
            "mục",
            "phím",
            "chức năng",
            "tùy chọn",
            "biểu tượng",
            "password",
            "bấm",
            "nhấn",
            "chọn",
            "thử",
        ]
    } else if raw.eq_ignore_ascii_case("vest") {
        &["áo", "bộ"]
    } else {
        return false;
    };
    let before = prefix.trim_end_matches(['"', '\'', '“', '‘', '«', '(', '[']);
    let trimmed = before.trim_end_matches([' ', '\u{a0}']);
    if trimmed.len() == before.len() {
        return false;
    }
    let mut words = trimmed.rsplit(char::is_whitespace);
    fn clean(s: &str) -> &str {
        s.trim_start_matches(['"', '\'', '“', '‘', '«', '(', '['])
    }
    let last = clean(words.next().unwrap_or(""));
    let prior = clean(words.next().unwrap_or(""));
    hints.iter().any(|hint| {
        let (first, end) = hint.rsplit_once(' ').unwrap_or(("", hint));
        last.chars().map(super::lower).eq(end.chars())
            && (first.is_empty() || prior.chars().map(super::lower).eq(first.chars()))
    })
}

fn followers(raw: &str) -> &'static [&'static str] {
    if raw.eq_ignore_ascii_case("test") {
        &[
            "case",
            "plan",
            "suite",
            "data",
            "server",
            "tool",
            "script",
            "coverage",
            "environment",
            "database",
            "giao",
            "phần",
            "nội",
            "api",
            "bàn",
            "tự",
            "tính",
            "ứng",
            "phím",
            "chức",
            "bộ",
            "tốc",
            "dữ",
            "hiệu",
            "cuối",
            "trực",
            "lần",
            "lại",
            "thử",
        ]
    } else if raw.eq_ignore_ascii_case("reset") {
        &[
            "password", "máy", "lại", "cài", "mật", "giao", "router", "modem", "wifi",
        ]
    } else if raw.eq_ignore_ascii_case("theme") {
        &["editor", "picker", "tối", "sáng", "dark", "light"]
    } else {
        &[]
    }
}

pub(super) fn has_followers(raw: &str) -> bool {
    !followers(raw).is_empty()
}

pub(super) fn food_context(prefix: &str) -> bool {
    prefix
        .trim_end_matches(' ')
        .split_whitespace()
        .next_back()
        .is_some_and(|w| {
            ["bánh", "đòn", "gói", "nấu"]
                .iter()
                .any(|hint| w.chars().map(super::lower).eq(hint.chars()))
        })
}

pub(super) fn followed_by(raw: &str, next: &str) -> bool {
    followers(raw).iter().any(|s| next.eq_ignore_ascii_case(s))
}

// A shorter English word can hide a Telex shape until the tone arrives
// (loop → loops → lốp). Only reconsider a single tone command, never chains
// such as "testers" that turn into a syllable after several tone changes.
fn single_tone(raw: &str) -> bool {
    raw.len() <= 9
        && raw.is_ascii()
        && raw
            .chars()
            .skip(1)
            .filter(|&c| super::is_tone_key(c))
            .count()
            == 1
}
pub(super) fn completed(raw: &str, key: char) -> Option<String> {
    if !super::is_tone_key(key) || !single_tone(raw) {
        return None;
    }
    let mut word = super::Word::default();
    for c in raw.chars() {
        word.press(c);
    }
    (!word.text.is_ascii() && plausible(&word.text) && smart::known(&word.text.to_lowercase()))
        .then_some(word.text)
}

pub(super) fn extend_stem(raw: &str, key: char) -> Option<String> {
    let candidate = match raw.len() {
        4 => {
            (raw.eq_ignore_ascii_case("soon") && key.eq_ignore_ascii_case(&'g'))
                || (super::is_tone_key(key)
                    && ["meet", "loop", "soon"]
                        .iter()
                        .any(|w| raw.eq_ignore_ascii_case(w)))
        }
        5 | 6 => {
            raw.as_bytes()[..4].eq_ignore_ascii_case(b"tree")
                && matches!(super::lower(key), 'n' | 'h' | 'u')
        }
        _ => false,
    };
    if !candidate {
        return None;
    }
    let mut word = super::Word::default();
    for c in raw.chars().chain([key]) {
        word.press(c);
    }
    (!word.text.is_ascii()
        && super::plausible(&word.text)
        && smart::known(&word.text.to_lowercase()))
    .then_some(word.text)
}

// Telex ww escapes a literal w. A completed English stem may already
// have restored the first w (window + w). Keep raw intact for Escape.
pub(super) fn escaped_w(raw: &str, shown: &str) -> Option<String> {
    if raw.len() < 4 || raw.len() > LIMIT || !raw.is_ascii() {
        return None;
    }
    let at = raw
        .as_bytes()
        .windows(2)
        .rposition(|pair| pair.eq_ignore_ascii_case(b"ww"))?;
    if at == 0 || raw.as_bytes()[at - 1].eq_ignore_ascii_case(&b'w') || recognises(raw, shown) {
        return None;
    }
    let mut candidate = raw.to_owned();
    candidate.remove(at + 1);
    recognises(&candidate, shown).then_some(candidate)
}

#[test]
fn sorted_roots_and_endings() {
    let words: Vec<_> = include_str!("english.txt").lines().collect();
    assert_eq!(words.len(), COUNT);
    assert!(words.windows(2).all(|w| w[0] < w[1]));
    for w in words {
        assert!(root(w.as_bytes()), "{w}");
    }
    for word in [
        "Windows",
        "RELEASE",
        "released",
        "releasing",
        "releases",
        "copied",
        "stopped",
        "screenrecorder",
        "windowmanager",
        "workspaces",
    ] {
        assert!(recognises(word, "??"), "{word}");
    }
    assert!(!recognises("best", "bét"));
    assert!(!recognises("releasexyz", "??"));
}

#[test]
fn vietnamese_readings_survive_english_matches() {
    use super::Word;
    for root in include_str!("english.txt").lines() {
        for suffix in [
            "", "s", "es", "ed", "ing", "er", "ers", "ly", "ment", "ness", "ies", "ied",
        ] {
            let raw = format!("{root}{suffix}");
            let mut telex = Word::default();
            for ch in raw.chars() {
                telex.press_configured(ch, 0);
            }
            if telex.text.is_ascii() || !plausible(&telex.text) || !smart::known(&telex.text) {
                continue;
            }
            let mut joined = Word::default();
            for ch in raw.chars() {
                joined.press_configured(ch, smart::JOINED);
            }
            if suffix.is_empty() || single_tone(&raw) {
                assert_eq!(joined.text, telex.text, "{raw}");
            }
        }
    }
}
