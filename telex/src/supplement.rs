//! Extra recognition vocabulary, kept separate from numeric context IDs.
//! CC BY-SA 4.0, adapted from Vietnamese Wiktionary via banhmi-collab.
//! Source, attribution and license in dist/Nguon-du-lieu.txt.
const DATA: &[u8] = include_bytes!("supplement.txt");
use super::wordlist;
const COUNT: usize = wordlist::count(DATA);
static OFFSETS: [u16; COUNT + 1] = wordlist::index(DATA);
pub(super) fn contains(word: &str) -> bool {
    wordlist::contains(DATA, &OFFSETS, word.as_bytes())
}

#[test]
fn distinct_sorted_words() {
    let mut last = "";
    for word in include_str!("supplement.txt").lines() {
        assert!(word > last && contains(word), "{word}");
        assert_eq!(super::smart::word_id(word), 0);
        last = word;
    }
    assert!(contains("tét") && contains("trê"));
    assert!(!contains("") && !contains("abcxyz"));
}
