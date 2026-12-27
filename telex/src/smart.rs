//! Immutable on-disk lexicon. Word IDs are one-based. Zero denotes no context.
use super::fold::fold;
use std::{borrow::Cow, cmp::Reverse, collections::BinaryHeap};
// Reuse unmodified Vietnamese tokens across dictionary and phrase lookups.
fn lowercase(s: &str) -> Cow<'_, str> {
    if s.chars()
        .all(|c| c.is_ascii_lowercase() || c.is_lowercase())
    {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(s.to_lowercase())
    }
}
fn folded(s: &str) -> Cow<'_, str> {
    if s.is_ascii() {
        Cow::Borrowed(s)
    } else {
        Cow::Owned(fold(s))
    }
}

const LEX: &[u8] = include_bytes!("lex.bin");
const GRAMS: &[u8] = include_bytes!("context.bin");
pub const SPELL: u32 = 1;
pub const ACCENTS: u32 = 2;
// Reserved for backups made by 1.3.0. These two Telex rules now always apply.
pub const LEGACY: u32 = 8 | 128;
pub const CAPS: u32 = 16;
pub const ABBR: u32 = 32;
pub const SELECT_ESC: u32 = 64;
pub const EXTRA: u32 = CAPS | ABBR | SELECT_ESC;
pub const DEFAULTS: u32 = SPELL | ACCENTS | EXTRA;
pub const ENGLISH: u32 = 512;
pub const VNI: u32 = 1024;
pub const UI_EN: u32 = 2048;
pub const JOINED: u32 = 4096;
pub const DARK: u32 = 8192;
pub const SYSTEM_THEME: u32 = 16384;
pub const THEME_MASK: u32 = DARK | SYSTEM_THEME;
pub const ALL: u32 = DEFAULTS | ENGLISH | VNI | UI_EN | JOINED | THEME_MASK;
pub fn word_id(word: &str) -> usize {
    let w = lowercase(word);
    let id = lookup(&w);
    if id != 0 && entry(id).word == w {
        id
    } else {
        0
    }
}
// A positive match does not grant a context ID or increase any frequency.
pub(super) fn known(lowercase: &str) -> bool {
    known_key(lowercase, &fold(lowercase))
}
fn known_key(word: &str, key: &str) -> bool {
    // Common words are in the primary dictionary. Only misses need the supplement.
    variants(key, false).any(|i| entry(i).word == word) || super::supplement::contains(word)
}
pub const CONTEXT: usize = 64;
fn num(data: &[u8], pos: usize) -> usize {
    u16::from_le_bytes([data[pos], data[pos + 1]]) as usize
}
fn size() -> usize {
    num(LEX, 0)
}
#[derive(Clone, Copy)]
struct Entry {
    word: &'static str,
    freq: usize,
}
// The index and frequency are binary fields. Decode a UTF-8 word only
// when it is actually needed, not for every candidate in a prefix search.
fn offset(id: usize) -> usize {
    4 + 2 * size() + num(LEX, id * 2)
}
fn key_bytes(id: usize) -> &'static [u8] {
    let p = offset(id);
    &LEX[p + 3..p + 3 + LEX[p + 2] as usize]
}
fn entry(id: usize) -> Entry {
    let p = offset(id);
    let start = p + 3 + LEX[p + 2] as usize;
    Entry {
        word: std::str::from_utf8(&LEX[start..offset(id + 1)]).unwrap(),
        freq: num(LEX, p),
    }
}
fn variants(key: &str, prefix: bool) -> impl Iterator<Item = usize> + '_ {
    let key = key.as_bytes();
    let (mut lo, mut hi) = (1, size() + 1);
    while lo < hi {
        let m = (lo + hi) / 2;
        if key_bytes(m) < key {
            lo = m + 1
        } else {
            hi = m
        }
    }
    (lo..=size()).take_while(move |id| {
        let k = key_bytes(*id);
        if prefix {
            k.starts_with(key)
        } else {
            k == key
        }
    })
}
fn lookup(word: &str) -> usize {
    if word.is_empty() {
        return 0;
    }
    let k = folded(word);
    let mut best = (0, 0);
    for id in variants(&k, false) {
        let e = entry(id);
        if e.word == word {
            return id;
        }
        best = best.max((e.freq, id));
    }
    best.1
}
fn continuations(a: usize, b: usize) -> impl Iterator<Item = (usize, usize)> {
    let (mut lo, mut hi) = (0, GRAMS.len() / 8);
    let key = |index: usize| (num(GRAMS, index * 8), num(GRAMS, index * 8 + 2));
    while lo < hi {
        let m = (lo + hi) / 2;
        if key(m) < (a, b) {
            lo = m + 1
        } else {
            hi = m
        }
    }
    (lo..GRAMS.len() / 8)
        .take_while(move |&i| key(i) == (a, b))
        .map(|i| (num(GRAMS, i * 8 + 4), num(GRAMS, i * 8 + 6)))
}
fn history(s: &str) -> (usize, usize) {
    let mut it = s
        .rsplit(|c: char| !c.is_alphabetic() && c != ' ')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .rev();
    let b = lookup(&lowercase(it.next().unwrap_or("")));
    let a = lookup(&lowercase(it.next().unwrap_or("")));
    (a, b)
}
fn case_like(source: &str, target: &str) -> String {
    if source.chars().count() > 1 && source.chars().all(char::is_uppercase) {
        return target.to_uppercase();
    }
    if source.starts_with(char::is_uppercase) {
        let mut chars = target.chars();
        if let Some(c) = chars.next() {
            return format!("{}{}", c.to_uppercase(), chars.as_str());
        }
    }
    target.to_owned()
}
fn split(s: &str) -> (&str, &str) {
    let n = s.trim_end_matches(char::is_alphabetic).len();
    s.split_at(n)
}
fn usable(s: &str) -> bool {
    !s.split_whitespace()
        .next_back()
        .unwrap_or("")
        .bytes()
        .any(|b| {
            matches!(
                b,
                b'@' | b'/' | b'\\' | b':' | b'_' | b'#' | b'=' | b'.' | b'0'..=b'9'
            )
        })
}
fn common_error(w: &str) -> Option<&'static str> {
    Some(match w {
        "khogn" | "khoogn" | "khôgn" | "khongg" | "khôg" | "khng" | "khôngg" | "khoongg"
        | "khônh" | "khongn" => "không",
        "chòa" | "chaò" | "chaoo" | "chàoo" | "chaoof" => "chào",
        "thuyệt" | "tuyêt" | "tuyetj" => "tuyệt",
        "ngừoi" | "ngừi" | "ngưòi" | "nguòi" | "ngươiì" | "ngừơi" | "ngoui" | "nguoii" => {
            "người"
        }
        "viêtj" | "viẹt" | "viêt" => "việt",
        "tiegn" | "tiengng" | "tiêngs" => "tiếng",
        "bạnn" | "banj" => "bạn",
        "cámn" | "cảmm" => "cảm",
        "rấtt" => "rất",
        "chínhh" => "chính",
        "đươc" | "đcợ" | "đượcc" => "được",
        "nhìu" => "nhiều",
        "xữ" => "xử",
        _ => return None,
    })
}
fn swapped(a: &str, b: &str) -> bool {
    if a.len() != b.len() || a.len() < 4 {
        return false;
    }
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let Some(i) = a.iter().zip(b).position(|(x, y)| x != y) else {
        return false;
    };
    i + 1 < a.len() && a[i] == b[i + 1] && a[i + 1] == b[i] && a[i + 2..] == b[i + 2..]
}
fn typo(low: &str, key: &str) -> Option<&'static str> {
    if let Some(fix) = common_error(low) {
        return Some(fix);
    }
    if key.len() < 4 || !key.is_ascii() || variants(key, false).next().is_some() {
        return None;
    }
    let mut best = (0, "");
    let mut buf = key.as_bytes().to_vec();
    for i in 0..buf.len() - 1 {
        buf.swap(i, i + 1);
        let alt = std::str::from_utf8(&buf).unwrap();
        if swapped(key, alt) {
            for id in variants(alt, false) {
                let e = entry(id);
                if e.freq >= 30 {
                    best = best.max((e.freq, e.word));
                }
            }
        }
        buf.swap(i, i + 1);
    }
    (best.0 > 0).then_some(best.1)
}
fn ranked(ctx: &str, key: &str, partial: bool) -> impl Iterator<Item = (usize, usize)> {
    let (a, b) = history(ctx);
    let mut scores: Vec<_> = variants(key, partial)
        .map(|i| {
            let p = offset(i);
            let bonus = if LEX[p + 2] as usize == key.len() {
                120
            } else {
                0
            };
            (num(LEX, p).min(2500) + bonus, Reverse(i))
        })
        .collect();
    if b != 0 && !scores.is_empty() {
        for (first, weight) in [(0, 18), (a, 110)] {
            if first == 0 && weight == 110 {
                continue;
            }
            for (id, n) in continuations(first, b) {
                if let Ok(pos) = scores.binary_search_by_key(&id, |&(_, Reverse(i))| i) {
                    scores[pos].0 += n * weight + weight * 10;
                }
            }
        }
    }
    // Consume only the highest scores, with the same lower-ID tie break.
    let mut heap = BinaryHeap::from(scores);
    std::iter::from_fn(move || heap.pop().map(|(score, Reverse(id))| (id, score)))
}
fn phrase(prev: &str, word: &str) -> Option<(&'static str, &'static str)> {
    Some(match (prev, word) {
        ("toi", "dang") => ("tôi", "đang"),
        ("toi", "yeu") => ("tôi", "yêu"),
        ("toi", "la") => ("tôi", "là"),
        ("toi", "di") => ("tôi", "đi"),
        ("toi", "muon") => ("tôi", "muốn"),
        ("cho", "muon") => ("cho", "mượn"),
        ("ve", "muon") => ("về", "muộn"),
        ("tai", "sao") => ("tại", "sao"),
        ("tinh", "yeu") => ("tình", "yêu"),
        ("yeu", "cau") => ("yêu", "cầu"),
        ("yeu", "duoi") => ("yếu", "đuối"),
        ("suy", "yeu") => ("suy", "yếu"),
        ("troi", "qua") => ("trôi", "qua"),
        ("troi", "mua") => ("trời", "mưa"),
        ("tuyet", "roi") => ("tuyết", "rơi"),
        ("chuc", "nang") => ("chức", "năng"),
        ("buoi", "toi") => ("buổi", "tối"),
        ("toi", "nay") => ("tối", "nay"),
        ("toi", "mai") => ("tối", "mai"),
        ("toi", "qua") => ("tối", "qua"),
        ("cu", "toi") => ("củ", "tỏi"),
        ("cam", "on") => ("cảm", "ơn"),
        ("hom", "nay") => ("hôm", "nay"),
        ("hom", "qua") => ("hôm", "qua"),
        ("ban", "hang") => ("bán", "hàng"),
        ("cai", "ban") => ("cái", "bàn"),
        ("tren", "ban") => ("trên", "bàn"),
        ("ban", "be") => ("bạn", "bè"),
        ("an", "com") => ("ăn", "cơm"),
        ("di", "hoc") => ("đi", "học"),
        ("di", "lam") => ("đi", "làm"),
        ("di", "choi") => ("đi", "chơi"),
        ("lam", "viec") => ("làm", "việc"),
        ("tieng", "viet") => ("tiếng", "Việt"),
        ("viet", "nam") => ("Việt", "Nam"),
        ("ha", "noi") => ("Hà", "Nội"),
        ("xin", "loi") => ("xin", "lỗi"),
        ("xin", "chao") => ("xin", "chào"),
        ("chao", "ban") => ("chào", "bạn"),
        ("yeu", "ban") => ("yêu", "bạn"),
        ("on", "ban") => ("ơn", "bạn"),
        ("dep", "qua") => ("đẹp", "quá"),
        ("com", "chua") => ("cơm", "chưa"),
        ("dang", "lam") => ("đang", "làm"),
        ("chinh", "ta") => ("chính", "tả"),
        ("sua", "loi") => ("sửa", "lỗi"),
        ("may", "tinh") => ("máy", "tính"),
        ("suc", "khoe") => ("sức", "khỏe"),
        ("troi", "dep") => ("trời", "đẹp"),
        ("ngu", "ngon") => ("ngủ", "ngon"),
        ("ban", "khoe") => ("bạn", "khỏe"),
        ("ban", "dang") => ("bạn", "đang"),
        ("bo", "go") => ("bộ", "gõ"),
        ("go", "tieng") => ("gõ", "tiếng"),
        ("ngay", "mai") => ("ngày", "mai"),
        ("thoi", "tiet") => ("thời", "tiết"),
        ("bay", "gio") => ("bây", "giờ"),
        ("hoa", "binh") => ("hòa", "bình"),
        ("rat", "nhieu") => ("rất", "nhiều"),
        ("chuc", "mung") => ("chúc", "mừng"),
        ("tuyet", "voi") => ("tuyệt", "vời"),
        _ => return None,
    })
}
#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub old: String,
    pub new: String,
}
impl Edit {
    fn change(old: &str, new: String) -> Option<Self> {
        (old != new).then(|| Self {
            old: old.to_owned(),
            new,
        })
    }
}

// Foreign names don't necessarily follow Vietnamese syllable boundaries.
// Only the exact capitalized spelling in a math phrase is eligible.
fn name_keys(word: &super::Word, flags: u32) -> bool {
    if flags & VNI != 0 {
        matches!(word.raw(), "Viete2" | "Vie2te")
    } else {
        matches!(word.raw(), "Vietef" | "Viefte")
    }
}

fn cell_keys(raw: &str) -> bool {
    // Only an uppercase column followed by a row number. Lowercase
    // vowel + number remains a normal VNI command.
    let bytes = raw.as_bytes();
    if !(2..=10).contains(&bytes.len()) || !bytes[0].is_ascii_uppercase() {
        return false;
    }
    let col = bytes.iter().take_while(|b| b.is_ascii_uppercase()).count();
    let row = &bytes[col..];
    col <= 3 && (1..=7).contains(&row.len()) && row[0] != b'0' && row.iter().all(u8::is_ascii_digit)
}

fn context_words(prior: &str) -> impl Iterator<Item = &str> {
    prior
        .split_whitespace()
        .rev()
        .map(|s| s.trim_start_matches(['"', '\'', '“', '‘', '«', '(', '[']))
}

fn code_context(prior: &str, raw: &str) -> bool {
    let mut words = context_words(prior);
    let last = lowercase(words.next().unwrap_or(""));
    match last.as_ref() {
        "ô" | "cột" | "mã" | "ghế" | "lớp" | "tầng" | "phòng" | "cổng" | "hạng" | "khu" | "dãy"
        | "nhóm" | "tổ" | "số" | "xe" | "kệ" | "thẻ" | "ổ" => true,
        "điểm" => lowercase(words.next().unwrap_or("")) == "bảng",
        "hộ" => lowercase(words.next().unwrap_or("")) == "căn",
        "ảnh" => lowercase(words.next().unwrap_or("")) == "máy",
        "nhà" => raw.len() == 2 && raw.starts_with('A'),
        "thước" => lowercase(words.next().unwrap_or("")) == "kích",
        "màu" => lowercase(words.next().unwrap_or("")) == "giấy",
        "thi" | "bằng" => raw.starts_with('A'),
        "anh" => lowercase(words.next().unwrap_or("")) == "tiếng",
        "chỉ" => lowercase(words.next().unwrap_or("")) == "chứng",
        "giấy" | "khổ" | "tờ" | "bìa" | "cỡ" | "in" | "vẽ" | "đồ" | "liệu" | "mẫu" => {
            raw.starts_with('A') && raw.len() <= 3
        }
        _ => false,
    }
}

// Telex normally passes digits straight through. A row digit can confirm
// an uppercase column that happened to contain Telex commands (AX8).
pub fn column_candidate(word: &super::Word) -> bool {
    (2..=3).contains(&word.raw().len())
        && word.text != word.raw()
        && word.can_correct()
        && word.raw().bytes().all(|b| b.is_ascii_uppercase())
}

pub fn column_edit(left: &str, word: &super::Word) -> Option<Edit> {
    let prior = left.strip_suffix(&word.text)?.strip_suffix(' ')?;
    (column_candidate(word) && code_context(prior, word.raw())).then(|| Edit {
        old: word.text.clone(),
        new: word.raw().into(),
    })
}

// A VNI digit left literal or repeated normally blocks automatic edits.
// Allow only the narrow name/cell checks through, never a generic correction.
pub fn needs_context(word: &super::Word, flags: u32) -> bool {
    if flags & ENGLISH != 0 || word.continued {
        return false;
    }
    if flags & VNI != 0
        && (name_keys(word, flags) || (word.text != word.raw() && cell_keys(word.raw())))
    {
        return true;
    }
    // A repeated key (e.g. pass@) still belongs to the literal address.
    (flags & VNI == 0 && !word.manual && word.text != word.raw())
        || (word.can_correct() && flags & (SPELL | ACCENTS | ABBR | JOINED) != 0)
}

fn special_spelling<'a>(prefix: &str, word: &'a super::Word, flags: u32) -> Option<&'a str> {
    let prior = prefix.strip_suffix(' ')?;
    if flags & VNI != 0 && cell_keys(word.raw()) && code_context(prior, word.raw()) {
        return Some(word.raw());
    }
    if name_keys(word, flags) {
        let mut parts = context_words(prior);
        let last = lowercase(parts.next()?);
        let first = lowercase(parts.next()?);
        if matches!(
            (first.as_ref(), last.as_ref()),
            ("định", "lý" | "lí") | ("hệ" | "công", "thức")
        ) {
            return Some("Viète");
        }
    }
    None
}

// A visible extension can already be correct after a Telex escape.
// Use it for both the current token and a pending filename stem, including
// paths in URLs. Other address components still use the exact keys typed.
fn boundary_spelling<'a>(prefix: &str, word: &'a super::Word, separator: char) -> &'a str {
    if separator != '@'
        && prefix.ends_with('.')
        && word.escaped_tone()
        && super::english::file_extension(prefix, &word.text)
        && !prefix
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("")
            .contains('@')
    {
        &word.text
    } else {
        word.raw()
    }
}

// One boundary decision for the editor and Portable. Keep host-specific
// key handling outside this function. The second string is the exact undo text.
pub fn finish(
    left: &str,
    word: &super::Word,
    flags: u32,
    separator: char,
    expand: impl FnOnce(&str, &str) -> Option<(Edit, String)>,
) -> Option<(Edit, String)> {
    if !needs_context(word, flags) || !super::typing::delimiter(separator) {
        return None;
    }
    let prefix = left.strip_suffix(&word.text)?;
    if flags & ABBR != 0 && word.can_correct() {
        if let Some(pair) = expand(left, word.raw()).filter(|(op, _)| op.old == word.text) {
            return Some(pair);
        }
    }
    if let Some(replacement) = special_spelling(prefix, word, flags) {
        let op = Edit::change(&word.text, replacement.to_owned())?;
        return Some((op, word.text.clone()));
    }
    // Personal expansions have priority. The caller retains the previous
    // spelling for the same one-key undo used by spelling corrections.
    if flags & VNI == 0
        && word.text != boundary_spelling(prefix, word, separator)
        && (super::english::address(prefix, word.raw(), separator)
            || (!word.repeated_tone && super::english::literal(word.raw()))
            || (!word.repeated_tone
                && matches!(
                    separator,
                    ' ' | '.'
                        | ','
                        | '!'
                        | '?'
                        | ':'
                        | ';'
                        | '\r'
                        | ')'
                        | ']'
                        | '"'
                        | '\''
                        | '”'
                        | '’'
                        | '»'
                        | '…'
                )
                && (super::english::contextual(prefix, word.raw())
                    || (flags & JOINED == 0
                        && super::english::exact_root(word.raw(), &word.text)))))
    {
        return Some((
            Edit {
                old: word.text.clone(),
                new: word.raw().into(),
            },
            word.text.clone(),
        ));
    }
    if !word.can_correct()
        || flags & (SPELL | ACCENTS) == 0
        || !matches!(separator, ' ' | '.' | ',' | '!' | '?' | '\r' | ';' | ':')
    {
        return None;
    }
    let op = at_boundary(left, flags, separator, Some(&word.text))?;
    let original = op.old.clone();
    Some((op, original))
}
pub fn correction(s: &str, flags: u32) -> Option<Edit> {
    at_boundary(s, flags, '\r', None)
}

// Keep one unresolved edit. Only a later @ or extension can confirm an
// address or file, and a later word can disambiguate some common phrases.
#[derive(Default)]
pub struct Pending(Option<Box<Edit>>);

impl Pending {
    pub fn active(&self) -> bool {
        self.0.is_some()
    }
    pub fn clear(&mut self) {
        self.0 = None;
    }

    fn remember_reverse(&mut self, op: &Edit) {
        self.0 = Some(Box::new(Edit {
            old: format!("{} ", op.new),
            new: format!("{} ", op.old),
        }));
    }

    fn phrase_matches(saved: &str, next: &str) -> bool {
        match saved {
            "may tinh " => matches!(next, "tế" | "ý" | "xảo" | "mắt" | "khiết"),
            "sử lý " => matches!(next, "giải" | "thú"),
            "chân trọng " => next == "tài",
            "thêm tối " | "Thêm tối " => matches!(next, "đa" | "thiểu" | "nay" | "mai"),
            "thêm sáng " | "Thêm sáng " => matches!(next, "kiến" | "tạo" | "nay" | "mai"),
            "rết lại " | "Rết lại " => matches!(next, "bò" | "chạy" | "cắn" | "chui"),
            s if s.eq_ignore_ascii_case("theme theo ") => next == "mùa",
            s if s.eq_ignore_ascii_case("theme mặc ") => next == "định",
            _ => super::english::followed_by(saved.trim_end(), next),
        }
    }

    pub fn finish(
        &mut self,
        left: &str,
        word: &super::Word,
        flags: u32,
        separator: char,
        expand: impl FnOnce(&str, &str) -> Option<(Edit, String)>,
    ) -> Option<(Edit, String)> {
        let previous = self.0.take();
        let mut expanded = false;
        let edit = finish(left, word, flags, separator, |left, raw| {
            let pair = expand(left, raw);
            expanded = pair.is_some();
            pair
        });
        if expanded
            || flags & ENGLISH != 0
            || word.continued
            || word.manual
            || word.text.is_empty()
            || !super::typing::delimiter(separator)
        {
            return edit;
        }
        // Some Vietnamese pairs are indistinguishable until the following
        // word. Save only a correction we actually made, never a user's
        // explicit "máy tính" or "xử lý".
        if let Some((op, _)) = &edit {
            let prior = || context_words(left.strip_suffix(&op.old).unwrap_or(""));
            let cue = || lowercase(prior().next().unwrap_or(""));
            if separator == ' '
                && match op.old.as_str() {
                    "chân trọng" => true,
                    "sử lý" => matches!(cue().as_ref(), "bộ" | "quốc"),
                    "may tinh" => {
                        // A shop and its verb can be separated by a place
                        // name ("tiệm may ở Huế may tinh tế").
                        matches!(cue().as_ref(), "học" | "chỉ" | "dạy" | "tập" | "mẫu")
                            || prior().take(8).any(|w| w.eq_ignore_ascii_case("may"))
                    }
                    _ => false,
                }
            {
                self.remember_reverse(op);
                return edit;
            }
        }
        let raw = boundary_spelling(left.strip_suffix(&word.text).unwrap_or(""), word, separator);
        let changed = raw != word.text;
        let joiner = matches!(separator, '.' | '+' | '_' | '-');
        if let Some(mut part) = previous {
            if let Some(prefix) = left
                .strip_suffix(&word.text)
                .filter(|s| s.ends_with(&part.old))
            {
                let phrase = part.old.ends_with(' ');
                let next = match &edit {
                    None => &word.text,
                    Some((op, _)) if op.old == word.text && op.new == raw => &op.new,
                    _ => return edit,
                };
                // "thêm theo" is ordinary Vietnamese. Wait for the
                // complete UI phrase before restoring "theme theo mùa".
                if separator == ' '
                    && part.new.eq_ignore_ascii_case("theme ")
                    && matches!(next.as_str(), "theo" | "mặc")
                {
                    for s in [&mut part.old, &mut part.new] {
                        s.push_str(next);
                        s.push(' ');
                    }
                    self.0 = Some(part);
                    return edit;
                }
                let confirmed = if phrase {
                    matches!(
                        separator,
                        ' ' | '.' | ',' | '!' | '?' | '\r' | ';' | ':' | '"' | ')' | '”'
                    ) && Self::phrase_matches(&part.new, next)
                } else {
                    separator == '@' || super::english::file_extension(prefix, raw)
                };
                if confirmed && part.old.len() + word.text.len() <= CONTEXT {
                    part.old.push_str(&word.text);
                    part.new.push_str(if phrase { next } else { raw });
                    if separator == ' '
                        && phrase
                        && matches!(
                            part.old.as_str(),
                            "thêm tối"
                                | "Thêm tối"
                                | "thêm sáng"
                                | "Thêm sáng"
                                | "rết lại"
                                | "Rết lại"
                        )
                    {
                        self.remember_reverse(&part);
                    }
                    let original = part.old.clone();
                    return Some((*part, original));
                }
                if !phrase
                    && joiner
                    && part.old.len() + word.text.len() <= 32
                    && (!changed || super::english::is_root(raw))
                {
                    part.old.push_str(next);
                    part.new.push_str(raw);
                    part.old.push(separator);
                    part.new.push(separator);
                    self.0 = Some(part);
                    return edit;
                }
            }
        }
        if flags & VNI == 0
            && changed
            && edit.is_none()
            && raw.len() <= 20
            && ((joiner && super::english::is_root(raw))
                || (separator == ' '
                    && !word.repeated_tone
                    && super::english::has_followers(raw)
                    && !(raw.eq_ignore_ascii_case("test")
                        && left
                            .strip_suffix(&word.text)
                            .is_some_and(super::english::food_context))))
            && left.ends_with(&word.text)
        {
            self.0 = Some(Box::new(Edit {
                old: format!("{}{separator}", word.text),
                new: format!("{raw}{separator}"),
            }));
        }
        edit
    }
}

// Only inspect earlier words for ambiguous matches, without crossing punctuation.
fn before_word(ctx: &str) -> &str {
    split(ctx.trim_end_matches(' ')).0.trim_end_matches(' ')
}

fn preceding(ctx: &str) -> &str {
    split(before_word(ctx)).1
}

fn clause_before(ctx: &str) -> impl Iterator<Item = &str> {
    before_word(ctx)
        .rsplit(|c: char| !c.is_alphabetic() && c != ' ')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .rev()
}

fn preserve_reading(ctx: &str, prev: &str, key: &str, separator: char) -> bool {
    match (prev, key) {
        // Explicit accents distinguish these from "tren ban" and "cai ban".
        ("trên" | "cái", "ban") => true,
        ("may", "tinh") => {
            // Check only this clause. A reference to clothing can be a
            // few words away, as in "mô tả áo dài là may tinh tế".
            match lowercase(preceding(ctx)).as_ref() {
                "thợ" | "đường" | "hàng" | "nghề" | "mũi" | "khâu" | "vải" | "nét" | "kim"
                | "xưởng" | "rập" | "cắt" | "tiệm" | "máy" | "đồ" | "tổ" | "cách" | "người"
                | "nhà" => true,
                "thuật" => matches!(
                    lowercase(preceding(before_word(ctx))).as_ref(),
                    "kỹ" | "nghệ"
                ),
                "nhân" => lowercase(preceding(before_word(ctx))) == "công",
                "chỉ" => lowercase(preceding(before_word(ctx))) == "sợi",
                "ghi" | "cụm" | "chữ" | "đọc" | "viết" | "chỗ" | "đổi" => true,
                "mua" | "bán" | "dùng" | "chiếc" | "cái" | "sửa" | "bật" | "tắt" => {
                    false
                }
                _ => clause_before(ctx).take(8).any(|w| {
                    matches!(
                        lowercase(w).as_ref(),
                        "áo" | "quần" | "váy" | "đầm" | "thêu" | "thợ" | "vải"
                    )
                }),
            }
        }
        ("xin", "chao") => !preceding(ctx).is_empty() && separator != '\r',
        // Punctuation alone cannot disambiguate a fragment. Keep the
        // greeting on submission, with explicit "chào", or after "xin".
        ("chao", "ban") => separator != '\r' && lowercase(preceding(ctx)) != "xin",
        ("cơm", "chua") => {
            let subject = preceding(before_word(ctx));
            lowercase(preceding(ctx)) != "ăn"
                || matches!(
                    lowercase(subject).as_ref(),
                    "thích" | "món" | "thử" | "tập" | "muốn" | "về" | "không"
                )
                || (separator == ' ' && !subject.is_empty())
        }
        ("ngay", "mai") => {
            before_word(ctx).ends_with(['"', '“', '«'])
                || clause_before(ctx).take(8).any(|w| !w.is_ascii())
        }
        _ => false,
    }
}

// A spelling pair can straddle two separate expressions. Consult the
// preceding word only on a direct match, before editing either word.
fn preserve_spelling(ctx: &str, prev: &str) -> bool {
    let cue = lowercase(preceding(ctx));
    match prev {
        "xúc" => matches!(cue.as_ref(), "cảm" | "tiếp" | "bức"),
        "sát" => matches!(
            cue.as_ref(),
            "cảnh" | "giám" | "kiểm" | "khảo" | "quan" | "trinh" | "ma"
        ),
        "chân" => matches!(
            cue.as_ref(),
            "bàn"
                | "đôi"
                | "ngón"
                | "bước"
                | "cẳng"
                | "gót"
                | "dưới"
                | "đau"
                | "trúng"
                | "vào"
                | "cổ"
                | "cá"
                | "chạm"
                | "tác"
                | "ống"
        ),
        "sử" => match cue.as_ref() {
            "lịch" | "tiểu" | "sách" | "biên" | "dã" | "thông" | "cổ" | "chính" | "môn" | "dạy"
            | "viết" | "đọc" | "cuốn" | "dòng" | "học" | "niên" => true,
            // “Quốc” is also a person's name in “nhờ Quốc xử lý”.
            "quốc" => {
                preceding(ctx) != "Quốc"
                    || matches!(
                        lowercase(preceding(before_word(ctx))).as_ref(),
                        "bộ" | "sách" | "cuốn" | "đọc" | "viết" | "biên"
                    )
            }
            "cứu" => lowercase(preceding(before_word(ctx))) == "nghiên",
            "viên" => lowercase(preceding(before_word(ctx))) == "giáo",
            // "bộ sử" can refer to a history book, but "bộ sử lý" alone
            // is also a common misspelling of the processor in a computer.
            "bộ" => matches!(
                lowercase(preceding(before_word(ctx))).as_ref(),
                "về" | "cuốn" | "đọc" | "viết" | "phần" | "đoạn" | "cụm" | "đến"
            ),
            _ => false,
        },
        "sẵn" => matches!(
            cue.as_ref(),
            "có" | "bị"
                | "lắp"
                | "lát"
                | "để"
                | "dựng"
                | "trải"
                | "chừa"
                | "làm"
                | "đặt"
                | "đúc"
                | "đóng"
                | "thuê"
                | "lót"
                | "kế"
                | "xây"
                | "mua"
                | "dọn"
                | "chọn"
                | "mang"
                | "trí"
                | "đổ"
                | "tháo"
        ),
        _ => false,
    }
}

fn at_boundary(s: &str, flags: u32, separator: char, active: Option<&str>) -> Option<Edit> {
    let (ctx, last) = split(s);
    if last.is_empty()
        || active.is_some_and(|text| text != last)
        || last.len() > 24
        || !usable(s)
        || last.chars().skip(1).any(char::is_uppercase)
    {
        return None;
    }
    let low = lowercase(last);
    let key = folded(&low);
    if !key.is_ascii() || key.len() > 8 {
        return None;
    }
    // Check the final word first. Most accented syllables need no
    // previous-token scan, allocation or lookup of the preceding word.
    let previous = || {
        ctx.strip_suffix(' ')
            .filter(|v| usable(v))
            .map(|v| split(v).1)
            .unwrap_or("")
    };
    let recognized = low.is_ascii() && known_key(&low, &key);
    if flags & SPELL != 0 {
        let pair = match low.as_ref() {
            "dụm" => Some(("giành", "dành", "dụm")),
            "lý" => Some(("sử", "xử", "lý")),
            "xắc" => Some(("xuất", "xuất", "sắc")),
            "sàn" => Some(("sẵn", "sẵn", "sàng")),
            "tích" => Some(("xúc", "súc", "tích")),
            "trọng" => Some(("chân", "trân", "trọng")),
            "nhập" => Some(("sát", "sáp", "nhập")),
            "hạn" => Some(("chẵng", "chẳng", "hạn")),
            "voi" => Some(("thuyet", "tuyệt", "vời")),
            "tã" => Some(("chính", "", "tả")),
            "lổi" => Some(("sửa", "", "lỗi")),
            "nghỉ" => Some(("suy", "", "nghĩ")),
            "xung" => Some(("bổ", "", "sung")),
            _ => None,
        };
        if let Some((source, first, second)) = pair {
            let prev = previous();
            if lowercase(prev) == source {
                if first.is_empty() {
                    return Edit::change(last, case_like(last, second));
                }
                if preserve_spelling(ctx, source) {
                    return None;
                }
                let old = &s[ctx.len() - prev.len() - 1..];
                return Edit::change(
                    old,
                    format!("{} {}", case_like(prev, first), case_like(last, second)),
                );
            }
        }
        if !recognized {
            if let Some(target) =
                typo(&low, &key).filter(|_| low.is_ascii() || !known_key(&low, &key))
            {
                return Edit::change(last, case_like(last, target));
            }
        }
    }
    if flags & ACCENTS == 0 || !low.is_ascii() {
        return None;
    }
    let prev = previous();
    let p = lowercase(prev);
    if prev == "việt" && key == "nam" {
        return Edit::change(&s[ctx.len() - prev.len() - 1..], "Việt Nam".into());
    }
    // Preserve names in the middle of a sentence. Fixed expressions are
    // the only context allowed to override a known unaccented reading.
    if last.starts_with(char::is_uppercase)
        && recognized
        && !matches!(key.as_ref(), "viet" | "nam" | "noi" | "khong")
    {
        return None;
    }
    // Use the actual accented predecessor. "tôi" and "tối" share
    // a lookup key, but typing one must not authorize a rule for the other.
    if let Some((a, b)) = phrase(&folded(&p), &key) {
        if (!p.is_ascii() && p != a.to_lowercase()) || preserve_reading(ctx, &p, &key, separator) {
            return None;
        }
        if p.is_ascii() && p != a && !prev.chars().skip(1).any(char::is_uppercase) {
            let old = &s[ctx.len() - prev.len() - 1..];
            return Edit::change(
                old,
                format!("{} {}", case_like(prev, a), case_like(last, b)),
            );
        }
        return Edit::change(last, case_like(last, b));
    }
    // Words with several common readings wait for a matching phrase.
    // Do not decide on a raw token from overall frequency alone.
    if key == "troi"
        && p == "nay"
        && ctx
            .trim_end()
            .rsplit_once(' ')
            .and_then(|(s, _)| s.split_whitespace().next_back())
            .is_some_and(|w| w.to_lowercase() == "hôm")
    {
        return Edit::change(last, case_like(last, "trời"));
    }
    if matches!(
        key.as_ref(),
        "toi" | "ban" | "mai" | "hay" | "muon" | "chuc" | "tuyet" | "troi" | "yeu"
    ) {
        return None;
    }
    // Preserve the standard high-frequency shorthand khong → không.
    if recognized && key != "khong" {
        return None;
    }
    let sure = match key.as_ref() {
        "khong" => "không",
        "nguoi" => "người",
        "tieng" => "tiếng",
        "duoc" => "được",
        "nhieu" => "nhiều",
        "dep" => "đẹp",
        "tung" | "go" | "goc" | "anh" | "em" | "con" | "xin" | "nam" | "sao" | "the" | "to"
        | "in" | "on"
            if p.is_empty() =>
        {
            return None
        }
        _ => "",
    };
    if !sure.is_empty() {
        return Edit::change(last, case_like(last, sure));
    }
    if p.is_empty()
        || key.len() < 2
        || matches!(
            key.as_ref(),
            "go" | "goc" | "anh" | "xin" | "sao" | "con" | "em" | "the"
        )
    {
        return None;
    }
    let mut scores = ranked(ctx, &key, false);
    let (id, score) = scores.next()?;
    let best = entry(id);
    // Require a clear two-to-one lead and real evidence in context.
    if score < best.freq.min(2500) + 120 + 300 || scores.next().is_some_and(|(_, s)| s * 2 >= score)
    {
        return None;
    }
    Edit::change(last, case_like(last, best.word))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn convert(line: &str, flags: u32) -> String {
        let mut s = String::new();
        for w in line.split_whitespace() {
            s.push_str(w);
            if let Some(edit) = correction(&s, flags) {
                assert!(s.ends_with(&edit.old));
                s.truncate(s.len() - edit.old.len());
                s.push_str(&edit.new);
            }
            s.push(' ');
        }
        s.trim_end().to_string()
    }
    #[test]
    fn context_and_spelling() {
        for (line, out) in [
            ("Xin chao ban", "Xin chào bạn"),
            ("Hom nay troi dep qua", "Hôm nay trời đẹp quá"),
            ("toi", "toi"),
            (
                "không có từ điển tiếng Anh hay sao",
                "không có từ điển tiếng Anh hay sao",
            ),
            ("anh hay", "anh hay"),
            ("ăn chao", "ăn chao"),
            ("Anh Minh", "Anh Minh"),
            ("anh khoe", "anh khoe"),
            ("hồng nhung", "hồng nhung"),
            ("người cha", "người cha"),
            ("đi qua", "đi qua"),
            ("ngày mai", "ngày mai"),
            ("của ba", "của ba"),
            ("bánh tét", "bánh tét"),
            ("toi di", "tôi đi"),
            ("Khong", "Không"),
            ("có hay không", "có hay không"),
            ("nhà kho", "nhà kho"),
            ("gọi Minh", "gọi Minh"),
            ("Mai sang chơi", "Mai sang chơi"),
            ("Anh Hay", "Anh Hay"),
            ("Anh hãy", "Anh hãy"),
            ("toi nay", "tối nay"),
            ("cu toi", "củ tỏi"),
            ("buoi toi", "buổi tối"),
            ("toi dang lam viec", "tôi đang làm việc"),
            ("toi yeu ban", "tôi yêu bạn"),
            ("cam on ban rat nhieu", "cảm ơn bạn rất nhiều"),
            ("toi la nguoi viet nam", "tôi là người Việt Nam"),
            ("cai ban", "cái bàn"),
            ("ban hang", "bán hàng"),
            ("an com chua", "ăn cơm chưa"),
            ("toi dang go tieng viet", "tôi đang gõ tiếng Việt"),
            ("khôgn", "không"),
            ("Thuyệt vời", "Tuyệt vời"),
            ("suy nghỉ", "suy nghĩ"),
            ("bổ xung", "bổ sung"),
            ("sử lý", "xử lý"),
            ("ngừoi", "người"),
            ("backspace", "backspace"),
            ("name@khogn", "name@khogn"),
            ("URL_KHONG", "URL_KHONG"),
            ("go", "go"),
            ("goc", "goc"),
        ] {
            assert_eq!(convert(line, ALL), out, "{line}");
        }
    }
    #[test]
    fn spelling_pairs_inside_longer_expressions() {
        for text in [
            "cảm xúc tích",
            "tiếp xúc tích",
            "cảnh sát nhập",
            "giám sát nhập",
            "ngón chân trọng",
            "đôi chân trọng",
            "lịch sử lý",
            "nhà nghiên cứu sử lý",
            "chọn sẵn sàn",
            "dựng sẵn sàn",
            "bố trí sẵn sàn",
        ] {
            assert_eq!(correction(text, SPELL), None, "{text}");
        }
        for (text, expected) in [
            ("ý kiến xúc tích", "ý kiến súc tích"),
            ("sát nhập", "sáp nhập"),
            ("chân trọng", "trân trọng"),
            ("bộ sử lý", "bộ xử lý"),
            ("nhờ Quốc sử lý", "nhờ Quốc xử lý"),
            ("đã sẵn sàn", "đã sẵn sàng"),
        ] {
            assert_eq!(convert(text, SPELL), expected);
            assert_eq!(correction(text, ACCENTS), None);
        }
    }
    #[test]
    fn accent_priority_and_ambiguous_readings() {
        for (input, expected) in [
            ("hãy", "hãy"),
            ("toi", "toi"),
            ("ban", "ban"),
            ("mai", "mai"),
            ("hay", "hay"),
            ("toi di", "tôi đi"),
            ("toi nay", "tối nay"),
            ("cu toi", "củ tỏi"),
            ("ban be", "bạn bè"),
            ("cai ban", "cái bàn"),
            ("ban hang", "bán hàng"),
            ("tieng Anh hay sao", "tiếng Anh hay sao"),
            ("Anh Minh", "Anh Minh"),
            ("khong", "không"),
            ("Xin chao ban", "Xin chào bạn"),
            ("muon", "muon"),
            ("toi muon", "tôi muốn"),
            ("cho muon", "cho mượn"),
            ("ve muon", "về muộn"),
            ("chuc", "chuc"),
            ("chuc mung", "chúc mừng"),
            ("chuc nang", "chức năng"),
            ("tuyet roi", "tuyết rơi"),
            ("tuyet voi", "tuyệt vời"),
            ("troi qua", "trôi qua"),
            ("troi mua", "trời mưa"),
            ("suy yeu", "suy yếu"),
            ("tình yeu", "tình yêu"),
            ("user@toi di", "user@toi di"),
            ("abc.khong", "abc.khong"),
            ("a_ban be", "a_ban be"),
            ("https://toi di", "https://toi di"),
            ("tôi nay", "tôi nay"),
            ("tối di", "tối di"),
            ("tuyết voi", "tuyết voi"),
            ("bạn hang", "bạn hang"),
            ("điện thoại", "điện thoại"),
        ] {
            for flags in [ACCENTS, DEFAULTS, DEFAULTS | JOINED, DEFAULTS | VNI] {
                assert_eq!(convert(input, flags), expected, "{input}, {flags}");
            }
            assert_eq!(convert(input, 0), input);
        }
    }

    #[test]
    fn ambiguous_phrases_respect_the_surrounding_clause() {
        for text in [
            "ở trên ban",
            "cái ban",
            "Đường may tinh",
            "lịch sử lý",
            "tiểu sử lý",
            "gửi tai nghe ngay mai",
            "có sẵn sàn",
            "lát sẵn sàn",
            "mình muốn đi ngay mai",
            "thích ăn cơm chua",
            "hay sao",
        ] {
            for sep in [' ', ',', '.', '?', '!', ':', ';', '\r'] {
                assert_eq!(
                    at_boundary(text, DEFAULTS, sep, None),
                    None,
                    "{text} {sep:?}"
                );
            }
        }
        for text in ["Mình xin chao", "Chao ban", "Cậu ăn cơm chua"] {
            assert_eq!(at_boundary(text, DEFAULTS, ' ', None), None, "{text}");
        }
        for text in ["Mình xin chao", "Chao ban"] {
            for separator in [',', '.', '?', '!', ':', ';'] {
                assert_eq!(at_boundary(text, DEFAULTS, separator, None), None, "{text}");
            }
        }
        for (text, expected) in [
            ("xin chao ban", "xin chào bạn"),
            ("chao ban", "chào bạn"),
            ("an com chua", "ăn cơm chưa"),
            ("mua may tinh", "mua máy tính"),
            ("đây là may tinh", "đây là máy tính"),
            ("mặc áo đi mua may tinh", "mặc áo đi mua máy tính"),
            ("ngay mai", "ngày mai"),
            ("tren ban", "trên bàn"),
            ("sử lý", "xử lý"),
            ("đã sẵn sàn", "đã sẵn sàng"),
        ] {
            assert_eq!(convert(text, DEFAULTS), expected);
        }
    }

    #[test]
    fn contextual_telex_respects_boundaries_and_personal_codes() {
        let mut w = crate::Word::default();
        for ch in "theme".chars() {
            w.press_configured(ch, JOINED);
        }
        assert_eq!(w.text, "thêm");
        for prefix in [
            "",
            "muốn ",
            "chọn ",
            "đổi ",
            "thêm. ",
            "thêm\n ",
            "thêm\t",
            "thêm ",
            "thêm/",
            "thêm abc",
            "my.dark ",
            "https://dark ",
            "khôngthêm ",
        ] {
            let full = format!("{prefix}{}", w.text);
            let expected = prefix == "thêm ";
            for mode in [0, JOINED, JOINED | VNI, JOINED | ENGLISH] {
                let edit = finish(&full, &w, mode, ' ', |_, _| panic!());
                assert_eq!(
                    edit.is_some(),
                    expected && mode & (ENGLISH | VNI) == 0,
                    "{prefix:?} {mode}"
                );
            }
        }
        for sep in [' ', '.', ',', '!', '?', ':', ';', ')', '”', '\r'] {
            let (op, undo) = finish("THÊM “thêm", &w, JOINED, sep, |_, _| panic!()).unwrap();
            assert_eq!(op.old, "thêm");
            assert_eq!(op.new, "theme");
            assert_eq!(undo, "thêm");
        }
        // A literal @ starts an email domain even outside a theme hint.
        let (mail, original) = finish("gửi thêm", &w, JOINED, '@', |_, _| panic!()).unwrap();
        assert_eq!(mail.new, "theme");
        assert_eq!(original, "thêm");
        for sep in ['/', '_', '\\', '=', '-'] {
            assert!(finish("thêm thêm", &w, JOINED, sep, |_, _| panic!()).is_none());
        }
        for code in ["thêm", "theme"] {
            let table = crate::typing::ExpansionTable::new(format!("{code}=ưu tiên"));
            let (op, _) = finish("thêm thêm", &w, JOINED | ABBR, ' ', |l, r| {
                table.expand(l, r)
            })
            .unwrap();
            assert_eq!(op.new, "ưu tiên");
        }
    }

    #[test]
    fn finish_respects_personal_codes_manual_edits_and_boundaries() {
        let table =
            super::super::typing::ExpansionTable::new("khong=riêng\nđc=được\nddc=phím".into());
        for (mode, keys, out) in [
            (0, "ddc", "được"),
            (VNI, "d9c", "được"),
            (0, "khong", "riêng"),
        ] {
            let mut word = super::super::Word::default();
            for ch in keys.chars() {
                word.press_configured(ch, mode);
            }
            for sep in [' ', '.', ',', '!', '?', ':', ';', '\r'] {
                let (op, _) = finish(&word.text, &word, DEFAULTS | mode, sep, |left, raw| {
                    table.expand(left, raw)
                })
                .unwrap();
                assert_eq!(op.new, out);
            }
        }
        let mut word = super::super::Word::default();
        for ch in "khong".chars() {
            word.press(ch);
        }
        assert_eq!(
            finish("khong", &word, ACCENTS, ' ', |_, _| panic!())
                .unwrap()
                .0
                .new,
            "không"
        );
        assert!(finish("other", &word, DEFAULTS, ' ', |_, _| panic!()).is_none());
        assert!(finish("khong", &word, DEFAULTS | ENGLISH, ' ', |_, _| panic!()).is_none());
        word.press('\u{1b}');
        assert!(finish("khong", &word, DEFAULTS, ' ', |_, _| panic!()).is_none());
    }
    #[test]
    fn independent_switches() {
        assert_eq!(convert("khogn xin chao", SPELL), "không xin chao");
        assert_eq!(convert("khogn xin chao", ACCENTS), "khogn xin chào");
        assert_eq!(convert("khogn xin chao", 0), "khogn xin chao");
    }
    #[test]
    fn lazy_ranking_matches_full_sort() {
        for ctx in ["", "Tôi muốn ", "Hôm nay trời ", "tiếng "] {
            let (a, b) = history(ctx);
            for (key, prefix) in [
                ("c", true),
                ("t", true),
                ("vi", true),
                ("anh", false),
                ("xzz", true),
            ] {
                let mut all = Vec::new();
                for id in 1..=size() {
                    let e = entry(id);
                    let spelling = fold(e.word);
                    if spelling == key || (prefix && spelling.starts_with(key)) {
                        let bonus = if spelling == key { 120 } else { 0 };
                        all.push((id, e.freq.min(2500) + bonus));
                    }
                }
                if b != 0 {
                    for (first, weight) in [(0, 18), (a, 110)] {
                        if first == 0 && weight == 110 {
                            continue;
                        }
                        for (id, n) in continuations(first, b) {
                            if let Some((_, score)) = all.iter_mut().find(|v| v.0 == id) {
                                *score += (n + 10) * weight;
                            }
                        }
                    }
                }
                all.sort_by_key(|&(id, score)| (Reverse(score), id));
                assert_eq!(ranked(ctx, key, prefix).collect::<Vec<_>>(), all);
            }
        }
    }
    #[test]
    fn known_readings_resist_statistical_overrides() {
        for i in (0..GRAMS.len()).step_by(8) {
            let a = num(GRAMS, i);
            let b = num(GRAMS, i + 2);
            let c = num(GRAMS, i + 4);
            let key = std::str::from_utf8(key_bytes(c)).unwrap();
            if !known(key) || key == "khong" || phrase(&fold(entry(b).word), key).is_some() {
                continue;
            }
            let prev = entry(b).word;
            if prev == "việt" && key == "nam" {
                continue;
            }
            let input = if a == 0 {
                format!("{prev} {key}")
            } else {
                format!("{} {prev} {key}", entry(a).word)
            };
            assert_eq!(correction(&input, ACCENTS), None, "{input}");
        }
    }
    #[test]
    fn model_consistency() {
        for id in 1..=size() {
            let item = entry(id);
            assert_eq!(fold(item.word).as_bytes(), key_bytes(id));
            assert_eq!(lookup(item.word), id);
            for (_, n) in continuations(0, id) {
                assert!(n > 0);
            }
        }
        for i in 0..GRAMS.len() / 8 {
            for off in [0, 2, 4] {
                assert!(num(GRAMS, i * 8 + off) <= size());
            }
        }
    }
}
