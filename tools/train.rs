// From the workspace root: rustc --edition=2021 -O tools/train.rs -o target/train.exe
// target/train.exe target/vie.tsv
#[path = "../telex/src/fold.rs"]
mod fold;
use fold::fold;
use std::{
    collections::{BTreeMap as Map, BTreeSet},
    fs,
};
fn put(v: &mut Vec<u8>, x: usize) {
    v.extend(u16::try_from(x).unwrap().to_le_bytes());
}
fn main() {
    let input = fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut authors = BTreeSet::new();
    let mut freq = Map::new();
    let mut grams = Map::new();
    let mut ingest = |sentence: &str, weight: usize| {
        let mut a = String::new();
        let mut b = String::new();
        for part in sentence.split_whitespace() {
            let w = part
                .trim_matches(|c: char| !c.is_alphabetic())
                .to_lowercase();
            let key = fold(&w);
            if key.is_empty()
                || key.len() > 8
                || !key.bytes().all(|x| x.is_ascii_lowercase())
                || matches!(
                    w.as_str(),
                    "tom"
                        | "mary"
                        | "john"
                        | "japan"
                        | "tokyo"
                        | "boston"
                        | "alice"
                        | "bạnấy"
                        | "fuck"
                        | "địt"
                        | "đéo"
                        | "cặc"
                        | "lồn"
                        | "đụ"
                        | "đĩ"
                        | "buồi"
                        | "chịch"
                        | "đít"
                        | "tìnhdục"
                        | "the"
                        | "and"
                )
            {
                a.clear();
                b.clear();
                continue;
            }
            *freq.entry(w.clone()).or_insert(0usize) += weight;
            if !b.is_empty() {
                *grams
                    .entry((String::new(), b.clone(), w.clone()))
                    .or_insert(0) += weight;
                if !a.is_empty() {
                    *grams.entry((a, b.clone(), w.clone())).or_insert(0) += weight;
                }
            }
            a = b;
            b = w;
            if !part.ends_with(char::is_alphabetic) {
                a.clear();
                b.clear();
            }
        }
    };
    for line in input.lines() {
        let mut t = line.split('\t');
        if t.nth(1) != Some("vie") {
            continue;
        }
        let Some(text) = t.next() else { continue };
        if let Some(author) = t.next() {
            if !author.is_empty() && author != "\\N" {
                authors.insert(author);
            }
        }
        ingest(text, 1);
    }
    for line in include_str!("conversation.txt").lines() {
        if let Some((weight, text)) = line.split_once(' ') {
            ingest(text, weight.parse().unwrap());
        }
    }
    let mut vocab: Vec<_> = freq
        .into_iter()
        .filter(|(_, n)| *n >= 2)
        .map(|(w, n)| (fold(&w), w, n))
        .collect();
    vocab.sort();
    let mut ids = Map::new();
    let mut index = vec![];
    let mut words = vec![];
    put(&mut index, vocab.len());
    for (i, (k, w, n)) in vocab.iter().enumerate() {
        ids.insert(w, i + 1);
        put(&mut index, words.len());
        put(&mut words, *n);
        words.push(k.len() as u8);
        words.extend(k.as_bytes());
        words.extend(w.as_bytes());
    }
    put(&mut index, words.len());
    index.extend(words);
    let mut scores = Map::new();
    for ((a, b, c), n) in grams {
        if n < if a.is_empty() { 3 } else { 4 } {
            continue;
        }
        let ai = if a.is_empty() {
            0
        } else if let Some(x) = ids.get(&a) {
            *x
        } else {
            continue;
        };
        if let (Some(&bi), Some(&ci)) = (ids.get(&b), ids.get(&c)) {
            scores.insert((ai, bi, ci), n);
        }
    }
    let mut data = vec![];
    for ((a, b, c), n) in &scores {
        for x in [a, b, c, n] {
            put(&mut data, *x);
        }
    }
    println!(
        "{} samples, {} types, {} bigrams, {} trigrams, {} bytes",
        input.lines().count(),
        vocab.len(),
        scores.keys().filter(|k| k.0 == 0).count(),
        scores.keys().filter(|k| k.0 != 0).count(),
        index.len() + data.len()
    );
    fs::write("telex/src/lex.bin", index).unwrap();
    fs::write("telex/src/context.bin", data).unwrap();
    let credit=format!("Nguồn dữ liệu ngôn ngữ của Gõ Việt\n\nTatoeba • Vietnamese sentences • 26-12-2026\nhttps://tatoeba.org/en/downloads\nhttps://downloads.tatoeba.org/exports/per_language/vie/vie_sentences_detailed.tsv.bz2\nCC BY 2.0 FR • https://creativecommons.org/licenses/by/2.0/fr/\n\nDữ liệu được chuẩn hóa, tách từ, lọc và tổng hợp thành tần suất từ và cụm hai đến ba từ. Gõ Việt bổ sung mẫu hội thoại riêng. Không đóng gói câu gốc.\n\nTác giả đóng góp theo bản xuất dữ liệu Tatoeba\n{}\n",authors.into_iter().collect::<Vec<_>>().join(", "));
    fs::write("dist/Nguon-du-lieu.txt", credit + include_str!("lexicon-credit.txt")).unwrap();
}
