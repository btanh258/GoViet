//! Incremental Telex with precomposed Unicode. No file or Windows dependencies.
mod english;
mod fold;
pub use fold::fold;
pub mod smart;
mod supplement;
pub mod typing;
pub mod vni;
mod wordlist;
pub fn revision_key(ch: char, vni: bool) -> bool {
    if vni {
        ch.is_ascii_digit()
    } else {
        is_revision_key(ch)
    }
}
pub const LIMIT: usize = 32;
const ROWS: [[char; 6]; 12] = [
    ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
    ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
    ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
    ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
    ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
    ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
    ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
    ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
    ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
    ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
    ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
    ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
];
// Lowercase Vietnamese vowels fall in two short Unicode ranges. Store
// row * 6 + tone, reserving 0xff for characters outside the alphabet.
fn vowel_info(c: char) -> Option<(usize, usize)> {
    const fn slot(c: char) -> usize {
        match c {
            'a'..='ư' => c as usize - 'a' as usize,
            'ạ'..='ỹ' => ('ư' as usize - 'a' as usize + 1) + (c as usize - 'ạ' as usize),
            _ => usize::MAX,
        }
    }
    const SIZE: usize = slot('ỹ') + 1;
    static INDEX: [u8; SIZE] = {
        let mut indices = [u8::MAX; SIZE];
        let mut i = 0;
        while i < ROWS.len() * 6 {
            indices[slot(ROWS[i / 6][i % 6])] = i as u8;
            i += 1;
        }
        indices
    };
    let index = *INDEX.get(slot(c))?;
    (index != u8::MAX).then_some(((index / 6) as usize, (index % 6) as usize))
}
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
        if let Some((row, t)) = vowel_info(lower(*c)) {
            if t != 0 {
                tone = t;
                *c = case(ROWS[row][0], *c);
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
fn marked_vowel(c: char) -> bool {
    vowel_info(lower(c)).is_some()
}

// A joined spelling may start with shorthand or contain several syllables.
// Keep the longest valid last syllable. Don't divide a valid vowel cluster
// or steal a delayed shape key.
fn joined_start(text: &str, ch: char, vni: bool) -> usize {
    if text.is_empty() || text.bytes().any(|b| b.is_ascii_digit()) {
        return 0;
    }
    let mut trial = String::new();
    let mut candidate = text;
    if ch.is_ascii_alphabetic() && !is_tone_key(ch) {
        let append_vowel = vowel(ch) && !text.ends_with(marked_vowel);
        let append_onset = !text.is_ascii() && !vowel(ch) && (vni || lower(ch) != 'w');
        if append_vowel || append_onset {
            trial.push_str(text);
            trial.push(ch);
            candidate = &trial;
        }
    }
    if plausible(candidate) {
        return 0;
    }
    if ((!vni && lower(ch) == 'd') || (vni && ch == '9')) && text.ends_with(['d', 'D', 'đ', 'Đ'])
    {
        return text.char_indices().next_back().unwrap().0;
    }
    if ch.is_ascii_uppercase()
        && vowel(ch)
        && text.ends_with(char::is_lowercase)
        && !plausible(text)
    {
        return text.len();
    }
    if !vni
        && matches!(lower(ch), 'a' | 'e' | 'o' | 'd')
        && plausible(text)
        && type_key(text, ch).chars().count() == text.chars().count()
    {
        return 0;
    }
    let Some((last, _)) = candidate
        .char_indices()
        .rev()
        .find(|(_, c)| marked_vowel(*c))
    else {
        return 0;
    };
    let mut start = last;
    for (at, c) in candidate[..last].char_indices().rev() {
        if c.is_lowercase() && candidate[start..].starts_with(char::is_uppercase) {
            break;
        }
        if !marked_vowel(c) {
            break;
        }
        start = at;
    }
    let mut best = start;
    for (at, c) in candidate[..start].char_indices().rev().take(3) {
        if marked_vowel(c) {
            break;
        }
        if plausible(&candidate[at..]) {
            best = at;
        }
    }
    if plausible(&candidate[best..]) {
        return best;
    }
    // A new consonant can begin the next syllable after a marked word.
    if !text.is_ascii() && candidate.len() > text.len() && !vowel(ch) {
        return text.len();
    }
    0
}
// A tentative coda can turn out to be the start of another syllable.
// Re-anchor the previous tone when that happens (hoàn + a → hòa + na).
fn finish_vowels(prefix: &mut String) {
    let mut start = prefix.len();
    for (at, c) in prefix.char_indices().rev() {
        if !marked_vowel(c) {
            break;
        }
        start = at;
    }
    if prefix.len() - start < 3 || prefix[start..].is_ascii() {
        return;
    }
    let mut chars = prefix[start..].chars();
    let (Some(a), Some(b), None) = (chars.next(), chars.next(), chars.next()) else {
        return;
    };
    let mut group = [a, b];
    let tone = strip(&mut group);
    if tone > 0 {
        if prefix[..start].ends_with(['q', 'Q', 'g', 'G']) && matches!(lower(group[0]), 'u' | 'i') {
            return;
        }
        prefix.truncate(start);
        place_tone(&mut group, tone);
        prefix.extend(group);
    }
}
// Vietnamese spelling has one continuous vowel group. Filter impossible
// consonant clusters rather than guessing English from a fixed word list.
fn plausible(text: &str) -> bool {
    let mut consonants = [0; 3];
    let mut n = 0;
    let mut vowels = 0;
    for c in text.chars().map(lower) {
        if marked_vowel(c) {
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
        char::from_u32(**unit as u32)
            .is_some_and(|c| c.is_ascii_alphabetic() || c == 'đ' || c == 'Đ' || marked_vowel(c))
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
    place_tone(&mut s, tone);
    s.into_iter().collect()
}
fn ends_in_ay(group: &[char]) -> bool {
    matches!(group, [a, y] if matches!(lower(*a), 'a' | 'â') && lower(*y) == 'y')
}
// In these pairs the final vowel is a glide. The syllable is already
// closed: typing a following consonant must not move the tone onto that
// glide (dấu + t, tối + t). Keep oa, oe and uy open for hoát, loét, tuýt.
fn ends_in_glide(first: char, last: char) -> bool {
    matches!(
        (lower(first), lower(last)),
        ('a' | 'o' | 'ô' | 'ơ' | 'u' | 'ư', 'i')
            | ('a' | 'â', 'y')
            | ('a' | 'â' | 'ê' | 'i' | 'ư', 'u')
            | ('a' | 'e', 'o')
    )
}

fn place_tone(s: &mut [char], tone: usize) {
    let r = nucleus(s);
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
                if r.len() >= 3
                    || (r.len() == 2 && r.end < s.len() && !ends_in_glide(s[i], s[i + 1]))
                {
                    i + 1
                } else {
                    i
                }
            });
        let base = lower(s[pos]);
        if let Some((row, 0)) = vowel_info(base) {
            s[pos] = case(ROWS[row][tone], s[pos]);
        }
    }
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
    edit_letters(text, |s, tone| telex_key(s, tone, key, repeated_tone))
}

// The normal input path holds at most LIMIT letters. Public helpers also
// accept longer strings, so retain a heap fallback and one slot for a key.
fn edit_letters(
    text: &str,
    edit: impl FnOnce(&mut [char], usize) -> (usize, Option<char>),
) -> String {
    let mut local = ['\0'; LIMIT + 1];
    let mut long;
    let buf: &mut [char] = if text.len() <= LIMIT {
        &mut local
    } else {
        long = vec!['\0'; text.len() + 1];
        &mut long
    };
    let mut len = 0;
    for c in text.chars() {
        buf[len] = c;
        len += 1;
    }
    let tone = strip(&mut buf[..len]);
    let (tone, extra) = edit(&mut buf[..len], tone);
    if let Some(c) = extra {
        buf[len] = c;
        len += 1;
    }
    place_tone(&mut buf[..len], tone);
    let mut out = String::with_capacity(text.len() + 4);
    out.extend(&buf[..len]);
    out
}
fn telex_key(
    s: &mut [char],
    t: usize,
    key: char,
    repeated_tone: &mut bool,
) -> (usize, Option<char>) {
    let k = lower(key);
    let r = nucleus(s);
    if k == 'd' && !s.is_empty() {
        match lower(s[0]) {
            'd' => {
                s[0] = case('đ', s[0]);
                return (t, None);
            }
            'đ' => {
                s[0] = case('d', s[0]);
                return (t, Some(key));
            }
            _ => {}
        }
    }
    if k == 'z' && t > 0 {
        return (0, None);
    }
    if !r.is_empty() {
        if let Some(new) = "sfrxj".find(k).map(|i| i + 1) {
            if new == t {
                *repeated_tone = true;
                return (0, Some(key));
            }
            return (new, None);
        }
        if matches!(k, 'a' | 'e' | 'o') {
            // The glide in ay/ây closes the syllable. With a consonant after it,
            // the next vowel starts a new syllable (hay + ca, not hâyc).
            // Still allow a delayed circumflex directly after y (daya).
            if k == 'a' && r.end < s.len() && ends_in_ay(&s[r.clone()]) {
                return (t, Some(key));
            }
            // The final glide in oeo/oao is a separate vowel, not a
            // delayed circumflex on the first o (ngoèo, ngoáo).
            if k == 'o'
                && r.end == s.len()
                && r.len() == 2
                && lower(s[r.start]) == 'o'
                && matches!(lower(s[r.start + 1]), 'a' | 'e')
            {
                return (t, Some(key));
            }
            let hat = match k {
                'a' => 'â',
                'e' => 'ê',
                _ => 'ô',
            };
            for i in r.clone().rev() {
                let c = lower(s[i]);
                if c == hat {
                    s[i] = case(k, s[i]);
                    return (t, Some(key));
                }
                if c == k || matches!((c, k), ('ă', 'a') | ('ơ', 'o')) {
                    s[i] = case(hat, s[i]);
                    if k == 'o' && i > r.start && lower(s[i - 1]) == 'ư' {
                        s[i - 1] = case('u', s[i - 1]);
                    }
                    return (t, None);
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
                return (t, undo.then_some(key));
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
                return (t, undo.then_some(key));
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
                    return (t, undo.then_some(key));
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
                return (t, matches!(c, 'ă' | 'ơ' | 'ư').then_some(key));
            }
        }
    } else if k == 'w' {
        return (t, Some(case('ư', key)));
    }
    (t, Some(key))
}
#[derive(Default, Clone)]
pub struct Word {
    pub text: String,
    raw: String,
    repeated_tone: bool,
    // Byte offset of the first key of an actual escaped ASCII tone pair.
    // Zero means none: a tone always follows at least one vowel.
    escaped_at: u8,
    prior_spelling: Option<String>,
    manual: bool,
    continued: bool,
    // Once another syllable starts after a stretched vowel, its consonants
    // must not move the tone of the preceding syllable (hàiii + nhà).
    joined_prefix: usize,
    // Only for the very next Telex key, while a delayed circumflex is ambiguous.
    delayed_hat: Option<(String, char)>,
}
// Count plain repeated vowels separately from the Vietnamese nucleus.
// Preserve vowel shapes: ư and u in ưu are two different vowels.
fn repeat_base(c: char) -> Option<char> {
    let mut base = [lower(c)];
    if !c.is_ascii() {
        strip(&mut base);
    }
    match base[0] {
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' => Some(base[0]),
        _ => None,
    }
}

impl Word {
    /// Start another word without reallocating the visible and raw buffers.
    pub fn clear(&mut self) {
        self.text.clear();
        self.raw.clear();
        *self = Self {
            text: std::mem::take(&mut self.text),
            raw: std::mem::take(&mut self.raw),
            ..Self::default()
        };
    }

    // After deleting a separator, the next character can extend the preceding
    // syllable. Rebuild from the visible text, never stale keystrokes. The
    // caller must verify a collapsed caret at the end of a word.
    pub fn can_extend(ch: char) -> bool {
        ch.is_ascii_alphabetic()
            && (vowel(ch) || matches!(lower(ch), 'c' | 'h' | 'm' | 'n' | 'g' | 'p' | 't'))
    }
    pub fn resume(left: &str, ch: char) -> Option<Self> {
        if !Self::can_extend(ch) {
            return None;
        }
        let word = left.rsplit(|c: char| !c.is_alphabetic()).next()?;
        if word.is_empty()
            || word.len() >= LIMIT * 2
            || word.chars().count() >= LIMIT - 1
            || !word.chars().any(marked_vowel)
            || !word
                .chars()
                .all(|c| c.is_ascii_alphabetic() || marked_vowel(c) || matches!(c, 'đ' | 'Đ'))
            || !plausible(word)
        {
            return None;
        }
        let mut trial = word.to_owned();
        trial.push(ch);
        if !plausible(&trial) {
            return None;
        }
        trial.pop();
        Some(Self {
            text: trial,
            raw: word.to_owned(),
            ..Default::default()
        })
    }

    fn extend_vowel(&mut self, ch: char, vni: bool) -> bool {
        let Some(last) = self.text.chars().next_back() else {
            return false;
        };
        let Some(base) = repeat_base(last) else {
            return false;
        };
        if lower(ch) == base {
            if last.is_lowercase() && ch.is_ascii_uppercase() {
                // A new capital may start a joined word (nha + Áp).
                self.joined_prefix = self.text.len();
                return false;
            }
            if !vni && matches!(base, 'a' | 'e' | 'o') {
                let tail = &self.text[self.joined_prefix..];
                if !tail
                    .chars()
                    .rev()
                    .nth(1)
                    .is_some_and(|c| repeat_base(c) == Some(base))
                {
                    // An untoned pair still produces â, ê, ô. After a tone,
                    // keep the exact cluster so another copy can stretch it
                    // even if the circumflex moved the tone (tíe → tiế).
                    let previous = tail.chars().rev().nth(1).and_then(repeat_base);
                    let toned = tail
                        .chars()
                        .rev()
                        .take_while(|&c| marked_vowel(c))
                        .any(|c| !c.is_ascii() && strip(&mut [c]) != 0);
                    if !toned {
                        return false;
                    }
                    // A hat is meaningful on a single vowel or in iê, yê,
                    // uô, uâ. Keep open glides literal (mèo + o → mèoo).
                    if previous.is_none()
                        || matches!(
                            (previous, base),
                            (Some('i' | 'y'), 'e') | (Some('u'), 'o' | 'a')
                        )
                    {
                        self.delayed_hat = Some((self.text.clone(), ch));
                        return false;
                    }
                }
            }
            self.text.push(ch);
            self.raw.push(ch);
            self.repeated_tone = false;
            self.prior_spelling = None;
            return true;
        }
        let backspace = ch == '\u{8}';
        let tone = if vni {
            matches!(ch, '0'..='5')
        } else {
            is_tone_key(ch)
        };
        if !last.is_ascii() {
            return false;
        }

        // Apply late tone keys and layer deletion to the unstretched syllable.
        let mut end = self.text.len();
        for (at, c) in self.text.char_indices().rev().skip(1) {
            if at < self.joined_prefix || repeat_base(c) != Some(base) {
                break;
            }
            end = at + c.len_utf8();
        }
        if end == self.text.len() {
            return false;
        }
        if !tone && !backspace {
            // uu + w/7 still means ưu. Don't intercept delayed shape keys.
            if !revision_key(ch, vni)
                || (lower(ch) == 'd'
                    && !self.text[self.joined_prefix..].starts_with(['d', 'D', 'đ', 'Đ']))
            {
                self.joined_prefix = self.text.len();
            }
            return false;
        }
        let stem = &self.text[..end];
        let at = self.joined_prefix + joined_start(&stem[self.joined_prefix..], ch, vni);
        let core = &stem[at..];
        let mut syllable = Self {
            text: core.into(),
            raw: core.into(),
            ..Default::default()
        };
        syllable.press_mode(ch, vni);
        if !backspace
            && syllable
                .text
                .strip_prefix(core)
                .is_some_and(|tail| tail.chars().eq([ch]))
        {
            // An inapplicable clear-tone key stays literal at the end.
            self.text.push(ch);
        } else if backspace && syllable.text.chars().count() < core.chars().count() {
            self.text.pop();
        } else {
            if syllable.repeated_tone || syllable.prior_spelling.is_some() {
                // The second tone key is literal and goes after all copies.
                self.prior_spelling = Some(self.text.clone());
                syllable.text.pop();
                self.text.push(ch);
            }
            self.text.replace_range(at..end, &syllable.text);
        }
        if backspace {
            self.raw.clone_from(&self.text);
        } else {
            self.raw.push(ch);
        }
        self.manual = syllable.manual;
        true
    }

    // Keep the editable tail bounded on long joined input. The caller leaves
    // the committed prefix in the host; never expand a partial shortcut.
    pub fn advance_joined(&mut self, flags: u32) -> usize {
        if flags & smart::JOINED == 0 || !self.full() {
            return 0;
        }
        let Some((at, _)) = self.text.char_indices().rev().nth(11) else {
            return 0;
        };
        let units = self.text[..at].encode_utf16().count();
        if let Some(old) = self.prior_spelling.as_mut() {
            if old.starts_with(&self.text[..at]) {
                old.drain(..at);
            } else {
                self.prior_spelling = None;
            }
        }
        if let Some((before, _)) = &mut self.delayed_hat {
            if before.starts_with(&self.text[..at]) {
                before.drain(..at);
            } else {
                self.delayed_hat = None;
            }
        }
        self.joined_prefix = self.joined_prefix.saturating_sub(at);
        self.text.drain(..at);
        self.escaped_at = 0;
        self.raw.clone_from(&self.text);
        self.continued = true;
        units
    }
    pub fn press_configured(&mut self, ch: char, flags: u32) {
        let vni = flags & smart::VNI != 0;
        let pending = self.delayed_hat.take();
        if ch == '\u{8}' || ch == '\u{1b}' || vni {
            self.escaped_at = 0;
        }
        if flags & smart::JOINED == 0
            || ch == '\u{1b}'
            || self.full()
            || (ch == '\u{8}' && (self.prior_spelling.is_some() || self.repeated_tone))
        {
            self.press_mode(ch, vni);
            return;
        }
        if let Some((mut original, first)) = pending {
            if !vni && ch.eq_ignore_ascii_case(&first) {
                original.extend([first, ch]);
                self.text = original;
                self.raw.push(ch);
                self.prior_spelling = None;
                self.repeated_tone = false;
                self.manual = false;
                return;
            }
        }
        // An English stem can conceal a Telex vowel pair. Reconsider
        // only extensions that complete a known Vietnamese syllable.
        if !vni && self.raw.len() >= 4 && self.raw == self.text && self.can_correct() {
            if let Some(restored) = english::extend_stem(&self.raw, ch) {
                self.text = restored;
                self.raw.push(ch);
                self.joined_prefix = 0;
                return;
            }
        }
        self.press_joined(ch, vni);
        // Only complete raw tokens qualify. Never reinterpret a clipped
        // sentence, a VNI command or a manually edited Vietnamese word.
        if !vni && ch.is_ascii_alphabetic() && !self.continued {
            if self.text != self.raw && self.recognises_raw() {
                if let Some(word) = english::completed(&self.raw, ch) {
                    self.text = word;
                } else {
                    self.text.clone_from(&self.raw);
                }
            } else if let Some(candidate) = self.joined_after_escape() {
                self.text = candidate;
            } else if let Some(word) = english::escaped_w(&self.raw, &self.text) {
                self.text = word;
            } else {
                return;
            }
            self.joined_prefix = 0;
            if self.text == self.raw {
                self.escaped_at = 0;
            }
            self.repeated_tone = false;
            self.prior_spelling = None;
            self.delayed_hat = None;
            self.manual = false;
        }
    }
    fn press_joined(&mut self, ch: char, vni: bool) {
        if self.joined_prefix >= self.text.len() || !self.text.is_char_boundary(self.joined_prefix)
        {
            self.joined_prefix = 0;
        }
        if self.extend_vowel(ch, vni) {
            return;
        }
        let at = self.joined_prefix + joined_start(&self.text[self.joined_prefix..], ch, vni);
        if at == 0 {
            self.press_mode(ch, vni);
            return;
        }
        let mut suffix = Self {
            text: self.text[at..].into(),
            raw: self.text[at..].into(),
            ..Default::default()
        };
        suffix.press_mode(ch, vni);
        self.prior_spelling = if suffix.repeated_tone || suffix.prior_spelling.is_some() {
            Some(self.text.clone())
        } else {
            None
        };
        self.text.truncate(at);
        if vowel(ch) && at > self.joined_prefix {
            finish_vowels(&mut self.text);
        }
        self.repeated_tone = false;
        self.text.push_str(&suffix.text);
        if ch == '\u{8}' {
            self.raw.clone_from(&self.text);
        } else {
            self.raw.push(ch);
        }
        self.manual = suffix.manual;
    }
    pub fn can_correct(&self) -> bool {
        !self.continued
            && !self.manual
            && self.prior_spelling.is_none()
            && !self.repeated_tone
            && !self.text.is_empty()
    }
    pub fn raw(&self) -> &str {
        &self.raw
    }

    fn recognises_raw(&self) -> bool {
        // The local vocabulary also contains names and terms with real
        // doubles (Eiffel, caffeine). Keep immediate Backspace available.
        english::recognises(&self.raw, &self.text)
            || (self.escaped_at != 0 && !self.repeated_tone && smart::word_id(&self.raw) != 0)
    }

    fn escaped_tone(&self) -> bool {
        let at = usize::from(self.escaped_at);
        let keys = self.raw.as_bytes();
        let shown = self.text.as_bytes();
        at != 0
            && at < shown.len()
            && keys.len() == shown.len() + 1
            && keys[..at] == shown[..at]
            && keys[at + 1..] == shown[at..]
    }

    // Joined typing may have accented the next syllable (exxport → expỏt).
    // Recover only complete English words, keeping the second key's case.
    fn joined_after_escape(&self) -> Option<String> {
        let at = usize::from(self.escaped_at);
        if at == 0 || self.escaped_tone() || self.raw.len() > LIMIT + 1 || !self.raw.is_ascii() {
            return None;
        }
        let mut bytes = [0; LIMIT];
        let raw = self.raw.as_bytes();
        let suffix = raw.get(at + 1..)?;
        bytes[..at].copy_from_slice(&raw[..at]);
        bytes[at..raw.len() - 1].copy_from_slice(suffix);
        let word = std::str::from_utf8(&bytes[..raw.len() - 1]).ok()?;
        english::recognises(word, &self.text).then(|| word.to_owned())
    }

    pub fn press(&mut self, ch: char) {
        if self.full() {
            *self = Self::default();
        }
        if matches!(ch, '\u{8}' | '\u{1b}') {
            self.escaped_at = 0;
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
                self.raw.clone_from(&self.text);
            }
            '\u{1b}' => self.text.clone_from(&self.raw),
            _ => {
                // A literal s/f/r/x/j cannot be a Vietnamese coda. A later
                // command must not reach past it (ex + e → êx → exxe).
                // Keep the exact keystrokes for Esc, macros and addresses.
                if self.escaped_tone() && ch.is_ascii_alphabetic() {
                    self.text.push(ch);
                    self.raw.push(ch);
                    if self.recognises_raw() {
                        self.text.clone_from(&self.raw);
                        self.escaped_at = 0;
                    }
                    return;
                }
                // The second w escapes ư and ordinarily leaves one literal
                // w in raw. Preserve all three letters of the www prefix.
                if ch.eq_ignore_ascii_case(&'w')
                    && self.raw.eq_ignore_ascii_case("w")
                    && self.raw == self.text
                    && matches!(prior.as_deref(), Some("ư" | "Ư"))
                {
                    self.raw.extend([ch, ch]);
                    self.text.clone_from(&self.raw);
                    return;
                }
                if lower(ch) == 'w'
                    && matches!(self.raw.as_str(), "w" | "W")
                    && matches!(self.text.as_str(), "ư" | "Ư")
                {
                    self.prior_spelling = Some(std::mem::take(&mut self.text));
                    self.text.push(self.raw.chars().next().unwrap());
                    return;
                }
                // Unaccented ASCII cannot move an earlier tone or horn pair.
                // Only commands with a matching base need the full renderer.
                if ch.is_ascii() && self.text.is_ascii() {
                    let k = ch.to_ascii_lowercase();
                    let literal = match k {
                        'w' => false,
                        'd' => !self.text.starts_with(['d', 'D']),
                        'a' | 'e' | 'o' => !self
                            .text
                            .as_bytes()
                            .iter()
                            .any(|b| b.to_ascii_lowercase() == k as u8),
                        's' | 'f' | 'r' | 'x' | 'j' => !self.text.chars().any(vowel),
                        _ => true,
                    };
                    if literal {
                        self.text.push(ch);
                        self.raw.push(ch);
                        return;
                    }
                }
                let next = apply_key(&self.text, ch, &mut self.repeated_tone);
                // A repeated accent after intervening keys or on a shaped
                // Vietnamese vowel still has the existing one-key undo only.
                if self.repeated_tone && next.is_ascii() && self.raw.eq_ignore_ascii_case(&next) {
                    self.escaped_at = (next.len() - 1) as u8;
                }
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
        self.raw.len() >= LIMIT * 2
            || (self.text.len() >= LIMIT && self.text.chars().count() >= LIMIT)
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
    fn joined_forms() {
        for (keys, expected) in [
            ("nmaf", "nmà"),
            ("Nmaf", "Nmà"),
            ("ddaaynef", "đâynè"),
            ("ddaayneff<", "đâynè"),
            ("ddaaynef<", "đâyne"),
            ("ddaaynef!", "ddaaynef"),
            ("nmaf<", "nma"),
            ("toois", "tối"),
            ("backspace", "backspace"),
            ("dayda", "đây"),
            ("ddawngj", "đặng"),
            ("chaofbanj", "chàobạn"),
            ("hieeur", "hiểu"),
            ("ddawngjthij", "đặngthị"),
            ("VieetjNam", "ViệtNam"),
        ] {
            let mut w = Word::default();
            for k in keys.chars() {
                w.press_configured(
                    match k {
                        '<' => '\u{8}',
                        '!' => '\u{1b}',
                        _ => k,
                    },
                    smart::JOINED,
                );
            }
            assert_eq!(w.text, expected, "{keys}");
        }
        for (keys, expected) in [
            ("nma2", "nmà"),
            ("d9a6yne2", "đâynè"),
            ("cha2oban5", "chàobạn"),
            ("d9a6yne22\u{8}", "đâynè"),
            ("d9a6yne2\u{8}", "đâyne"),
            ("1234567890", "1234567890"),
        ] {
            let mut w = Word::default();
            for k in keys.chars() {
                w.press_configured(k, smart::JOINED | smart::VNI);
            }
            assert_eq!(w.text, expected, "{keys}");
        }
        check("nmaf", "nmaf");
    }
    #[test]
    fn delayed_hat_or_stretched_vowel() {
        for (base, plain, hats) in [
            ('a', "áàảãạ", "ấầẩẫậ"),
            ('e', "éèẻẽẹ", "ếềểễệ"),
            ('o', "óòỏõọ", "ốồổỗộ"),
        ] {
            for ((tone, plain), hat) in "sfrxj".chars().zip(plain.chars()).zip(hats.chars()) {
                for upper in [false, true] {
                    let k = if upper {
                        base.to_ascii_uppercase()
                    } else {
                        base
                    };
                    let mut w = Word::default();
                    for c in ['b', k, tone, k] {
                        w.press_configured(c, smart::JOINED);
                    }
                    assert_eq!(w.text, format!("b{}", case(hat, k)));
                    w.press_configured(k, smart::JOINED);
                    assert_eq!(w.text, format!("b{}{k}{k}", case(plain, k)));
                    w.press_configured(k, smart::JOINED);
                    assert_eq!(w.text, format!("b{}{k}{k}{k}", case(plain, k)));
                    w.press_configured('\u{1b}', smart::JOINED);
                    assert_eq!(w.text, format!("b{k}{tone}{k}{k}{k}"));
                }
            }
        }
        for (keys, expected) in [
            ("bese", "bế"),
            ("besee", "béee"),
            ("mofo", "mồ"),
            ("mofoo", "mòoo"),
            ("bese<", "bê"),
            ("besee<", "beee"),
            ("beese<", "bế"),
            ("mofoos", "móoo"),
            ("mefoo", "mèoo"),
            ("tieseng", "tiếng"),
            ("ddaaybese", "đâybế"),
            ("ddaaybesee", "đâybéee"),
            ("beseenhaf", "béeenhà"),
        ] {
            let mut w = Word::default();
            for c in keys.chars() {
                w.press_configured(if c == '<' { '\u{8}' } else { c }, smart::JOINED);
            }
            assert_eq!(w.text, expected, "{keys}");
        }
    }
    #[test]
    fn final_glide_does_not_take_a_hat_from_the_next_syllable() {
        for (keys, expected) in [
            ("daya", "dây"),
            ("haycaauf", "haycầu"),
            ("ddaayscaauf", "đấycầu"),
            ("huynhf", "huỳnh"),
            ("taca", "tâc"),
        ] {
            let mut word = Word::default();
            for key in keys.chars() {
                word.press_configured(key, smart::JOINED);
            }
            assert_eq!(word.text, expected, "{keys}");
        }
    }
    #[test]
    fn continue_a_syllable_after_deleting_a_separator() {
        for (left, telex, vni, expected) in [
            ("trỉ", "een", "e6n", "triển"),
            ("tí", "eeng", "e6ng", "tiếng"),
            ("chú", "oong", "o6ng", "chuống"),
            ("hò", "an", "an", "hoàn"),
            ("hòa", "n", "n", "hoàn"),
            ("nướ", "c", "c", "nước"),
            ("Huỳ", "nh", "nh", "Huỳnh"),
            ("Thú", "y", "y", "Thúy"),
            ("tư", "owng", "o7ng", "tương"),
            ("Vị", "eet", "e6t", "Việt"),
            ("tì", "m", "m", "tìm"),
        ] {
            for (mode, keys) in [(0, telex), (smart::VNI, vni)] {
                for flags in [mode, mode | smart::JOINED] {
                    let mut w =
                        Word::resume(&format!("văn bản {left}"), keys.chars().next().unwrap())
                            .unwrap();
                    for ch in keys.chars() {
                        w.press_configured(ch, flags);
                    }
                    assert_eq!(w.text, expected, "{left} + {keys}, flags={flags}");
                }
            }
        }
        for (left, key) in [
            ("trỉ ", 'e'),
            ("trỉ.", 'e'),
            ("trỉ", 'b'),
            ("tiếng", 'e'),
            ("abc1", 'a'),
            ("α", 'e'),
            ("tiếngViệt", 'i'),
        ] {
            assert!(Word::resume(left, key).is_none(), "{left} + {key}");
        }
    }

    #[test]
    fn joined_literal_w_after_english_recovery() {
        for (keys, expected) in [
            ("windowws", "windows"),
            ("Windowws", "Windows"),
            ("WINDOWWS", "WINDOWS"),
            ("windowwsupdate", "windowsupdate"),
            ("windoww", "window"),
            ("showw", "show"),
            ("windowwork", "windowwork"),
        ] {
            let mut word = Word::default();
            for c in keys.chars() {
                word.press_configured(c, smart::JOINED);
            }
            assert_eq!(word.text, expected, "{keys}");
            word.press_configured('\u{1b}', smart::JOINED);
            assert_eq!(word.text, keys);
        }
        for (keys, expected, mode) in [
            ("ww", "w", 0),
            ("wword", "word", 0),
            ("windowws", "windowws", smart::VNI),
        ] {
            let mut word = Word::default();
            for c in keys.chars() {
                word.press_configured(c, smart::JOINED | mode);
            }
            assert_eq!(word.text, expected, "{keys}");
        }
    }

    #[test]
    fn ambiguous_english_keeps_vietnamese_syllables() {
        for (raw, expected) in [
            ("test", "tét"),
            ("loops", "lốp"),
            ("keeps", "kếp"),
            ("Test", "Tét"),
            ("TEST", "TÉT"),
            ("teest", "tết"),
            ("teste", "tết"),
            ("best", "bét"),
            ("chats", "chát"),
            ("lost", "lót"),
            ("most", "mót"),
            ("must", "mút"),
            ("reset", "rết"),
            ("tree", "trê"),
            ("longs", "lóng"),
        ] {
            for mode in [0, smart::JOINED] {
                let mut word = Word::default();
                for ch in raw.chars() {
                    word.press_configured(ch, mode);
                }
                assert_eq!(word.text, expected, "{raw}, {mode}");
                word.press_configured('\u{1b}', mode);
                assert_eq!(word.text, raw);
            }
        }
        for raw in [
            "test",
            "testing",
            "tester",
            "tested",
            "tests",
            "testers",
            "testingroom",
        ] {
            let mut word = Word::default();
            for ch in raw.chars() {
                word.press_configured(ch, smart::JOINED | smart::VNI);
            }
            assert_eq!(word.text, raw);
        }
    }
    #[test]
    fn joined_english_and_vietnamese() {
        for raw in [
            "testing",
            "tested",
            "tester",
            "tests",
            "testers",
            "windows",
            "Windows",
            "WINDOWS",
            "release",
            "Release",
            "RELEASE",
            "releases",
            "released",
            "releasing",
            "Microsoft",
            "PowerPoint",
            "Excel",
            "Word",
            "office",
            "software",
            "keyboard",
            "backspace",
            "backslash",
            "browser",
            "internet",
            "welcome",
            "download",
            "user",
            "password",
            "settings",
            "screen",
            "search",
            "computer",
            "system",
            "facebook",
            "Google",
            "GitHub",
            "English",
            "message",
            "success",
            "shortcut",
            "project",
            "screenrecorder",
            "windowmanager",
            "JavaScript",
            "Firefox",
        ] {
            for mode in [0, smart::VNI] {
                let mut w = Word::default();
                for c in raw.chars() {
                    w.press_configured(c, smart::JOINED | mode);
                }
                assert_eq!(w.text, raw, "{raw}");
                assert_eq!(w.raw(), raw);
                assert!(w.can_correct(), "{raw}");
            }
        }
        for (keys, expected) in [
            ("been", "bên"),
            ("teen", "tên"),
            ("moon", "môn"),
            ("bees", "bế"),
            ("thees", "thế"),
            ("chaofbanj", "chàobạn"),
            ("ddaaynef", "đâynè"),
            ("nmaf", "nmà"),
            ("windows<", "window"),
            ("release<e", "release"),
        ] {
            let mut w = Word::default();
            for c in keys.chars() {
                w.press_configured(if c == '<' { '\u{8}' } else { c }, smart::JOINED);
            }
            assert_eq!(w.text, expected, "{keys}");
        }
    }
    #[test]
    fn joined_vowel_extensions() {
        check("haifiiiii", "haifiiiii");
        check("mofo", "mồ");
        check("mese", "mế");
        check("mafa", "mầ");
        for (telex, vni, expected) in [
            ("baas", "ba61", "bấ"),
            ("bees", "be61", "bế"),
            ("coos", "co61", "cố"),
            ("moof", "mo62", "mồ"),
            ("mofoooooooooo", "mo2oooooooooo", "mòoooooooooo"),
            ("meseeee", "me1eeee", "méeeee"),
            ("mafaaaaaa", "ma2aaaaaa", "màaaaaaa"),
            ("mefoooooooooooo", "me2oooooooooooo", "mèoooooooooooo"),
            ("meofooo", "meo2ooo", "mèoooo"),
            ("meofooos", "meo2ooo1", "méoooo"),
            ("mefooo<", "me2ooo<", "meooo"),
            ("mafaaanhaf", "ma2aaanha2", "màaaanhà"),
            ("MESEEEE", "ME1EEEE", "MÉEEEE"),
            ("theese<", "the616<", "thế"),
            ("haifii", "hai2ii", "hàiii"),
            ("haifiinhaf", "hai2iinha2", "hàiiinhà"),
            ("haifiitoois", "hai2iito6i1", "hàiiitối"),
            ("haifiizs", "hai2ii01", "háiii"),
            ("haifiichaof", "hai2iichao2", "hàiiichào"),
            ("haifiiddeem", "hai2iid9e6m", "hàiiiđêm"),
            ("haifiiiii", "hai2iiiii", "hàiiiiii"),
            ("haiiiiiif", "haiiiiii2", "hàiiiiii"),
            ("haifiiiis", "hai2iiii1", "háiiiii"),
            ("HAIFIII", "HAI2III", "HÀIIII"),
            ("troiwfiiii", "tro7i2iiii", "trờiiiii"),
            ("ddaayfyyyy", "d9a6y2yyyy", "đầyyyyy"),
            ("nhieeufuuu", "nhie6u2uuu", "nhiềuuuu"),
            ("haifiiiiibanj", "hai2iiiiiban5", "hàiiiiiibạn"),
            ("ddaayhaifiiiii", "d9a6yhai2iiiii", "đâyhàiiiiii"),
            ("haifiii<", "hai2iii<", "haiiii"),
            ("haifiii<<", "hai2iii<<", "haiii"),
            ("haifiiif<", "hai2iii2<", "hàiiii"),
            ("uuw", "uu7", "ưu"),
        ] {
            for (keys, mode) in [(telex, 0), (vni, smart::VNI)] {
                let mut word = Word::default();
                for c in keys.chars() {
                    word.press_configured(if c == '<' { '\u{8}' } else { c }, smart::JOINED | mode);
                }
                assert_eq!(word.text, expected, "{keys}");
                if !keys.contains('<') {
                    word.press_configured('\u{1b}', smart::JOINED | mode);
                    assert_eq!(word.text, keys, "Esc after {keys}");
                }
            }
        }
    }
    #[test]
    fn joined_long_repetitions() {
        for (mode, keys, expected) in [
            (0, "mafaa", "màaa"),
            (0, "mesee", "méee"),
            (0, "meof", "mèo"),
            (smart::VNI, "ba2aa", "bàaa"),
            (smart::VNI, "be2ee", "bèee"),
            (smart::VNI, "co2oo", "còoo"),
            (smart::VNI, "hai2", "hài"),
            (0, "haif", "hài"),
        ] {
            let flags = smart::JOINED | mode;
            let repeats = expected.chars().last().unwrap().to_string().repeat(100);
            let mut w = Word::default();
            let mut result = String::new();
            for key in keys.chars().chain(repeats.chars()) {
                w.advance_joined(flags);
                result.truncate(result.len() - w.text.len());
                w.press_configured(key, flags);
                result.push_str(&w.text);
                assert!(w.text.chars().count() <= LIMIT);
            }
            assert_eq!(result, format!("{expected}{repeats}"));
        }
    }
    #[test]
    fn joined_sentence() {
        let expected = "Ápdụngchocảcâudàinhưvậyluônnha";
        for (mode, keys) in [
            (0, "Apsdungjchocarcaaudaifnhuwvaayjluoonnha"),
            (smart::VNI, "Ap1dung5choca3ca6udai2nhu7va6y5luo6nnha"),
        ] {
            let flags = mode | smart::JOINED;
            let mut w = Word::default();
            let mut result = String::new();
            for key in keys.repeat(20).chars() {
                let before = w.text.clone();
                w.advance_joined(flags);
                assert!(result.ends_with(&before));
                result.truncate(result.len() - w.text.len());
                w.press_configured(key, flags);
                result.push_str(&w.text);
                assert!(w.text.chars().count() <= LIMIT);
            }
            assert_eq!(result, expected.repeat(20), "{keys}");
        }
    }
    #[test]
    fn words() {
        let mut count = 0;
        for line in include_str!("../cases.tsv").lines() {
            let (a, b) = line.split_once('\t').unwrap();
            check(a, b);
            let mut joined = Word::default();
            for k in a.chars() {
                joined.press_configured(if k == '<' { '\u{8}' } else { k }, smart::JOINED);
            }
            assert_eq!(joined.text, b, "joined {a}");
            count += 1;
        }
        assert_eq!(count, 65);
    }
    #[test]
    fn vowel_table_and_clean_word_boundaries() {
        for (i, row) in ROWS.iter().enumerate() {
            for (tone, &c) in row.iter().enumerate() {
                assert_eq!(vowel_info(c), Some((i, tone)));
                assert_eq!(vowel_info(lower(case(c, 'A'))), Some((i, tone)));
            }
        }
        for c in ['z', 'đ', 'ß', '€', '😀', '\0'] {
            assert_eq!(vowel_info(c), None);
        }
        for size in [LIMIT - 1, LIMIT, LIMIT + 1, LIMIT * 4] {
            let word = "n".repeat(size);
            assert_eq!(type_key(&word, 'a'), format!("{word}a"));
            assert_eq!(vni::apply(&word, 'i'), format!("{word}i"));
        }
        for keys in [
            "exxe", "exx", "tieengss", "ww", "theese", "aaa", "HeLLo", "ddawng",
        ] {
            let mut w = Word::default();
            for c in keys.chars() {
                w.press_configured(c, smart::JOINED);
            }
            w.clear();
            let mut clean = Word::default();
            for c in "ddaay\u{8}\u{1b}".chars() {
                w.press_configured(c, smart::JOINED);
                clean.press_configured(c, smart::JOINED);
                assert_eq!(
                    (&w.text, w.raw(), w.can_correct()),
                    (&clean.text, clean.raw(), clean.can_correct())
                );
            }
        }
    }

    #[test]
    fn alphabet() {
        for (key, row) in [
            "a", "aw", "aa", "e", "ee", "i", "o", "oo", "ow", "u", "uw", "y",
        ]
        .iter()
        .zip(ROWS)
        {
            for (suffix, c) in ["", "s", "f", "r", "x", "j"].iter().zip(row) {
                check(&format!("{key}{suffix}"), &c.to_string());
                check(
                    &format!("{}{suffix}", key.to_uppercase()),
                    &c.to_uppercase().to_string(),
                );
            }
        }
    }
    #[test]
    fn escaped_tones_survive_a_later_shape_key() {
        for flags in [0, smart::JOINED] {
            for (v, accented) in [('a', "áàảãạ"), ('e', "éèẻẽẹ"), ('o', "óòỏõọ")]
            {
                for (k, marked) in "sfrxj".chars().zip(accented.chars()) {
                    for second in [k, k.to_ascii_uppercase()] {
                        let mut w = Word::default();
                        w.press_configured(v, flags);
                        w.press_configured(k, flags);
                        assert_eq!(w.text, marked.to_string());
                        w.press_configured(second, flags);
                        assert_eq!(w.text, format!("{v}{second}"));
                        let mut undo = w.clone();
                        undo.press_configured('\u{8}', flags);
                        assert_eq!(undo.text, marked.to_string());
                        w.press_configured(v, flags);
                        let raw = format!("{v}{k}{second}{v}");
                        assert_eq!(w.text, format!("{v}{second}{v}"), "{raw} flags={flags}");
                        assert_eq!(w.raw(), raw);
                        w.press_configured('\u{1b}', flags);
                        assert_eq!(w.text, raw);
                    }
                }
            }
        }
    }

    #[test]
    fn escaped_x_and_real_doubles_are_distinct() {
        for mode in [0, smart::JOINED] {
            let mut w = Word::default();
            let mut check_word = |keys: &str, expected: &str| {
                w.clear();
                for ch in keys.chars() {
                    w.press_configured(ch, mode);
                }
                assert_eq!(w.text, expected, "{keys}, flags={mode}");
                assert_eq!(w.raw(), keys);
            };
            for word in include_str!("english.txt")
                .lines()
                .filter(|s| s.starts_with("ex"))
            {
                check_word(&format!("exx{}", &word[2..]), word);
            }
            for word in [
                "Eiffel", "caffeine", "Norris", "Buffalo", "office", "error", "effect", "array",
                "password", "coffee", "offer", "buffer", "mirror", "assign", "address", "session",
                "message", "lesson", "borrow",
            ] {
                check_word(word, word);
            }
            for (keys, out) in [
                ("taxxi", "taxi"),
                ("affter", "after"),
                ("tassk", "task"),
                ("exxe", "exe"),
                ("tieengss", "tiêngs"),
                ("ngaxx", "ngax"),
                ("anhss", "anhs"),
                ("Vieetjj", "Viêtj"),
            ] {
                check_word(keys, out);
            }
        }
    }

    #[test]
    fn literal_tone_keeps_the_visible_prefix_during_fallback() {
        for (keys, expected) in [
            ("exxe", "exe"),
            ("EXXE", "EXE"),
            ("ExXe", "EXe"),
            ("texxt", "text"),
            ("exxcel", "excel"),
            ("exxport", "export"),
            ("exxtra", "extra"),
            ("exxecution", "execution"),
            ("exxpress", "express"),
            ("exxe<", "ex"),
            ("exxe<<", "e"),
            ("exxe<e", "exe"),
            ("exx<e", "ễ"),
            ("exe", "ễ"),
            ("exxe\u{1b}", "exxe"),
            ("exxe<\u{1b}", "ex"),
            ("exxample", "example"),
            ("error", "error"),
            ("effect", "effect"),
            ("offer", "offer"),
            ("buffer", "buffer"),
            ("mirror", "mirror"),
            ("password", "password"),
        ] {
            check(keys, expected);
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
    fn a_consonant_after_a_final_glide_does_not_steal_the_tone() {
        for (telex, vni, visible) in [
            ("daaus", "dau61", "dấu"),
            ("toois", "toi61", "tối"),
            ("laij", "lai5", "lại"),
            ("maix", "mai4", "mãi"),
            ("tuis", "tui1", "túi"),
            ("chaof", "chao2", "chào"),
            ("kieeur", "kieu63", "kiểu"),
            ("ddowif", "d9oi72", "đời"),
            ("DAAUS", "DAU61", "DẤU"),
        ] {
            for (keys, mode) in [(telex, 0), (vni, smart::VNI)] {
                for extra in [0, smart::JOINED] {
                    let mut w = Word::default();
                    for c in keys.chars() {
                        w.press_configured(c, mode | extra);
                    }
                    assert_eq!(w.text, visible, "{keys}");
                    for c in ['t', 'T', 'n', 'm', 'p', 'c'] {
                        let mut continued = w.clone();
                        continued.press_configured(c, mode | extra);
                        assert_eq!(
                            continued.text,
                            format!("{visible}{c}"),
                            "{keys}+{c} {extra}"
                        );
                    }
                }
            }
        }
        for (text, key, expected) in [
            ("hóa", 't', "hoát"),
            ("lóe", 't', "loét"),
            ("túy", 't', "tuýt"),
            ("quá", 'n', "quán"),
            ("giá", 't', "giát"),
            ("hòa", 'n', "hoàn"),
        ] {
            assert_eq!(type_key(text, key), expected);
            assert_eq!(vni::apply(text, key), expected);
        }
    }

    #[test]
    fn repair_codas_and_chained_edits() {
        for (keys, expected) in [
            ("naofp<", "nào"),
            // The stray p must leave the tone in nào alone even before undo.
            ("naofp", "nàop"),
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
