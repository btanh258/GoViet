//! Compile with rustc --edition=2021 tools/lexicon.rs -o target/lexicon.exe
//! Run target/lexicon.exe target/nguoi_choi.txt from the repository root.
//! See dist/Nguon-du-lieu.txt for the pinned source and data license.
#[path = "../telex/src/fold.rs"]
mod fold;
use std::{collections::BTreeSet, fs};
fn main() {
    let data = include_bytes!("../telex/src/lex.bin");
    let num = |at| u16::from_le_bytes([data[at], data[at + 1]]) as usize;
    let offset = |id| 4 + 2 * num(0) + num(id * 2);
    let known: BTreeSet<_> = (1..=num(0))
        .map(|id| {
            let p = offset(id);
            std::str::from_utf8(&data[p + 3 + data[p + 2] as usize..offset(id + 1)]).unwrap()
        })
        .collect();
    let words = fs::read_to_string(std::env::args().nth(1).unwrap())
        .unwrap()
        .to_lowercase();
    let extra: BTreeSet<_> = words
        .split_whitespace()
        .filter(|w| {
            let key = fold::fold(w);
            key.len() <= 7
                && key.bytes().all(|b| b.is_ascii_lowercase())
                && !known.contains(w)
                && !key.contains(['f', 'j', 'w', 'z'])
        })
        .collect();
    let mut out = String::new();
    for word in &extra {
        out.push_str(word);
        out.push('\n');
    }
    assert!(extra.contains("tét") && out.len() < 65536);
    println!(
        "{} + {} = {} entries",
        known.len(),
        extra.len(),
        known.len() + extra.len()
    );
    fs::write("telex/src/supplement.txt", out).unwrap();
}
