//! Incremental Telex with precomposed Unicode. No file or Windows dependencies.
mod fold;
pub use fold::fold;
pub mod smart;
pub mod typing;
pub mod vni;
pub fn revision_key(ch: char, vni: bool) -> bool {
    if vni {
        ch.is_ascii_digit()
    } else {
        is_revision_key(ch)
    }
}
pub const LIMIT: usize = 32;
const ROWS: [&str; 12] = [
    "aáàảãạ",
    "ăắằẳẵặ",
    "âấầẩẫậ",
    "eéèẻẽẹ",
    "êếềểễệ",
    "iíìỉĩị",
    "oóòỏõọ",
    "ôốồổỗộ",
    "ơớờởỡợ",
    "uúùủũụ",
    "ưứừửữự",
    "yýỳỷỹỵ",
];
fn lower(c: char) -> char {
    if c.is_ascii() {
        c.to_ascii_lowercase()
    } else {
        c.to_lowercase().next().unwrap_or(c)
    }
}
fn case(c: char, like: char) -> char {
    if like.is_uppercase() {
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}
fn strip(s: &mut [char]) -> usize {
    let mut tone = 0;
    for c in s {
        if c.is_ascii() {
            continue;
        }
        let base = lower(*c);
        if matches!(base, 'đ' | 'ă' | 'â' | 'ê' | 'ô' | 'ơ' | 'ư') {
            continue;
        }
        for row in ROWS {
            if let Some(t) = row.chars().position(|x| x == base) {
                if t != 0 {
                    tone = t;
                }
                *c = case(row.chars().next().unwrap(), *c);
                break;
            }
        }
    }
    tone
}
fn vowel(c: char) -> bool {
    matches!(
        lower(c),
        'a' | 'ă' | 'â' | 'e' | 'ê' | 'i' | 'o' | 'ô' | 'ơ' | 'u' | 'ư' | 'y'
    )
}
// Vietnamese spelling has one continuous vowel group. Filter impossible
// consonant clusters rather than guessing English from a fixed word list.
fn plausible(text: &str) -> bool {
    let mut consonants = [0; 3];
    let mut n = 0;
    let mut vowels = 0;
    for c in text.chars().map(lower) {
        if vowel(c) || (!c.is_ascii() && c != 'đ' && ROWS.iter().any(|r| r.contains(c))) {
            if vowels == 0 {
                if !matches!(
                    &consonants[..n],
                    b"" | b"b"
                        | b"c"
                        | b"ch"
                        | b"d"
                        | b"g"
                        | b"gh"
                        | b"h"
                        | b"k"
                        | b"kh"
                        | b"l"
                        | b"m"
                        | b"n"
                        | b"ng"
                        | b"ngh"
                        | b"nh"
                        | b"p"
                        | b"ph"
                        | b"q"
                        | b"r"
                        | b"s"
                        | b"t"
                        | b"th"
                        | b"tr"
                        | b"v"
                        | b"x"
                ) {
                    return false;
                }
                n = 0;
            } else if n != 0 || vowels >= 4 {
                return false;
            }
            vowels += 1;
        } else {
            if n == consonants.len() {
                return false;
            }
            consonants[n] = if c == 'đ' { b'd' } else { c as u8 };
            n += 1;
        }
    }
    vowels == 0
        || matches!(
            &consonants[..n],
            b"" | b"c" | b"ch" | b"m" | b"n" | b"ng" | b"nh" | b"p" | b"t"
        )
}

pub fn is_tone_key(ch: char) -> bool {
    matches!(lower(ch), 's' | 'f' | 'r' | 'x' | 'j' | 'z')
}

pub fn is_revision_key(ch: char) -> bool {
    is_tone_key(ch) || matches!(lower(ch), 'a' | 'e' | 'o' | 'w' | 'd')
}

/// A bounded edit in UTF-16 units relative to a collapsed caret.
#[derive(Debug)]
pub struct Revision {
    pub left: usize,
    pub right: usize,
    pub replacement: String,
}
pub fn revise(before: &[u16], after: &[u16], key: char) -> Option<Revision> {
    revise_mode(before, after, key, false)
}
pub fn revise_mode(before: &[u16], after: &[u16], key: char, vni: bool) -> Option<Revision> {
    let backspace = key == '\u{8}';
    if !revision_key(key, vni) && !backspace {
        return None;
    }
    let letter = |unit: &&u16| {
        char::from_u32(**unit as u32).is_some_and(|c| {
            c.is_ascii_alphabetic()
                || c == 'đ'
                || c == 'Đ'
                || ROWS.iter().any(|row| row.contains(lower(c)))
        })
    };
    let left = before.iter().rev().take_while(letter).count();
    let right = after.iter().take_while(letter).count();
    if backspace && (right != 0 || left == 0) {
        return None;
    }
    if left + right == 0 || left + right >= LIMIT {
        return None;
    }
    let mut original = String::from_utf16(&before[before.len() - left..]).ok()?;
    original.push_str(&String::from_utf16(&after[..right]).ok()?);
    // Allow a click on the first letter of a marked word. Don't consume
    // an ordinary initial 's' inserted before unmarked text.
    if (left == 0 && original.is_ascii()) || !plausible(&original) {
        return None;
    }
    let replacement = if backspace {
        erase(&original)
    } else if vni {
        vni::apply(&original, key)
    } else {
        type_key(&original, key)
    };
    let adjusted =
        backspace && replacement.chars().count() + 1 == left && !original.starts_with(&replacement);
    if (!adjusted && replacement.chars().count() != left + right) || original == replacement {
        return None;
    }
    Some(Revision {
        left,
        right,
        replacement,
    })
}
fn nucleus(s: &[char]) -> std::ops::Range<usize> {
    let end = s.iter().rposition(|&x| vowel(x)).map_or(0, |i| i + 1);
    let mut start = end;
    while start > 0 && vowel(s[start - 1]) {
        start -= 1;
    }
    if start == 1 && end > 2 && matches!((lower(s[0]), lower(s[1])), ('q', 'u') | ('g', 'i')) {
        start += 1;
    }
    start..end
}
fn render(mut s: Vec<char>, tone: usize) -> String {
    let r = nucleus(&s);
    let i = r.start;
    if r.len() >= 2
        && r.end < s.len()
        && matches!((lower(s[i]), lower(s[i + 1])), ('u', 'ơ') | ('ư', 'o'))
    {
        s[i] = case('ư', s[i]);
        s[i + 1] = case('ơ', s[i + 1]);
    }
    if tone > 0 && !r.is_empty() {
        let pos = r
            .clone()
            .rev()
            .find(|&p| matches!(lower(s[p]), 'ơ' | 'ê'))
            .unwrap_or_else(|| {
                if r.len() >= 3 || (r.len() == 2 && r.end < s.len()) {
                    i + 1
                } else {
                    i
                }
            });
        let base = lower(s[pos]);
        if let Some(row) = ROWS.iter().find(|row| row.starts_with(base)) {
            s[pos] = case(row.chars().nth(tone).unwrap_or(s[pos]), s[pos]);
        }
    }
    s.into_iter().collect()
}
pub fn erase(text: &str) -> String {
    let mut s: Vec<char> = text.chars().collect();
    let tone = strip(&mut s);
    // Stop codas c, ch, p and t require sắc or nặng. A stray consonant
    // after a different tone should be undone before changing that tone.
    if matches!(tone, 2..=4)
        && (s
            .last()
            .is_some_and(|&c| matches!(lower(c), 'c' | 'p' | 't'))
            || matches!(&s[..], [.., 'c' | 'C', 'h' | 'H']))
    {
        s.pop();
        return render(s, tone);
    }
    if tone != 0 {
        return s.into_iter().collect();
    }
    // Undo one Telex layer per press. A paired ươ comes from a single w.
    for i in (0..s.len()).rev() {
        let plain = match lower(s[i]) {
            'ă' | 'â' => 'a',
            'ê' => 'e',
            'ô' | 'ơ' => 'o',
            'ư' => 'u',
            'đ' => 'd',
            _ => continue,
        };
        if i > 0 && lower(s[i]) == 'ơ' && lower(s[i - 1]) == 'ư' {
            s[i - 1] = case('u', s[i - 1]);
        }
        s[i] = case(plain, s[i]);
        return s.into_iter().collect();
    }
    s.pop();
    s.into_iter().collect()
}
pub fn type_key(text: &str, key: char) -> String {
    apply_key(text, key, &mut false)
}
fn apply_key(text: &str, key: char, repeated_tone: &mut bool) -> String {
    let mut s = Vec::with_capacity(text.len() + 1);
    s.extend(text.chars());
    let t = strip(&mut s);
    let k = lower(key);
    let r = nucleus(&s);
    if k == 'd' && !s.is_empty() {
        match lower(s[0]) {
            'd' => {
                s[0] = case('đ', s[0]);
                return render(s, t);
            }
            'đ' => {
                s[0] = case('d', s[0]);
                s.push(key);
                return render(s, t);
            }
            _ => {}
        }
    }
    if k == 'z' && t > 0 {
        return render(s, 0);
    }
    if !r.is_empty() {
        if let Some(new) = "sfrxj".find(k).map(|i| i + 1) {
            if new == t {
                *repeated_tone = true;
                s.push(key);
                return render(s, 0);
            }
            return render(s, new);
        }
        if matches!(k, 'a' | 'e' | 'o') {
            let hat = match k {
                'a' => 'â',
                'e' => 'ê',
                _ => 'ô',
            };
            for i in r.clone().rev() {
                let c = lower(s[i]);
                if c == hat {
                    s[i] = case(k, s[i]);
                    s.push(key);
                    return render(s, t);
                }
                if c == k || matches!((c, k), ('ă', 'a') | ('ơ', 'o')) {
                    s[i] = case(hat, s[i]);
                    if k == 'o' && i > r.start && lower(s[i - 1]) == 'ư' {
                        s[i - 1] = case('u', s[i - 1]);
                    }
                    return render(s, t);
                }
            }
        }
        if k == 'w' {
            // The horn in ưu belongs to the first u, even for delayed w.
            if r.len() == 2
                && lower(s[r.start + 1]) == 'u'
                && matches!(lower(s[r.start]), 'u' | 'ư')
            {
                let i = r.start;
                let undo = lower(s[i]) == 'ư';
                s[i] = case(if undo { 'u' } else { 'ư' }, s[i]);
                if undo {
                    s.push(key);
                }
                return render(s, t);
            }
            // In "mưa" and "lửa", w can follow the whole vowel cluster.
            if r.len() == 2
                && r.end == s.len()
                && lower(s[r.start + 1]) == 'a'
                && matches!(lower(s[r.start]), 'u' | 'ư')
            {
                let i = r.start;
                let undo = lower(s[i]) == 'ư';
                s[i] = case(if undo { 'u' } else { 'ư' }, s[i]);
                if undo {
                    s.push(key);
                }
                return render(s, t);
            }
            for i in r.start..r.end - 1 {
                let (a, b) = (lower(s[i]), lower(s[i + 1]));
                if matches!(a, 'u' | 'ư') && matches!(b, 'o' | 'ơ') {
                    let undo = b == 'ơ';
                    let open = i + 2 == s.len()
                        && a == 'u'
                        && i == 2
                        && lower(s[0]) == 't'
                        && lower(s[1]) == 'h';
                    s[i] = case(if undo || open { 'u' } else { 'ư' }, s[i]);
                    s[i + 1] = case(if undo { 'o' } else { 'ơ' }, s[i + 1]);
                    if undo {
                        s.push(key);
                    }
                    return render(s, t);
                }
            }
            for i in r.rev() {
                let c = lower(s[i]);
                let new = match c {
                    'a' | 'â' => 'ă',
                    'o' | 'ô' => 'ơ',
                    'u' => 'ư',
                    'ă' => 'a',
                    'ơ' => 'o',
                    'ư' => 'u',
                    _ => continue,
                };
                s[i] = case(new, s[i]);
                if matches!(c, 'ă' | 'ơ' | 'ư') {
                    s.push(key);
                }
                return render(s, t);
            }
        }
    } else if k == 'w' {
        s.push(case('ư', key));
        return render(s, t);
    }
    s.push(key);
    render(s, t)
}
#[derive(Default, Clone)]
pub struct Word {
    pub text: String,
    raw: String,
    repeated_tone: bool,
    prior_spelling: Option<String>,
    manual: bool,
}
impl Word {
    pub fn can_correct(&self) -> bool {
        !self.manual
            && self.prior_spelling.is_none()
            && !self.repeated_tone
            && !self.text.is_empty()
    }
    pub fn raw(&self) -> &str {
        &self.raw
    }
    pub fn press(&mut self, ch: char) {
        if self.full() {
            *self = Self::default();
        }
        self.manual = matches!(ch, '\u{8}' | '\u{1b}' | 'z' | 'Z');
        // A repeated tone key becomes a literal. Only the very next Backspace
        // can undo it. Reapply that key without keeping a second copy of the word.
        let repeated = std::mem::take(&mut self.repeated_tone);
        let prior = self.prior_spelling.take();
        match ch {
            '\u{8}' if prior.is_some() => {
                if !matches!(self.raw.as_str(), "w" | "W") {
                    self.raw.pop();
                }
                self.text = prior.unwrap_or_default();
            }
            '\u{8}' if repeated => {
                if let Some(tone_key) = self.text.pop() {
                    self.raw.pop();
                    self.text = type_key(&self.text, tone_key);
                }
            }
            '\u{8}' => {
                self.text = erase(&self.text);
                self.raw = self.text.clone();
            }
            '\u{1b}' => self.text = self.raw.clone(),
            _ => {
                if lower(ch) == 'w'
                    && matches!(self.raw.as_str(), "w" | "W")
                    && matches!(self.text.as_str(), "ư" | "Ư")
                {
                    self.prior_spelling = Some(std::mem::take(&mut self.text));
                    self.text.push(self.raw.chars().next().unwrap());
                    return;
                }
                let next = apply_key(&self.text, ch, &mut self.repeated_tone);
                // Escaping a shape (thế + e → thée) changes an earlier character.
                // Restore the whole visible syllable, including tone and case.
                if matches!(lower(ch), 'a' | 'e' | 'o' | 'w' | 'd')
                    && next.ends_with(ch)
                    && !next.starts_with(&self.text)
                    && next.chars().count() == self.text.chars().count() + 1
                {
                    self.prior_spelling = Some(std::mem::take(&mut self.text));
                }
                self.raw.push(ch);
                if !next.is_ascii()
                    && self.raw.is_ascii()
                    && !self.repeated_tone
                    && !plausible(&next)
                {
                    // Undo the transition to literal English if the last letter was a slip.
                    if !self.text.is_ascii() {
                        self.prior_spelling = Some(std::mem::take(&mut self.text));
                    }
                    self.text.clone_from(&self.raw);
                } else {
                    self.text = next;
                }
            }
        }
    }
    pub fn full(&self) -> bool {
        self.text.chars().count() >= LIMIT || self.raw.len() >= LIMIT * 2
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn check(keys: &str, expected: &str) {
        let mut word = Word::default();
        for c in keys.chars() {
            word.press(if c == '<' { '\u{8}' } else { c });
        }
        assert_eq!(word.text, expected, "{keys}");
    }
    #[test]
    fn words() {
        let mut count = 0;
        for line in include_str!("../cases.tsv").lines() {
            let (a, b) = line.split_once('\t').unwrap();
            check(a, b);
            count += 1;
        }
        assert_eq!(count, 65);
    }
    #[test]
    fn alphabet() {
        for (key, row) in [
            "a", "aw", "aa", "e", "ee", "i", "o", "oo", "ow", "u", "uw", "y",
        ]
        .iter()
        .zip(ROWS)
        {
            for (suffix, c) in ["", "s", "f", "r", "x", "j"].iter().zip(row.chars()) {
                check(&format!("{key}{suffix}"), &c.to_string());
                check(
                    &format!("{}{suffix}", key.to_uppercase()),
                    &c.to_uppercase().to_string(),
                );
            }
        }
    }
    #[test]
    fn backspace_restores_repeated_tone() {
        for (keys, expected) in [
            ("ddaay<", "đay"),
            ("ddaay<<", "day"),
            ("ddaay<<<", "da"),
            ("DDaays<<<", "Day"),
            ("dduowngf<<", "đuong"),
            ("tieengs<<", "tieng"),
            ("uuw", "ưu"),
            ("luuw", "lưu"),
            ("cuuws", "cứu"),
            ("uuwu", "ưuu"),
            ("UUW", "ƯU"),
            ("Huuwx", "Hữu"),
            ("uuw<", "uu"),
            ("theese", "thée"),
            ("theese<", "thế"),
            ("theese<<", "thê"),
            ("theese<<<", "the"),
            ("TheesE<", "Thế"),
            ("THEESE<", "THẾ"),
            ("aaa<", "â"),
            ("ooo<", "ô"),
            ("ddd<", "đ"),
            ("aww<", "ă"),
            ("uww<", "ư"),
            ("uoww<", "ươ"),
            ("anhs", "ánh"),
            ("anhss", "anhs"),
            ("anhss<", "ánh"),
            ("anhss<<", "anh"),
            ("Anhr<", "Anh"),
            ("Anhr<<", "An"),
            ("Vieetj<", "Viêt"),
            ("DDuowngf<", "Đương"),
            ("anhss<s<", "ánh"),
            ("anhss<f", "ành"),
            ("anhss<\u{1b}", "anhs"),
            ("ASnhS<", "Ánh"),
            ("ANHSS<", "ÁNH"),
            ("chaoff<", "chào"),
            ("hoirr<", "hỏi"),
            ("ngaxX<", "ngã"),
            ("Vieetjj<", "Việt"),
            ("tieengss<", "tiếng"),
            ("anhssb<", "anhs"),
            ("anhssb<<", "anh"),
            ("anhs<", "anh"),
            ("ss<", "s"),
        ] {
            check(keys, expected);
        }
    }
    #[test]
    fn stroke_and_shape_layers() {
        for (keys, expected) in [
            ("ddaay<<a", "dây"),
            ("DDaay<<a", "Dây"),
            ("DDAAY<<A", "DÂY"),
            ("ddaays<<<", "day"),
            ("DD<", "D"),
            ("DDuwcs<<<", "Duc"),
            ("dduowngf<<<", "duong"),
            ("ddaaysz", "đây"),
        ] {
            check(keys, expected)
        }
        for (word, expected) in [("đây", "đay"), ("đay", "day"), ("Đ", "D"), ("Đây", "Đay")]
        {
            let text = word.encode_utf16().collect::<Vec<_>>();
            assert_eq!(revise(&text, &[], '\u{8}').unwrap().replacement, expected);
            assert!(revise(&text, &[], 'z').is_none());
        }
    }
    #[test]
    fn repair_codas_and_chained_edits() {
        for (keys, expected) in [
            ("naofp<", "nào"),
            ("naofp", "naòp"),
            ("hoafc<", "hòa"),
            ("doirt<", "dỏi"),
            ("maixp<", "mãi"),
            ("goxc", "gõc"),
            ("goxc<", "gõ"),
            ("goxc<<", "go"),
            ("goxcos", "gốc"),
            ("goxk<", "gõ"),
            ("mafp<", "mà"),
            ("bort<", "bỏ"),
            ("GoxCH<<", "Gõ"),
            ("goocs<", "gôc"),
            ("gocj<", "goc"),
            ("Anhr<", "Anh"),
            ("ddaay<", "đay"),
        ] {
            check(keys, expected)
        }
        for (word, keys, expected) in [
            ("day", "da", "đây"),
            ("Day", "ad", "Đây"),
            ("DAY", "DA", "ĐÂY"),
            ("gõc", "os", "gốc"),
            ("gõc", "so", "gốc"),
            ("màp", "aj", "mập"),
            ("điên", "j", "điện"),
            ("duong", "dwf", "đường"),
            ("chuyen", "er", "chuyển"),
            ("nuoc", "ws", "nước"),
            ("huu", "wx", "hữu"),
            ("gõc", "j", "gọc"),
        ] {
            let mut current = word.to_owned();
            for key in keys.chars() {
                let before = current.encode_utf16().collect::<Vec<_>>();
                if let Some(rev) = revise(&before, &[], key) {
                    assert_eq!(rev.left, before.len());
                    current = rev.replacement;
                } else {
                    assert_eq!(current, expected);
                }
            }
            assert_eq!(current, expected, "{word} + {keys}");
        }
    }
    #[test]
    fn mixed_typing() {
        for literal in [
            "backspace",
            "Backspace",
            "BACKSPACE",
            "backslash",
            "keyboard",
            "windows",
            "space",
            "book",
            "desktop",
            "software",
            "work",
        ] {
            check(literal, literal);
        }
        for end in 1..="backspace".len() {
            let prefix = &"backspace"[..end];
            check(prefix, prefix);
        }
        check("w", "ư");
        check("ww", "w");
        check("WW", "W");
        check("ww<", "ư");
        check("wword", "word");
        check("backs<", "back");
        check("ddawng", "đăng");
        check("nguowif", "người");
        check("nghieeng", "nghiêng");
    }
    #[test]
    fn revise_at_caret() {
        let edit = |before: &str, after: &str, c| {
            revise(
                &before.encode_utf16().collect::<Vec<_>>(),
                &after.encode_utf16().collect::<Vec<_>>(),
                c,
            )
        };
        for i in 0..=3 {
            let text = "Ảnh sao đêm cho con.".encode_utf16().collect::<Vec<_>>();
            let result = revise(&text[..i], &text[i..], 's').unwrap();
            assert_eq!((result.left, result.right), (i, 3 - i));
            assert_eq!(result.replacement, "Ánh");
        }
        for (before, key, expected) in [
            ("đay", 'a', "đây"),
            ("day", 'd', "đay"),
            ("đây", '\u{8}', "đay"),
            ("đay", '\u{8}', "day"),
            ("uu", 'w', "ưu"),
            ("tieng", 'e', "tiêng"),
            ("com", 'w', "cơm"),
        ] {
            assert_eq!(edit(before, "", key).unwrap().replacement, expected);
        }
        assert_eq!(edit("🌙 go", "!", 'x').unwrap().replacement, "gõ");
        assert_eq!(edit("Tôi ĂN", " cơm", 'j').unwrap().replacement, "ẶN");
        assert_eq!(edit("Ánh", " sao", 'z').unwrap().replacement, "Anh");
        for (a, b, c) in [
            ("back", "space", 's'),
            ("go ", "", 'x'),
            ("a ", "sao", 's'),
            ("Ảnh", " sao", 'b'),
            ("go.", "", 'x'),
        ] {
            assert!(edit(a, b, c).is_none());
        }
    }
    #[test]
    fn escape() {
        check("dduwowngf\u{1b}", "dduwowngf");
    }
    #[test]
    fn phrases() {
        for (keys, out) in [
            ("muaw", "mưa"),
            ("luawr", "lửa"),
            ("quaws", "quắ"),
            ("quawng", "quăng"),
            ("muawf", "mừa"),
            ("tuwowngr", "tưởng"),
            ("dduowcj", "được"),
            ("chuwax", "chữa"),
            ("DDuwcs", "Đức"),
            ("vieejc", "việc"),
            ("ngoaif", "ngoài"),
            ("chuowng", "chương"),
            ("chuyenrej", "chuyện"),
            ("nguowif", "người"),
            ("thawsng", "thắng"),
            ("ddaay", "đây"),
        ] {
            check(keys, out);
        }
    }
}
