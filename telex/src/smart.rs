//! Immutable on-disk lexicon. Word IDs are one-based. Zero denotes no context.
use super::fold::fold;
use std::{cmp::Reverse, collections::BinaryHeap};
const LEX: &[u8] = include_bytes!("lex.bin");
const GRAMS: &[u8] = include_bytes!("context.bin");
pub const SPELL: u32 = 1;
pub const ACCENTS: u32 = 2;
pub const PREDICT: u32 = 4;
// Reserved for backups made by 1.3.0. These two Telex rules now always apply.
pub const LEGACY: u32 = 8 | 128;
pub const CAPS: u32 = 16;
pub const ABBR: u32 = 32;
pub const SELECT_ESC: u32 = 64;
pub const EXTRA: u32 = CAPS | ABBR | SELECT_ESC;
pub const PERSONAL: u32 = 256;
pub const DEFAULTS: u32 = SPELL | ACCENTS | PREDICT | EXTRA;
pub const ENGLISH: u32 = 512;
pub const VNI: u32 = 1024;
pub const UI_EN: u32 = 2048;
pub const JOINED: u32 = 4096;
pub const DARK: u32 = 8192;
pub const SYSTEM_THEME: u32 = 16384;
pub const THEME_MASK: u32 = DARK | SYSTEM_THEME;
pub const ALL: u32 = DEFAULTS | PERSONAL | ENGLISH | VNI | UI_EN | JOINED | THEME_MASK;
pub fn dictionary_len() -> usize {
    size() + 1
}
pub fn word_id(word: &str) -> usize {
    let w = word.to_lowercase();
    let id = lookup(&w);
    if id != 0 && entry(id).word == w {
        id
    } else {
        0
    }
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
    let k = fold(word);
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
    let b = lookup(&it.next().unwrap_or("").to_lowercase());
    let a = lookup(&it.next().unwrap_or("").to_lowercase());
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
    !s.split_whitespace().next_back().unwrap_or("").contains([
        '@', '/', '\\', ':', '_', '#', '=', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
    ])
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
    // Keep the rest available when previous suggestions are duplicates.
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
    pub fn accept(&self) -> String {
        format!("{} ", self.new)
    }
}
pub fn correction(s: &str, flags: u32) -> Option<Edit> {
    let (ctx, last) = split(s);
    if last.is_empty()
        || last.len() > 24
        || !usable(s)
        || last.chars().skip(1).any(char::is_uppercase)
    {
        return None;
    }
    let low = last.to_lowercase();
    let key = fold(&low);
    if !key.is_ascii() || key.len() > 8 {
        return None;
    }
    let prev = ctx.strip_suffix(' ').map(|v| split(v).1).unwrap_or("");
    let p = prev.to_lowercase();
    let pk = fold(&p);
    if flags & SPELL != 0 {
        if let Some(changed) = match (p.as_str(), low.as_str()) {
            ("giành", "dụm") => Some(("dành", "dụm")),
            ("sử", "lý") => Some(("xử", "lý")),
            ("xuất", "xắc") => Some(("xuất", "sắc")),
            ("sẵn", "sàn") => Some(("sẵn", "sàng")),
            ("xúc", "tích") => Some(("súc", "tích")),
            ("chân", "trọng") => Some(("trân", "trọng")),
            ("sát", "nhập") => Some(("sáp", "nhập")),
            ("chẵng", "hạn") => Some(("chẳng", "hạn")),
            ("thuyet", "voi") => Some(("tuyệt", "vời")),
            _ => None,
        } {
            let old = &s[ctx.len() - prev.len() - 1..];
            return Edit::change(
                old,
                format!(
                    "{} {}",
                    case_like(prev, changed.0),
                    case_like(last, changed.1)
                ),
            );
        }
        let manual = match (p.as_str(), low.as_str()) {
            ("chính", "tã") => Some("tả"),
            ("sửa", "lổi") => Some("lỗi"),
            ("suy", "nghỉ") => Some("nghĩ"),
            ("bổ", "xung") => Some("sung"),
            _ => typo(&low, &key),
        };
        if let Some(target) = manual {
            return Edit::change(last, case_like(last, target));
        }
    }
    if flags & ACCENTS == 0 || !low.is_ascii() {
        return None;
    }
    if prev == "việt" && key == "nam" {
        return Edit::change(&s[ctx.len() - prev.len() - 1..], "Việt Nam".into());
    }
    if let Some((a, b)) = phrase(&pk, &key) {
        if p.is_ascii() && p != a && !prev.chars().skip(1).any(char::is_uppercase) {
            let old = &s[ctx.len() - prev.len() - 1..];
            return Edit::change(
                old,
                format!("{} {}", case_like(prev, a), case_like(last, b)),
            );
        }
        if p.is_ascii() || p == a.to_lowercase() {
            return Edit::change(last, case_like(last, b));
        }
    }
    let sure = match key.as_str() {
        "toi" => return None,
        "minh" => "mình",
        "khong" => "không",
        "nhung" => "nhưng",
        "nguoi" => "người",
        "tieng" => "tiếng",
        "hom" => "hôm",
        "muon" => "muốn",
        "duoc" => "được",
        "nhieu" => "nhiều",
        "yeu" => "yêu",
        "troi" => "trời",
        "khoe" => "khỏe",
        "rat" => "rất",
        "chuc" => "chúc",
        "tuyet" => "tuyệt",
        "chao" => "chào",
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
            key.as_str(),
            "go" | "goc" | "anh" | "xin" | "sao" | "con" | "em" | "the"
        )
    {
        return None;
    }
    let mut scores = ranked(ctx, &key, false);
    let (id, score) = scores.next()?;
    let best = entry(id);
    if score < best.freq.min(2500) + 120 + 300
        || scores.next().is_some_and(|(_, s)| s * 3 > score * 2)
    {
        return None;
    }
    Edit::change(last, case_like(last, best.word))
}
pub fn suggestions(s: &str, flags: u32) -> Vec<Edit> {
    let mut out = vec![];
    if flags & PREDICT == 0 || !usable(s) {
        return out;
    }
    let (ctx, partial) = split(s);
    let low = partial.to_lowercase();
    let key = fold(&low);
    if !key.is_ascii() || key.len() > 8 {
        return out;
    }
    if let Some(fix) = correction(s, flags) {
        out.push(fix);
    }
    let mut scores = Vec::new();
    if key.is_empty() {
        let (a, b) = history(ctx);
        if b > 0 {
            if a > 0 {
                scores.extend(continuations(a, b).map(|(i, n)| (i, 10000 + n)));
            }
            scores.extend(continuations(0, b));
        }
        scores.sort_unstable_by_key(|&(_, n)| std::cmp::Reverse(n));
    }
    if partial.is_empty() && scores.len() < 3 {
        scores.extend(
            ["tôi", "bạn", "mình", "xin", "hôm"]
                .iter()
                .map(|s| (lookup(s), 0)),
        );
    }
    let matches = (!key.is_empty())
        .then(|| ranked(ctx, &key, true))
        .into_iter()
        .flatten();
    for (id, _) in scores.into_iter().chain(matches) {
        if id == 0 {
            continue;
        }
        let e = entry(id);
        let name = if e.word == "việt" && ctx.to_lowercase().ends_with("tiếng ") {
            "Việt"
        } else {
            e.word
        };
        let new = if s.trim().is_empty() || s.trim_end().ends_with(['.', '?', '!']) {
            case_like("A", name)
        } else {
            case_like(partial, name)
        };
        if out
            .iter()
            .any(|v| v.new.split_whitespace().next_back() == Some(new.as_str()))
        {
            continue;
        }
        if new == partial && !partial.is_empty() {
            continue;
        }
        out.push(Edit {
            old: partial.to_owned(),
            new,
        });
        if out.len() >= 3 {
            break;
        }
    }
    out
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
    fn choices() {
        for (s, first) in [
            ("Hôm nay trời ", "đẹp"),
            ("Xin ", "chào"),
            ("xin ch", "chào"),
            ("Tôi muốn ", "đi"),
            ("Tôi đang ", "làm"),
            ("Cảm ơn ", "bạn"),
            ("tiếng ", "Việt"),
        ] {
            let items = suggestions(s, ALL);
            assert_eq!(items[0].new, first, "{s}");
            assert_eq!(items.len(), 3);
            for opt in items {
                assert!(s.ends_with(&opt.old));
            }
        }
    }
    #[test]
    fn independent_switches() {
        assert_eq!(convert("khogn xin chao", SPELL), "không xin chao");
        assert_eq!(convert("khogn xin chao", ACCENTS), "khogn xin chào");
        assert_eq!(convert("khogn xin chao", PREDICT), "khogn xin chao");
        assert!(suggestions("Xin ", ALL ^ PREDICT).is_empty());
        assert_eq!(suggestions("Xin ", PREDICT)[0].new, "chào");
    }
    #[test]
    fn lazy_ranking_matches_full_sort() {
        // The UI normally uses three results, but it may skip the current
        // word and duplicates. Check the complete sequence, including ties.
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
