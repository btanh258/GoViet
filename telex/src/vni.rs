//! VNI uses the same vowel placement, correction history and deletion
//! rules as Telex. Letters themselves are always literal.
use super::{case, lower, nucleus, plausible, render, strip, Word};

pub fn digit(vk: usize, shift: bool) -> Option<char> {
    (!shift && (48..=57).contains(&vk)).then_some(vk as u8 as char)
}
pub(super) fn apply(text: &str, key: char) -> String {
    let literal = || {
        let mut out = String::with_capacity(text.len() + key.len_utf8());
        out.push_str(text);
        out.push(key);
        out
    };
    if text.is_empty() || text.bytes().any(|c| c.is_ascii_digit()) {
        return literal();
    }
    if !key.is_ascii_digit() {
        return super::edit_letters(text, |_, tone| (tone, Some(key)));
    }
    if !plausible(text) {
        return literal();
    }
    let mut letters: Vec<_> = text.chars().collect();
    let tone = strip(&mut letters);
    let r = nucleus(&letters);
    let mut repeat = false;
    match key {
        '0' if tone != 0 => return render(letters, 0),
        '1'..='5' if !r.is_empty() => {
            let next = (key as u8 - b'0') as usize;
            if next != tone {
                return render(letters, next);
            }
            let mut out = render(letters, 0);
            out.push(key);
            return out;
        }
        '9' if matches!(lower(letters[0]), 'd' | 'đ') => {
            repeat = lower(letters[0]) == 'đ';
            letters[0] = case(if repeat { 'd' } else { 'đ' }, letters[0]);
        }
        '6' | '7' | '8' => {
            let pair = r.clone().find(|&i| {
                i + 1 < r.end
                    && matches!(lower(letters[i]), 'u' | 'ư')
                    && matches!(lower(letters[i + 1]), 'o' | 'ơ')
            });
            if let (Some(i), '7') = (pair, key) {
                repeat = lower(letters[i + 1]) == 'ơ';
                let open = i + 2 == letters.len()
                    && i == 2
                    && lower(letters[0]) == 't'
                    && lower(letters[1]) == 'h'
                    && lower(letters[i]) == 'u';
                letters[i] = case(if repeat || open { 'u' } else { 'ư' }, letters[i]);
                letters[i + 1] = case(if repeat { 'o' } else { 'ơ' }, letters[i + 1]);
            } else {
                let mut found = false;
                let uu = key == '7'
                    && r.len() == 2
                    && lower(letters[r.start + 1]) == 'u'
                    && matches!(lower(letters[r.start]), 'u' | 'ư');
                for i in r.clone().rev() {
                    if uu && i != r.start {
                        continue;
                    }
                    let c = lower(letters[i]);
                    let (plain, marked) = match (key, c) {
                        ('6', 'a' | 'â' | 'ă') => ('a', 'â'),
                        ('6', 'e' | 'ê') => ('e', 'ê'),
                        ('6', 'o' | 'ô' | 'ơ') => ('o', 'ô'),
                        ('7', 'o' | 'ô' | 'ơ') => ('o', 'ơ'),
                        ('7', 'u' | 'ư') => ('u', 'ư'),
                        ('8', 'a' | 'â' | 'ă') => ('a', 'ă'),
                        _ => continue,
                    };
                    repeat = c == marked;
                    letters[i] = case(if repeat { plain } else { marked }, letters[i]);
                    if marked == 'ô' && i > r.start && lower(letters[i - 1]) == 'ư' {
                        letters[i - 1] = case('u', letters[i - 1]);
                    }
                    found = true;
                    break;
                }
                if !found {
                    return literal();
                }
            }
        }
        _ => return literal(),
    }
    let mut out = render(letters, tone);
    if repeat {
        out.push(key);
    }
    out
}
impl Word {
    pub fn press_mode(&mut self, key: char, vni: bool) {
        if !vni || matches!(key, '\u{8}' | '\u{1b}') {
            self.press(key);
            return;
        }
        if self.full() {
            *self = Self::default();
        }
        self.prior_spelling = None;
        self.repeated_tone = false;
        // VNI letters are literal until an accent could change position.
        if self.text.is_empty()
            || (!key.is_ascii_digit() && self.text.is_ascii())
            || self.text.bytes().any(|c| c.is_ascii_digit())
        {
            self.manual = key.is_ascii_digit();
            self.text.push(key);
            self.raw.push(key);
            return;
        }
        let next = apply(&self.text, key);
        self.manual = key == '0' || next.ends_with(|c: char| c.is_ascii_digit());
        if key.is_ascii_digit() && next.ends_with(key) && !next.starts_with(&self.text) {
            self.prior_spelling = Some(std::mem::take(&mut self.text));
        }
        self.raw.push(key);
        self.text = next;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vni_words() {
        for (keys, out) in [
            ("A1", "Á"),
            ("a12", "à"),
            ("a3", "ả"),
            ("a4", "ã"),
            ("a5", "ạ"),
            ("a61", "ấ"),
            ("a8", "ă"),
            ("a81", "ắ"),
            ("a180", "ă"),
            ("a68", "ă"),
            ("a86", "â"),
            ("o7", "ơ"),
            ("o76", "ô"),
            ("uu7", "ưu"),
            ("u7u", "ưu"),
            ("ua7", "ưa"),
            ("d9", "đ"),
            ("D9", "Đ"),
            ("day96", "đây"),
            ("day96\u{8}\u{8}", "day"),
            ("Tie61ng", "Tiếng"),
            ("Vie6t5", "Việt"),
            ("Tieng61", "Tiếng"),
            ("Viet56", "Việt"),
            ("d9uong72", "đường"),
            ("duong972", "đường"),
            ("d9u7o7ng2", "đường"),
            ("thu7o7", "thươ"),
            ("a11", "a1"),
            ("a11\u{8}", "á"),
            ("a66", "a6"),
            ("a66\u{8}", "â"),
            ("a88\u{8}", "ă"),
            ("o77\u{8}", "ơ"),
            ("d99\u{8}", "đ"),
            ("the616\u{8}", "thế"),
            ("nao2p\u{8}", "nào"),
            ("go4c\u{8}", "gõ"),
            ("go4c61", "gốc"),
            ("Anh31", "Ánh"),
            ("A1\u{1b}", "A1"),
            ("0123456789", "0123456789"),
            ("backspace", "backspace"),
            ("ddawsw", "ddawsw"),
            ("ww", "ww"),
            ("data", "data"),
            ("a0", "a0"),
            ("d1", "d1"),
            ("a7", "a7"),
            ("o8", "o8"),
        ] {
            let mut w = Word::default();
            for ch in keys.chars() {
                w.press_mode(ch, true);
            }
            assert_eq!(w.text, out, "{keys}");
        }
        for (left, right, key, expected) in [
            ("Ả", "nh", '1', "Ánh"),
            ("day", "", '9', "đay"),
            ("đay", "", '6', "đây"),
            ("gõc", "", '6', "gỗc"),
            ("gỗc", "", '1', "gốc"),
        ] {
            let rev = crate::revise_mode(
                &left.encode_utf16().collect::<Vec<_>>(),
                &right.encode_utf16().collect::<Vec<_>>(),
                key,
                true,
            )
            .unwrap();
            assert_eq!(rev.replacement, expected);
        }
        assert!(digit(0x61, false).is_none());
        assert!(digit(49, true).is_none());
        assert_eq!(digit(49, false), Some('1'));
    }
}
