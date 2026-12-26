use telex::smart::*;
fn main() {
    for line in [
        "xin chao ban",
        "hom nay troi dep qua",
        "toi dang lam viec",
        "toi yeu ban",
        "cam on ban rat nhieu",
        "toi la nguoi viet nam",
        "toi muon di hoc",
        "toi muon an com",
        "cai ban",
        "ban hang",
        "an com chua",
        "ban dang lam gi",
        "tieng viet",
        "toi dang go tieng viet",
        "chuc ban ngu ngon",
        "thuyet voi",
        "khôgn",
        "Ảnh sao đêm cho con",
        "go x",
        "Xin chào",
        "Hello world",
        "toi dang hoc tieng viet",
        "troi hom nay dep qua",
        "toi muon di choi",
    ] {
        let mut s = String::new();
        for w in line.split_whitespace() {
            s.push_str(w);
            if let Some(edit) = correction(&s, ALL) {
                s.truncate(s.len() - edit.old.len());
                s.push_str(&edit.new);
            }
            s.push(' ');
        }
        println!("{line} -> {s}");
    }
    for s in [
        "",
        "Xin ",
        "xin ch",
        "Tôi đang ",
        "Tôi muốn ",
        "Cảm ơn ",
        "Hôm nay ",
        "Hôm nay trời ",
        "tôi muốn đi ",
        "chào ",
        "bạn có ",
        "anh yêu ",
        "tôi yêu ",
        "tiếng ",
        "khôgn",
        "go",
        "ban",
        "xin chào ",
    ] {
        println!(
            "{s:?} => {:?}",
            suggestions(s, ALL)
                .iter()
                .map(|v| v.new.as_str())
                .collect::<Vec<_>>()
        );
    }
}
