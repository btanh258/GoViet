//! The tray and title bar share a small HICON. Only generated icons are
//! owned by the app. The default V and the fallback icons are shared.
use super::*;

thread_local! {
    static OWNED: Cell<[HICON; 2]> = const { Cell::new([null_mut(); 2]) };
}

// Extra hues for E and the small corner mark. Index by the actual palette
// so previews and the notification area agree even during a theme change.
fn palette_index(p: &view::Palette) -> usize {
    let night = (p.bg & 255) < 128;
    settings::STYLES[1..]
        .iter()
        .position(|&s| view::colors(s, night).is_some_and(|other| std::ptr::eq(other, p)))
        .unwrap_or(0)
}
fn accents(p: &view::Palette) -> (u32, u32) {
    let night = (p.bg & 255) < 128;
    let index = palette_index(p);
    let (day, evening, mark) = [
        (0x11655a, 0x78e6d6, 0xffcd43),
        (0x385690, 0x75d4ed, 0xff93d0),
        (0xb14f32, 0xffb092, 0xffc747),
        (0x006570, 0x7fe2e1, 0xf88818),
        (0xb14721, 0xffd275, 0xff9534),
        (0xa92e4c, 0xffab9e, 0xf95251),
    ][index];
    (if night { evening } else { day }, mark)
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
        accents(p).0,
        if rgb(p.bg) >> 16 < 128 {
            0x171828
        } else {
            0xffffff
        },
    )
}

// The same 64-unit, round-ended strokes as tools/icon. Evaluate the edge
// coverage at the requested system size so small icons stay crisp.
fn render(p: Option<&view::Palette>, viet: bool, size: i32, pixels: &mut [u32]) {
    let (bg, fg) = colors(p, viet);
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
            4.7 * s + 0.5 - stroke(15., 16., 32., 49.).min(stroke(32., 49., 49., 16.))
        } else {
            4.4 * s + 0.5
                - stroke(19., 16., 19., 48.)
                    .min(stroke(19., 16., 45., 16.))
                    .min(stroke(19., 32., 41., 32.))
                    .min(stroke(19., 48., 45., 48.))
        };
        *pixel = (((alpha * 255. + 0.5) as u32) << 24) | view::blend(bg, fg, coverage);
    }
    if let Some(p) = p {
        if size > 22 {
            view::badge_mark(
                pixels,
                size as usize,
                settings::STYLES[1 + palette_index(p)],
                p.bg & 255 < 128,
            );
            return;
        }
        let mark = accents(p).1;
        for j in (45. * s) as usize..size as usize {
            for i in (45. * s) as usize..size as usize {
                let dx = (i as f32 + 0.5 - 53. * s).abs();
                let dy = (j as f32 + 0.5 - 52. * s).abs();
                let distance = (dx * dx + dy * dy).sqrt() - 5. * s;
                let pixel = &mut pixels[j * size as usize + i];
                *pixel = (*pixel & 0xff000000) | view::blend(*pixel, mark, 0.5 - distance);
            }
        }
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
    let mut pixels = vec![0; (size * size) as usize];
    render(p, VIET.get(), size, &mut pixels);
    let surface = background.swap_bytes() >> 8;
    for c in &mut pixels {
        *c = view::blend(surface, *c, (*c >> 24) as f32 / 255.);
    }
    view::blit(dc, x, y, size, size, &pixels);
}

unsafe fn native(p: Option<&view::Palette>, viet: bool, size: i32) -> HICON {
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
    render(p, viet, size, pixels);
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
    for (slot, (index, metric)) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)]
        .into_iter()
        .enumerate()
    {
        let size = GetSystemMetrics(metric);
        let custom = view::palette().map_or(null_mut(), |p| native(Some(p), VIET.get(), size));
        let icon = if custom.is_null() {
            LoadImageW(
                GetModuleHandleW(null()),
                icon_id() as _,
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            )
        } else {
            custom
        };
        if !icon.is_null() {
            SendMessageW(h, WM_SETICON, index as usize, icon as isize);
            let old = std::mem::replace(&mut owned[slot], custom);
            if !old.is_null() {
                DestroyIcon(old);
            }
        }
    }
    OWNED.set(owned);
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
                            let icon = native(Some(p), viet, size);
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
                render(p, true, size as i32, &mut v);
                render(p, false, size as i32, &mut e);
                assert!(v.iter().zip(&e).all(|(a, b)| a >> 24 == b >> 24));
                assert_ne!(v[size / 2], e[size / 2]);
            }
        }
    }
}
