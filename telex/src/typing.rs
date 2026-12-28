use crate::{case, lower, smart::Edit, vowel_info};
pub const EXAMPLES: &str = "ko=không\r\nvd=ví dụ\r\nkq=kết quả\r\ntks=cảm ơn";
pub fn sentence(left: &str) -> bool {
    sentence_at(left, true)
}

pub(super) fn web_token(token: &str) -> bool {
    token.contains("://")
        || token
            .trim_start_matches(['(', '[', '"', '“', '<'])
            .get(..4)
            .is_some_and(|s| s.eq_ignore_ascii_case("www."))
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
    if prefix.len() == left.len()
        && prefix.ends_with(['!', '?'])
        && web_token(prefix.rsplit(char::is_whitespace).next().unwrap_or(""))
    {
        return false;
    }
    let tail = &left[prefix.len()..];
    // A quoted question inside a sentence need not end that sentence.
    // Require the matching opener and some prose before it on this line.
    if prefix.ends_with(['!', '?', '.']) {
        let opener = match tail.chars().next() {
            Some('”') => Some('“'),
            Some('»') => Some('«'),
            Some('’') => Some('‘'),
            Some(c @ ('"' | '\'')) => Some(c),
            _ => None,
        };
        if let Some(open) = opener {
            if let Some((intro, _)) = prefix
                .rsplit(['\r', '\n'])
                .next()
                .unwrap_or("")
                .rsplit_once(open)
            {
                if intro.ends_with(' ') && intro.trim_end().ends_with(char::is_alphanumeric) {
                    return false;
                }
            }
        }
    }
    if prefix.ends_with(['\r', '\n', '!', '?']) {
        return true;
    }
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
    // Double-click selections may include adjacent spaces. Only allow
    // Unicode space separators at the edges, never tabs or line breaks.
    let space = |c| {
        matches!(
            c,
            ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
                ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
        )
    };
    let rest = text.trim_start_matches(space);
    let word = rest.trim_end_matches(space);
    let mut out = String::new();
    for ch in word.chars() {
        if ch.is_ascii_alphabetic() {
            out.push(ch);
            continue;
        }
        let c = lower(ch);
        let (base, tone) = if c == 'đ' {
            (if vni { "d9" } else { "dd" }, 0)
        } else {
            let (i, tone) = vowel_info(c)?;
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
                tone,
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
    if out == word {
        return None;
    }
    if word.chars().all(char::is_uppercase) && word.chars().count() > 1 {
        out.make_ascii_uppercase();
    }
    out.insert_str(0, &text[..text.len() - rest.len()]);
    out.push_str(&rest[word.len()..]);
    (out.encode_utf16().count() <= 63).then_some(out)
}
fn shortcut_letter(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphabetic();
    }
    let base = lower(c);
    base == 'đ' || (!base.is_ascii() && vowel_info(base).is_some())
}
fn same_code(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
        || ((!a.is_ascii() || !b.is_ascii()) && a.chars().map(lower).eq(b.chars().map(lower)))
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
        if !(1..=16).contains(&key.chars().count())
            || !key.chars().all(shortcut_letter)
            || !(1..=60).contains(&value.trim().encode_utf16().count())
            || value.chars().any(char::is_control)
        {
            if english {
                return Err(format!(
                    "Line {} needs a 1–16 letter shortcut (Vietnamese letters are allowed) and 1–60 replacement characters.",
                    i + 1
                ));
            }
            return Err(format!(
                "Dòng {} cần dạng đc=được. Mã gồm 1–16 chữ cái, có thể có dấu. Nội dung dài 1–60 ký tự.",
                i + 1
            ));
        }
        if !keys.insert(key.to_lowercase()) {
            if english {
                return Err(format!("Duplicate shortcut {key} on line {}.", i + 1));
            }
            return Err(format!("Mã {key} bị lặp ở dòng {}.", i + 1));
        }
    }
    Ok(())
}
pub fn expand(left: &str, raw: &str, table: &str) -> Option<Edit> {
    expand_with_undo(left, raw, table).map(|(op, _)| op)
}
/// Match what the user sees first. Older tables may instead store the
/// keystrokes. Backspace restores the spelling that actually matched.
pub fn expand_with_undo(left: &str, raw: &str, table: &str) -> Option<(Edit, String)> {
    let old = expansion_word(left, raw)?;
    let entries = table.lines().filter_map(|line| line.split_once('='));
    let mut matched = None;
    for (key, value) in entries {
        if same_code(key, old) {
            matched = Some((value, old));
            break;
        }
        if old != raw && matched.is_none() && same_code(key, raw) {
            matched = Some((value, raw));
        }
    }
    let (value, undo) = matched?;
    replacement(old, value, undo)
}

// Keep byte offsets into a single validated string. Short tables use the
// original scan. There is no per-entry allocation and no per-key folding buffer.
#[derive(Default)]
pub struct ExpansionTable {
    text: String,
    index: Vec<(u16, u16, u16)>,
}
fn code_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.chars().map(lower).cmp(b.chars().map(lower))
}
impl ExpansionTable {
    pub fn new(text: String) -> Self {
        let mut index = Vec::new();
        // The 8192 UTF-16 unit limit fits in u16 even at 3 UTF-8 bytes per unit.
        if text.len() <= u16::MAX as usize && text.lines().nth(15).is_some() {
            index.reserve_exact(text.lines().count());
            for line in text.lines() {
                if let Some((key, _)) = line.split_once('=') {
                    let start = line.as_ptr() as usize - text.as_ptr() as usize;
                    index.push((
                        start as u16,
                        (start + key.len()) as u16,
                        (start + line.len()) as u16,
                    ));
                }
            }
            index.sort_unstable_by(|&(a, b, _), &(c, d, _)| {
                code_order(&text[a as usize..b as usize], &text[c as usize..d as usize])
            });
        }
        Self { text, index }
    }
    pub fn as_str(&self) -> &str {
        &self.text
    }
    fn lookup(&self, code: &str) -> Option<&str> {
        let i = self
            .index
            .binary_search_by(|&(a, b, _)| code_order(&self.text[a as usize..b as usize], code))
            .ok()?;
        let (_, split, end) = self.index[i];
        Some(&self.text[split as usize + 1..end as usize])
    }
    pub fn expand(&self, left: &str, raw: &str) -> Option<(Edit, String)> {
        if self.index.is_empty() {
            return expand_with_undo(left, raw, &self.text);
        }
        let old = expansion_word(left, raw)?;
        if let Some(value) = self.lookup(old) {
            replacement(old, value, old)
        } else if raw != old {
            replacement(old, self.lookup(raw)?, raw)
        } else {
            None
        }
    }
}
fn expansion_word<'a>(left: &'a str, raw: &str) -> Option<&'a str> {
    let idx = left.trim_end_matches(char::is_alphabetic).len();
    let old = &left[idx..];
    if old.is_empty() || raw.is_empty() || (idx > 0 && !left[..idx].ends_with(delimiter)) {
        return None;
    }
    Some(old)
}
fn replacement(old: &str, value: &str, undo: &str) -> Option<(Edit, String)> {
    let mut new = value.trim().to_owned();
    if old.starts_with(char::is_uppercase) {
        let mut chars = new.chars();
        new = chars.next()?.to_uppercase().collect::<String>() + chars.as_str();
    }
    if new.encode_utf16().count() > 60 || new == old {
        return None;
    }
    Some((
        Edit {
            old: old.into(),
            new,
        },
        undo.to_owned(),
    ))
}
#[test]
fn vietnamese_shortcuts() {
    for table in [
        "dc=khác\nddc=dự phòng\nđc=được",
        "đc=được\nddc=dự phòng\ndc=khác",
    ] {
        assert!(validate(table).is_ok());
        for (shown, raw, out) in [
            ("đc", "ddc", "được"),
            ("Đc", "Ddc", "Được"),
            ("đc", "d9c", "được"),
            ("dc", "dc", "khác"),
        ] {
            let (op, undo) = expand_with_undo(&format!("({shown}"), raw, table).unwrap();
            assert_eq!(op.old, shown);
            assert_eq!(op.new, out);
            assert_eq!(undo, shown);
        }
    }
    let (op, restore) = expand_with_undo("Đc", "Ddc", "ddc=được").unwrap();
    assert_eq!((op.new.as_str(), restore.as_str()), ("Được", "Ddc"));
    assert!(expand("đc", "ddc", "dc=được").is_none());
    assert!(expand("xđc", "ddc", "đc=được").is_none());
    assert!(validate("đc=được\nĐC=khác").is_err());
    assert!(validate("ấ=abc\nẤ=duplicate").is_err());
    assert!(validate("đc1=abc").is_err());
    assert!(validate(&format!("{}=abc", "ỗ".repeat(16))).is_ok());
    assert!(validate(&format!("{}=abc", "ỗ".repeat(17))).is_err());
    assert_eq!(expand("Đc", "Ddc", "Đc=Được").unwrap().new, "Được");
    assert_eq!(expand("Đó", "Ddos", "đó=đó là").unwrap().new, "Đó là");
}
#[test]
fn restore_one_word_with_selected_spaces() {
    for (s, telex, vni) in [
        ("éc ", "esc ", "e1c "),
        ("  Ảnh   ", "  Arnh   ", "  A3nh   "),
        (" ÉC ", " ESC ", " E1C "),
        ("Đây\u{a0}", "Ddaay\u{a0}", "D9a6y\u{a0}"),
        (
            "\u{202f}éc\u{2009}",
            "\u{202f}esc\u{2009}",
            "\u{202f}e1c\u{2009}",
        ),
    ] {
        assert_eq!(original(s, false).as_deref(), Some(telex));
        assert_eq!(original(s, true).as_deref(), Some(vni));
    }
    for s in [
        "",
        "  ",
        "plain ",
        "Đây là ",
        " ức chế ",
        "éc!",
        "éc\r\n",
        "éc\t",
        "éc\u{2028}",
        "hai\u{a0}từ",
    ] {
        for vni in [false, true] {
            assert!(original(s, vni).is_none(), "{s:?}");
        }
    }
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
    for left in [
        "",
        "A! “",
        "A. ",
        "A\n",
        "A?",
        "A: “",
        "“Đúng rồi!” ",
        "An nói: \"Ai vậy?\" ",
    ] {
        assert!(sentence(left));
    }
    for left in ["An hỏi “Ai vậy?” ", "An nói \"Được!\" ", "Dòng «Ổn rồi!» "] {
        assert!(!sentence(left), "{left}");
    }
    assert!(!sentence("Từ "));
    for s in ["", " ", "  (", " “", "anh, ", "Xin "] {
        assert!(!sentence_at(s, false), "{s:?}");
    }
    for s in ["\n", "được! ", "đúng? ", "rồi. "] {
        assert!(sentence_at(s, false), "{s:?}");
    }
}

#[test]
fn indexed_table_matches_linear_scan() {
    for separator in ["\n", "\r\n"] {
        for n in [1, 15, 16, 300, 500] {
            let mut rows = vec![
                "ddc=phím",
                "đc=được",
                "dc=khác",
                "vđ=ví dụ",
                "éo=giữ=lại",
                "",
                "BN=bao nhiêu",
            ];
            let others = (0..n)
                .map(|i| {
                    format!(
                        "z{}{}=từ {}",
                        (b'a' + (i / 26) as u8) as char,
                        (b'a' + (i % 26) as u8) as char,
                        i
                    )
                })
                .collect::<Vec<_>>();
            rows.extend(others.iter().map(String::as_str));
            let text = rows.join(separator);
            validate(&text).unwrap();
            let table = ExpansionTable::new(text.clone());
            for (left, raw) in [
                ("Đc", "Ddc"),
                ("đc", "ddc"),
                ("đC", "d9C"),
                ("vĐ", "vdd"),
                ("éO", "eo"),
                ("bn", "bn"),
                ("đx", "ddc"),
                ("xyz", "xyz"),
                ("!dc", "dc"),
                ("1dc", "dc"),
                ("", ""),
            ] {
                assert_eq!(table.expand(left, raw), expand_with_undo(left, raw, &text));
            }
            for row in rows {
                if let Some((key, _)) = row.split_once('=') {
                    assert_eq!(table.expand(key, key), expand_with_undo(key, key, &text));
                }
            }
        }
    }
}
