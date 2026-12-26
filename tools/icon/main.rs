//! Build the original Gõ Việt mark as multiple anti-aliased Windows icon sizes.
//! cargo run --manifest-path tools/icon/Cargo.toml --target-dir target/icon-build
fn stroke(x: f64, y: f64, a: (f64, f64), b: (f64, f64), r: f64) -> bool {
    let (u, v) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * u + (y - a.1) * v) / (u * u + v * v)).clamp(0., 1.);
    (x - a.0 - u * t).powi(2) + (y - a.1 - v * t).powi(2) <= r * r
}
fn sample(x: f64, y: f64, english: bool) -> [u32; 4] {
    let dx = ((x - 32.).abs() - 18.).max(0.);
    let dy = ((y - 32.).abs() - 18.).max(0.);
    if dx * dx + dy * dy > 14. * 14. {
        return [0; 4];
    }
    if english {
        if stroke(x, y, (19., 16.), (19., 48.), 4.4)
            || [16., 32., 48.]
                .iter()
                .any(|&t| stroke(x, y, (19., t), (if t == 32. { 41. } else { 45. }, t), 4.4))
        {
            return [255, 255, 255, 255];
        }
        return [158, 74, 38, 255];
    }
    if stroke(x, y, (15., 16.), (32., 49.), 4.7) || stroke(x, y, (32., 49.), (49., 16.), 4.7) {
        return [255, 255, 255, 255];
    }

    [99, 103, 0, 255]
}
fn data(n: u32, english: bool) -> Vec<u8> {
    let mut b = Vec::new();
    for y in 0..n {
        for x in 0..n {
            let mut p = [0u32; 4];
            for j in 0..8 {
                for i in 0..8 {
                    let point = |x, i| ((8 * x + i) as f64 + 0.5) * 8. / (n as f64);
                    for (k, c) in sample(point(x, i), point(y, j), english).iter().enumerate() {
                        p[k] += c
                    }
                }
            }
            let count = (p[3] / 255).max(1);
            for c in p[..3].iter().rev() {
                b.push(((c + count / 2) / count) as u8);
            }
            b.push(((p[3] + 32) / 64) as u8);
        }
    }
    let mut output = Vec::new();
    let mut encoder = png::Encoder::new(&mut output, n, n);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(&b)
        .unwrap();
    output
}
fn main() {
    generate(false);
    generate(true);
}
fn generate(english: bool) {
    let sizes = [
        16, 20, 24, 28, 32, 40, 42, 48, 52, 53, 56, 63, 64, 84, 128, 256,
    ];
    let mut bytes = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut images = Vec::new();
    for size in sizes {
        let item = data(size, english);
        bytes.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        bytes.extend((item.len() as u32).to_le_bytes());
        bytes.extend(((6 + 16 * sizes.len() + images.len()) as u32).to_le_bytes());
        images.extend(item);
    }
    bytes.extend(images);
    std::fs::write(
        if english {
            "app/English.ico"
        } else {
            "app/GoViet.ico"
        },
        bytes,
    )
    .unwrap()
}
