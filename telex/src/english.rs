//! Offline detection for Telex collisions in joined input. Only completed
//! tokens are looked up, never partial segments of a Vietnamese sentence.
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
