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
}
