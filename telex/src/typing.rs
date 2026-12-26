use crate::{case, lower, smart::Edit, ROWS};
pub const EXAMPLES: &str = "ko=không\r\nvd=ví dụ\r\nkq=kết quả\r\ntks=cảm ơn";
pub fn sentence(left: &str) -> bool {
    sentence_at(left, true)
}
/// An empty or trimmed prefix only identifies a sentence boundary when
/// the supplied context is known to reach the beginning of the document.
pub fn sentence_at(left: &str, begins_document: bool) -> bool {
    let prefix = left.trim_end_matches([
        ' ', '\t', '\u{a0}', '"', '\'', '“', '”', '‘', '’', '(', ')', '[', ']', '«', '»', '{', '}',
    ]);
    if prefix.is_empty() {
        return begins_document;
    }
    if prefix.ends_with(['\r', '\n', '!', '?']) {
        return true;
    }
    let tail = &left[prefix.len()..];
    if prefix.ends_with(':') {
        return tail.contains(['“', '"', '«']);
    }
    if !prefix.ends_with('.') || prefix.ends_with("...") || tail.is_empty() {
        return false;
    }
    // A full stop in an address, number or common abbreviation isn't a sentence break.
    !matches!(
        prefix
            .split_whitespace()
            .next_back()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "tp."
            | "tp.hcm."
            | "ts."
            | "ths."
            | "gs."
            | "pgs."
            | "bs."
            | "mr."
            | "mrs."
            | "dr."
            | "vd."
            | "v.v."
            | "st."
    )
}
pub fn delimiter(ch: char) -> bool {
    ch.is_ascii_punctuation() || ch.is_whitespace() || "…“”‘’«»–—".contains(ch)
}
pub fn symbol(vk: usize, shift: bool) -> Option<char> {
    let (plain, upper) = match vk {
        106 => return Some('*'),
        107 => return Some('+'),
        109 => return Some('-'),
        110 => return Some('.'),
        111 => return Some('/'),
        0x30..=0x39 => (vk as u8, b")!@#$%^&*("[vk - 48]),
        0xba => (b';', b':'),
        0xbb => (b'=', b'+'),
        0xbc => (b',', b'<'),
        0xbd => (b'-', b'_'),
        0xbe => (b'.', b'>'),
        0xbf => (b'/', b'?'),
        0xc0 => (96, b'~'),
        0xdb => (b'[', b'{'),
        0xdc => (b'\\', b'|'),
        0xdd => (b']', b'}'),
        0xde => (b'\'', b'"'),
        _ => return None,
    };
    let c = (if shift { upper } else { plain }) as char;
    c.is_ascii_punctuation().then_some(c)
}
// Reconstruct a conventional per-vowel Telex spelling for a selected word.
pub fn english(text: &str) -> Option<String> {
    original(text, false)
}
pub fn original(text: &str, vni: bool) -> Option<String> {
    let mut out = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            out.push(ch);
            continue;
        }
        let c = lower(ch);
        let (base, tone) = if c == 'đ' {
            (if vni { "d9" } else { "dd" }, 0)
        } else {
            let i = ROWS.iter().position(|row| row.contains(c))?;
            (
                if vni {
                    [
                        "a", "a8", "a6", "e", "e6", "i", "o", "o6", "o7", "u", "u7", "y",
                    ][i]
                } else {
                    [
                        "a", "aw", "aa", "e", "ee", "i", "o", "oo", "ow", "u", "uw", "y",
                    ][i]
                },
                ROWS[i].chars().position(|x| x == c)?,
            )
        };
        let mut seq = base.chars();
        out.push(case(seq.next()?, ch));
        out.extend(seq);
        if tone != 0 {
            out.push(if vni {
                (b'0' + tone as u8) as char
            } else {
                "sfrxj".chars().nth(tone - 1)?
            });
        }
    }
    if text.chars().all(char::is_uppercase) && text.chars().count() > 1 {
        out.make_ascii_uppercase();
    }
    (out != text && out.len() <= 63).then_some(out)
}
pub fn validate(text: &str) -> Result<(), String> {
    validate_localized(text, false)
}
pub fn validate_localized(text: &str, english: bool) -> Result<(), String> {
    let mut keys = std::collections::BTreeSet::new();
    if text.encode_utf16().count() > 8192 {
        return Err(if english {
            "The table exceeds 8,192 characters."
        } else {
            "Bảng gõ tắt dài quá 8.192 ký tự."
        }
        .into());
    }
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let (key, value) = line.split_once('=').unwrap_or_default();
        if !(1..=16).contains(&key.len())
            || !key.chars().all(|c| c.is_ascii_alphabetic())
            || !(1..=60).contains(&value.trim().encode_utf16().count())
            || value.chars().any(char::is_control)
        {
            if english {
                return Err(format!(
                    "Line {} needs a 1–16 letter shortcut and up to 60 replacement characters.",
                    i + 1
                ));
            }
            return Err(format!(
                "Dòng {} cần dạng ko=không. Mã gồm 1–16 chữ a–z, nội dung dài tối đa 60 ký tự.",
                i + 1
            ));
        }
        if !keys.insert(key.to_ascii_lowercase()) {
            if english {
                return Err(format!("Duplicate shortcut {key} on line {}.", i + 1));
            }
            return Err(format!("Mã {key} bị lặp ở dòng {}.", i + 1));
        }
    }
    Ok(())
}
pub fn expand(left: &str, raw: &str, table: &str) -> Option<Edit> {
    let idx = left.trim_end_matches(char::is_alphabetic).len();
    let old = &left[idx..];
    if old.is_empty()
        || raw.is_empty()
        || raw.len() > 16
        || (idx > 0 && !left[..idx].ends_with(delimiter))
    {
        return None;
    }
    let (_, value) = table
        .lines()
        .filter_map(|l| l.split_once('='))
        .find(|(k, _)| k.eq_ignore_ascii_case(raw))?;
    let mut new = value.trim().to_owned();
    if old.starts_with(char::is_uppercase) {
        let mut chars = new.chars();
        new = chars.next()?.to_uppercase().collect::<String>() + chars.as_str();
    }
    if new.encode_utf16().count() > 60 || new == old {
        return None;
    }
    Some(Edit {
        old: old.into(),
        new,
    })
}
#[test]
fn conversions() {
    for (s, out) in [
        ("éc", "esc"),
        ("Éc", "Esc"),
        ("đây", "ddaay"),
        ("thế", "thees"),
        ("gõ", "gox"),
    ] {
        assert_eq!(english(s).unwrap(), out)
    }
    assert!(english("plain").is_none());
    assert!(english("hai từ").is_none());
    assert!(validate(EXAMPLES).is_ok());
    assert!(validate("t=abc\nT=abc").is_err());
    assert!(validate("bad").is_err());
    assert_eq!(expand("Xin ko", "ko", EXAMPLES).unwrap().new, "không");
    assert_eq!(expand("Vd", "vd", EXAMPLES).unwrap().new, "Ví dụ");
    for i in 33..=126u8 {
        let c = i as char;
        if c.is_ascii_punctuation() {
            assert!(delimiter(c));
            assert!(expand(&format!("{c}ko"), "ko", EXAMPLES).is_some());
            assert!((0..=255).any(|vk| symbol(vk, false) == Some(c) || symbol(vk, true) == Some(c)));
        }
    }
    for l in [
        "anh, ", "anh: ", "anh; ", "anh… ", "anh... ", "vd. ", "trang.", "anh.gov.", "3.",
    ] {
        assert!(!sentence(l));
    }
    for left in ["", "A! “", "A. ", "A\n", "A?", "A: “"] {
        assert!(sentence(left));
    }
    assert!(!sentence("Từ "));
    for s in ["", " ", "  (", " “", "anh, ", "Xin "] {
        assert!(!sentence_at(s, false), "{s:?}");
    }
    for s in ["\n", "được! ", "đúng? ", "rồi. "] {
        assert!(sentence_at(s, false), "{s:?}");
    }
}
