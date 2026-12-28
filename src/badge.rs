//! Keep the tray letter plain and the window icons decorated. Only generated
//! icons are owned by the app. The fallback icons are shared.
use super::*;

const TRAY_SLOT: usize = 2;
thread_local! {
    static OWNED: Cell<[HICON; TRAY_SLOT + 1]> = const { Cell::new([null_mut(); TRAY_SLOT + 1]) };
}

#[derive(Clone, Copy)]
enum Badge {
    Decorated,
    Tray,
}

// Extra hues for E. Index by the actual palette
// so previews and the notification area agree even during a theme change.
fn palette_index(p: &view::Palette) -> usize {
    let night = (p.bg & 255) < 128;
    settings::STYLES[1..]
        .iter()
        .position(|&s| view::colors(s, night).is_some_and(|other| std::ptr::eq(other, p)))
        .unwrap_or(0)
}
fn english_background(p: &view::Palette) -> u32 {
    let (day, evening) = [
        (0x11655a, 0x78e6d6),
        (0x385690, 0x75d4ed),
        (0xb14f32, 0xffb092),
        (0x006570, 0x7fe2e1),
        (0xb14721, 0xffd275),
        (0xa92e4c, 0xffab9e),
    ][palette_index(p)];
    if p.bg & 255 < 128 {
        evening
    } else {
        day
    }
}
fn colors(p: Option<&view::Palette>, viet: bool) -> (u32, u32) {
    let rgb = |c: u32| c.swap_bytes() >> 8;
    let Some(p) = p else {
        return if viet {
            (0x006763, 0xffffff)
        } else {
            (0x264a9e, 0xffffff)
        };
    };
    if viet {
        return (rgb(p.accent), rgb(p.on_accent));
    }
    (
        english_background(p),
        if rgb(p.bg) >> 16 < 128 {
            0x171828
        } else {
            0xffffff
        },
    )
}

// The same 64-unit, round-ended strokes as tools/icon. Evaluate the edge
// coverage at the requested system size so small icons stay crisp.
fn render(p: Option<&view::Palette>, viet: bool, size: i32, badge: Badge, pixels: &mut [u32]) {
    let colors = colors(p, viet);
    let mark = match badge {
        Badge::Decorated => p,
        Badge::Tray => None,
    };
    // Downsample the letter and any mark together, keeping RGB unassociated
    // for the Windows icon resource. Never blend black into transparent edges.
    let n = size as usize;
    let k = if size <= 48 {
        4
    } else if size <= 96 {
        2
    } else {
        1
    };
    if k == 1 {
        raster(colors, mark, viet, size, false, pixels);
        return;
    }
    let stride = n * k;
    let mut samples = vec![0; stride * stride];
    raster(colors, mark, viet, stride as i32, size <= 22, &mut samples);
    for (idx, dst) in pixels.iter_mut().enumerate() {
        let start = (idx / n * stride + idx % n) * k;
        let (mut alpha, mut r, mut g, mut b) = (0, 0, 0, 0);
        for j in 0..k {
            let pos = start + j * stride;
            for &sample in &samples[pos..pos + k] {
                let a = sample >> 24;
                alpha += a;
                r += a * ((sample >> 16) & 255);
                g += a * ((sample >> 8) & 255);
                b += a * (sample & 255);
            }
        }
        let count = (k * k) as u32;
        let color = |v| (v + alpha / 2) / alpha.max(1);
        *dst =
            (((alpha + count / 2) / count) << 24) | (color(r) << 16) | (color(g) << 8) | color(b);
    }
}

fn raster(
    (bg, fg): (u32, u32),
    mark: Option<&view::Palette>,
    viet: bool,
    size: i32,
    small: bool,
    pixels: &mut [u32],
) {
    // Use the same centered letter under every seasonal emblem.
    let left = 19.;
    let right = 64. - left;
    let s = size as f32 / 64.;
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let x = (i % size as usize) as f32 + 0.5;
        let y = (i / size as usize) as f32 + 0.5;
        let dx = ((x - 32. * s).abs() - 18. * s).max(0.);
        let dy = ((y - 32. * s).abs() - 18. * s).max(0.);
        let edge = 14. * s - (dx * dx + dy * dy).sqrt();
        let alpha = (edge + 0.5).clamp(0., 1.);
        let stroke = |a: f32, b: f32, c: f32, d: f32| {
            let (u, v) = ((c - a) * s, (d - b) * s);
            let (x, y) = (x - a * s, y - b * s);
            let t = ((x * u + y * v) / (u * u + v * v)).clamp(0., 1.);
            ((x - u * t).powi(2) + (y - v * t).powi(2)).sqrt()
        };
        let coverage = if viet {
            5.7 * s + 0.5 - stroke(15., 16., 32., 49.).min(stroke(32., 49., 49., 16.))
        } else {
            5.3 * s + 0.5
                - stroke(left, 16., left, 48.)
                    .min(stroke(left, 16., right, 16.))
                    .min(stroke(left, 32., right - 4., 32.))
                    .min(stroke(left, 48., right, 48.))
        };
        *pixel = (((alpha * 255. + 0.5) as u32) << 24) | view::blend(bg, fg, coverage);
    }
    if let Some(p) = mark {
        view::badge_mark(
            pixels,
            size as usize,
            settings::STYLES[1 + palette_index(p)],
            p.bg & 255 < 128,
            bg,
            small,
        );
    }
}

pub unsafe fn paint(
    dc: HDC,
    x: i32,
    y: i32,
    size: i32,
    background: u32,
    p: Option<&view::Palette>,
) {
    if RectVisible(
        dc,
        &RECT {
            left: x,
            top: y,
            right: x + size,
            bottom: y + size,
        },
    ) == 0
    {
        return;
    }
    let mut pixels = vec![0; (size * size) as usize];
    render(p, VIET.get(), size, Badge::Decorated, &mut pixels);
    let surface = background.swap_bytes() >> 8;
    for c in &mut pixels {
        *c = view::blend(surface, *c, (*c >> 24) as f32 / 255.);
    }
    view::blit(dc, x, y, size, size, &pixels);
}

unsafe fn native(p: Option<&view::Palette>, viet: bool, size: i32, badge: Badge) -> HICON {
    if !(1..=512).contains(&size) {
        return null_mut();
    }
    let n = size as usize;
    // Icon DIBs have a bottom-up BGRA image followed by a 1-bit AND mask.
    let header = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as _,
        biWidth: size,
        biHeight: 2 * size,
        biPlanes: 1,
        biBitCount: 32,
        ..Default::default()
    };
    let words = size_of::<BITMAPINFOHEADER>() / 4;
    let mut data = vec![0u32; words + n * n + n.div_ceil(32) * n];
    data.as_mut_ptr().cast::<BITMAPINFOHEADER>().write(header);
    let (pixels, mask) = data[words..].split_at_mut(n * n);
    render(p, viet, size, badge, pixels);
    for y in 0..n / 2 {
        for x in 0..n {
            pixels.swap(y * n + x, (n - 1 - y) * n + x);
        }
    }
    for (i, c) in pixels.iter().enumerate() {
        if c >> 24 == 0 {
            let x = i % n;
            let bit = 0x80000000u32 >> (x % 32);
            mask[i / n * n.div_ceil(32) + x / 32] |= bit.swap_bytes();
        }
    }
    CreateIconFromResourceEx(
        data.as_ptr().cast(),
        (data.len() * 4) as u32,
        1,
        0x30000,
        size,
        size,
        0,
    )
}

pub unsafe fn update(h: HWND) {
    let mut owned = OWNED.get();
    for (slot, (index, metric)) in [
        (Some(ICON_SMALL), SM_CXSMICON),
        (Some(ICON_BIG), SM_CXICON),
        (None, SM_CXSMICON),
    ]
    .into_iter()
    .enumerate()
    {
        let size = GetSystemMetrics(metric);
        let badge = if index.is_some() {
            Badge::Decorated
        } else {
            Badge::Tray
        };
        let custom =
            view::palette().map_or(null_mut(), |p| native(Some(p), VIET.get(), size, badge));
        if let Some(index) = index {
            let icon = if custom.is_null() {
                fallback(size)
            } else {
                custom
            };
            if icon.is_null() {
                continue;
            }
            SendMessageW(h, WM_SETICON, index as usize, icon as isize);
        }
        let old = std::mem::replace(&mut owned[slot], custom);
        if !old.is_null() {
            DestroyIcon(old);
        }
    }
    OWNED.set(owned);
}

unsafe fn fallback(size: i32) -> HICON {
    LoadImageW(
        GetModuleHandleW(null()),
        icon_id() as _,
        IMAGE_ICON,
        size,
        size,
        LR_SHARED,
    )
}

pub unsafe fn tray_icon() -> HICON {
    let icon = OWNED.get()[TRAY_SLOT];
    if icon.is_null() {
        fallback(GetSystemMetrics(SM_CXSMICON))
    } else {
        icon
    }
}

pub unsafe fn release() {
    for icon in OWNED.take() {
        if !icon.is_null() {
            DestroyIcon(icon);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn centered_letters_and_matching_outer_bars() {
        for night in [false, true] {
            let p = view::colors(settings::BLOSSOM, night);
            for viet in [true, false] {
                let (_, fg) = colors(p, viet);
                for n in [16, 20, 24, 32, 40] {
                    let mut pixels = vec![0; n * n];
                    render(p, viet, n as i32, Badge::Decorated, &mut pixels);
                    let span = |y: usize| {
                        let row = &pixels[y * n..(y + 1) * n];
                        let solid = |c: &u32| *c == (0xff000000 | fg);
                        (
                            row.iter().position(solid).unwrap(),
                            row.iter().rposition(solid).unwrap(),
                        )
                    };
                    // Compare both rounded tips above the E's vertical stem.
                    let top = span(n / 4 - 1);
                    assert_eq!(top.0 + top.1, n - 1, "viet={viet} n={n} top={top:?}");
                    if !viet {
                        // Check the underlying E before its lower tip is overlaid.
                        let mut plain = vec![0; n * n];
                        render(p, false, n as i32, Badge::Tray, &mut plain);
                        assert_eq!(
                            &plain[n * (n / 4 - 1)..n * (n / 4)],
                            &plain[n * (n - n / 4)..n * (n - n / 4 + 1)]
                        );
                        assert!(span(n / 2).1 < top.1);
                    }
                    if night {
                        // Deep plum petals remain visible on both pale badge colors.
                        let petals = pixels
                            .chunks_exact(n)
                            .skip(7 * n / 10)
                            .flat_map(|row| &row[7 * n / 10..])
                            .filter(|&&c| ((c >> 8) & 255) < 110 && ((c >> 16) & 255) > 90)
                            .count();
                        assert!(petals >= 2, "n={n} viet={viet} petals={petals}");
                    }
                }
            }
        }
    }
    #[test]
    fn window_badges_keep_the_seasonal_mark() {
        for &style in &settings::STYLES[1..] {
            for night in [false, true] {
                let p = view::colors(style, night).unwrap();
                for viet in [true, false] {
                    for n in [16, 20, 24, 32, 40] {
                        let mut pixels = vec![0; n * n];
                        render(Some(p), viet, n as i32, Badge::Decorated, &mut pixels);
                        let (bg, _) = colors(Some(p), viet);
                        // The outermost row and column must stay free of artwork.
                        for i in 0..n {
                            for c in [pixels[(i + 1) * n - 1], pixels[n * (n - 1) + i]] {
                                assert!(c >> 24 == 0 || c & 0xffffff == bg,
                                    "edge {style} night={night} viet={viet} size={n} i={i} color={c:x}");
                            }
                        }
                        let mut distinct = 0;
                        for y in n * 2 / 3..n {
                            for x in n * 2 / 3..n {
                                let c = pixels[y * n + x];
                                if c >> 24 == 255
                                    && [0, 8, 16].into_iter().any(|k| {
                                        ((c >> k) & 255u32).abs_diff((bg >> k) & 255u32) > 45
                                    })
                                {
                                    distinct += 1;
                                }
                            }
                        }
                        assert!(
                            distinct >= 3,
                            "{style} night={night} viet={viet} size={n}: {distinct}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn christmas_flake_contrasts_with_both_badges() {
        for night in [false, true] {
            let palette = view::colors(settings::NOEL, night).unwrap();
            for viet in [true, false] {
                for size in [24, 32, 40, 48] {
                    let mut pixels = vec![0; size * size];
                    render(
                        Some(palette),
                        viet,
                        size as i32,
                        Badge::Decorated,
                        &mut pixels,
                    );
                    let center = size * 63 / 80 * (size + 1);
                    let value = pixels[center];
                    assert_eq!(value >> 24, 255);
                    let red = (value >> 16) & 255;
                    let green = (value >> 8) & 255;
                    assert!(
                        if night {
                            green < 165 && red < 105
                        } else {
                            red > 140 && green > 140
                        },
                        "night={night} V={viet} size={size} color={value:x}"
                    );
                }
            }
        }
    }
    #[test]
    fn tray_letters_have_no_seasonal_overlay() {
        for &style in &settings::STYLES[1..] {
            for night in [false, true] {
                let p = view::colors(style, night);
                for viet in [true, false] {
                    for n in [16, 20, 24, 32, 40, 48, 64] {
                        let mut pixels = vec![0; n * n];
                        render(p, viet, n as i32, Badge::Tray, &mut pixels);
                        // V is symmetric left to right, E top to bottom. A
                        // corner ornament would break the letter's symmetry.
                        for y in 0..n {
                            for x in 0..n {
                                let mirror = if viet {
                                    y * n + n - 1 - x
                                } else {
                                    (n - 1 - y) * n + x
                                };
                                let a = pixels[y * n + x].to_le_bytes();
                                let b = pixels[mirror].to_le_bytes();
                                assert!(
                                    a.iter().zip(b).all(|(&l, r)| l.abs_diff(r) <= 1),
                                    "{style} night={night} viet={viet} size={n} at {x},{y}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn native_icon_sizes() {
        unsafe {
            crate::tests::bitmap(458, 672, "target/tray-preview.bmp", |dc| {
                for (row, (style, night, name)) in [
                    (settings::TET, false, "Tết Việt · Sáng"),
                    (settings::TET, true, "Tết Việt · Tối"),
                    (settings::BLOSSOM, false, "Hoa ban · Sáng"),
                    (settings::BLOSSOM, true, "Hoa ban · Tối"),
                    (settings::SEA, false, "Biển · Sáng"),
                    (settings::SEA, true, "Biển · Tối"),
                    (settings::AUTUMN, false, "Thu lá vàng · Sáng"),
                    (settings::AUTUMN, true, "Thu lá vàng · Tối"),
                    (settings::MOON, false, "Trung thu · Sáng"),
                    (settings::MOON, true, "Trung thu · Tối"),
                    (settings::NOEL, false, "Giáng sinh · Sáng"),
                    (settings::NOEL, true, "Giáng sinh · Tối"),
                ]
                .into_iter()
                .enumerate()
                {
                    let p = view::colors(style, night).unwrap();
                    let top = 56 * row as i32;
                    let bounds = RECT {
                        left: 0,
                        top,
                        right: 458,
                        bottom: top + 56,
                    };
                    SetDCBrushColor(dc, p.bg);
                    FillRect(dc, &bounds, GetStockObject(DC_BRUSH));
                    view::text(
                        dc,
                        name,
                        RECT { left: 20, ..bounds },
                        16,
                        true,
                        p.text,
                        DT_LEFT,
                    );
                    for (x, size) in [(168, 16), (225, 20), (292, 24), (368, 32)] {
                        for (i, viet) in [true, false].into_iter().enumerate() {
                            let icon = native(Some(p), viet, size, Badge::Tray);
                            assert!(!icon.is_null());
                            let left = x + i as i32 * (size + 6);
                            let y = top + (56 - size) / 2;
                            assert_ne!(
                                DrawIconEx(dc, left, y, icon, size, size, 0, null_mut(), DI_NORMAL),
                                0
                            );
                            assert_eq!(GetPixel(dc, left, y), p.bg);
                            let top = GetPixel(dc, left + size / 2, y + 1);
                            if viet {
                                assert_eq!(top, p.accent);
                            } else {
                                assert_ne!(top, p.accent);
                                assert_eq!(top, colors(Some(p), false).0.swap_bytes() >> 8);
                            }
                            assert_ne!(DestroyIcon(icon), 0);
                        }
                    }
                }
            });
            view::release_fonts();
        }
    }
    #[test]
    fn repeated_switches_release_old_icons() {
        unsafe {
            let h = create();
            let styles = [
                settings::SEA,
                settings::AUTUMN | telex::smart::ENGLISH,
                settings::AUTUMN | telex::smart::DARK,
                0,
            ];
            for style in styles.into_iter().cycle().take(120) {
                let previous = OWNED.get();
                assist::FLAGS.set(style);
                mode_icons(h);
                for old in previous.into_iter().filter(|v| !v.is_null()) {
                    let mut info = ICONINFO::default();
                    assert_eq!(GetIconInfo(old, &mut info), 0);
                }
                assert!(OWNED.get().iter().all(|i| !i.is_null()));
            }
            assist::FLAGS.set(settings::SEA);
            mode_icons(h);
            DestroyWindow(h);
            assert!(OWNED.get().iter().all(|i| i.is_null()));
        }
    }
}

#[test]
fn identical_icon_silhouettes() {
    for size in [16, 20, 24, 32, 48] {
        let mut v = vec![0; size * size];
        let mut e = v.clone();
        for style in settings::STYLES.into_iter().skip(1) {
            for night in [false, true] {
                let p = view::colors(style, night);
                render(p, true, size as i32, Badge::Tray, &mut v);
                render(p, false, size as i32, Badge::Tray, &mut e);
                assert!(v.iter().zip(&e).all(|(a, b)| a >> 24 == b >> 24));
                assert_ne!(v[size / 2], e[size / 2]);
            }
        }
    }
}
