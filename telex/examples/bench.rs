use std::{hint::black_box, time::Instant};
use telex::Word;
// Microbenchmarks, without window or rendering overhead.
fn main() {
    let words = [
        "Xin",
        "chaof",
        "Tooi",
        "ddang",
        "gox",
        "Tieengs",
        "Vieetj",
        "thuowng",
        "nguowif",
        "dduwowngf",
        "vieejc",
        "chuyeenr",
        "hoanf",
        "thuyeets",
        "Quyeets",
        "muaf",
        "Nguyeenx",
    ];
    let mut count = 0u64;
    let mut samples = Vec::new();
    let batch: usize = words.iter().map(|s| s.len()).sum();
    for _ in 0..20000 {
        let now = Instant::now();
        for keys in &words {
            let mut word = Word::default();
            for ch in keys.chars() {
                word.press(black_box(ch));
                black_box(&word.text);
            }
        }
        samples.push(now.elapsed().as_nanos() as f64 / batch as f64);
        count += batch as u64;
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "{} keys | mean {:.0} ns/key | median batch {:.0} ns/key | p95 batch {:.0} ns/key",
        count,
        samples.iter().sum::<f64>() / samples.len() as f64,
        samples[samples.len() / 2],
        samples[samples.len() * 95 / 100]
    );
    let inputs = [
        "Xin ",
        "Tôi muốn ",
        "Tôi muốn đ",
        "Tôi muốn đi ",
        "Hôm nay trời ",
        "Hôm nay t",
        "Hôm nay trời đ",
        "khogn",
        "khôgn",
        "Cảm ơn ",
        "Tôi đang gõ tiếng v",
        "b",
        "c",
        "ti",
        "tieng viet",
        "backspace",
    ];
    let mut latency = Vec::with_capacity(inputs.len() * 4000);
    for _ in 0..4000 {
        for s in inputs {
            let now = Instant::now();
            black_box(telex::smart::suggestions(black_box(s), telex::smart::ALL));
            latency.push(now.elapsed().as_nanos());
        }
    }
    latency.sort_unstable();
    println!(
        "{} suggestions | mean {} ns | median {} ns | p95 {} ns | p99 {} ns",
        latency.len(),
        latency.iter().sum::<u128>() / latency.len() as u128,
        latency[latency.len() / 2],
        latency[latency.len() * 95 / 100],
        latency[latency.len() * 99 / 100]
    );

    // Same absent key for both paths. Registry I/O is deliberately excluded.
    for n in [4, 100, 500] {
        use telex::typing::{expand_with_undo, validate, ExpansionTable};
        let text = (0..n)
            .map(|i| {
                format!(
                    "a{}{}=example",
                    char::from(b'a' + (i / 26) as u8),
                    char::from(b'a' + (i % 26) as u8)
                )
            })
            .collect::<Vec<_>>()
            .join("\r\n");
        let raw: Vec<_> = text.encode_utf16().collect();
        let table = ExpansionTable::new(text);
        let measure = |run: &mut dyn FnMut()| {
            let mut times = Vec::new();
            for _ in 0..300 {
                let start = Instant::now();
                for _ in 0..10 {
                    run();
                }
                times.push(start.elapsed().as_nanos() / 10);
            }
            times.sort_unstable();
            times[150]
        };
        let old = measure(&mut || {
            let s = String::from_utf16_lossy(black_box(&raw));
            validate(&s).unwrap();
            black_box(expand_with_undo(black_box("hello"), "hello", &s));
        });
        let linear = measure(&mut || {
            black_box(expand_with_undo(
                black_box("hello"),
                "hello",
                table.as_str(),
            ));
        });
        let prepared = measure(&mut || {
            black_box(table.expand(black_box("hello"), "hello"));
        });
        println!("{n} shortcuts | median ns/miss | decode + validate + scan {old} | scan {linear} | prepared {prepared}");
    }
}
