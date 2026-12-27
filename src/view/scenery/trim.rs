//! Static accents. Reuse the draft scan converter and a short scratch strip.
//! No persistent surfaces or timers. A clipped repaint skips unrelated art.
use super::*;

// Reuse one short raster strip between repaints, including flags and seasonal
// icons. Always reset the coverage accumulator before drawing the next strip.
#[derive(Default)]
struct Strip {
    pixels: Vec<u32>,
    changes: Vec<f32>,
}
thread_local! {
    static STRIP: Cell<Strip> = Cell::new(Strip::default());
}
pub(crate) fn discard_strips() {
    STRIP.set(Strip::default());
}
unsafe fn bands(dc: HDC, r: RECT, base: u32, scale: f32, mut draw: impl FnMut(&mut Art)) {
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    if width <= 0 || height <= 0 || RectVisible(dc, &r) == 0 {
        return;
    }
    let mut clip = RECT::default();
    if GetClipBox(dc, &mut clip) <= NULLREGION {
        return;
    }
    let start = (clip.top - r.top).max(0);
    let end = (clip.bottom - r.top).min(height);
    let mut strip = STRIP.take();
    strip.pixels.resize(width as usize * 12, 0);
    strip.changes.resize(width as usize + 2, 0.);
    strip.changes.fill(0.);
    let mut art = Art {
        width: width as usize,
        scale,
        top: 0,
        bottom: 0,
        pixels: strip.pixels,
        changes: strip.changes,
    };
    for top in (start..end).step_by(12) {
        art.top = top;
        art.bottom = (top + 12).min(end);
        let n = (art.bottom - top) as usize * art.width;
        art.pixels[..n].fill(base);
        draw(&mut art);
        blit(
            dc,
            r.left,
            r.top + top,
            width,
            art.bottom - top,
            &art.pixels[..n],
        );
    }
    STRIP.set(Strip {
        pixels: art.pixels,
        changes: art.changes,
    });
}

pub(crate) unsafe fn banner(dc: HDC, r: RECT, background: u32) {
    draw_banner(dc, r, background, background);
}

// Keep the logo on a uniform patch, then taper the highlight into the sky.
pub(crate) unsafe fn menu_header(
    dc: HDC,
    r: RECT,
    offset: i32,
    base: u32,
    highlight: u32,
    art: bool,
) {
    let width = if art { offset } else { r.right - r.left };
    if width <= 0 || r.bottom <= r.top {
        return;
    }
    let edge = if art {
        blend(highlight, base, 0.35)
    } else {
        base
    };
    if highlight != base {
        let row: Vec<_> = (0..width)
            .map(|x| {
                let t = ((x as f32 - offset as f32 * 0.5) / (width as f32 - offset as f32 * 0.5))
                    .clamp(0., 1.);
                blend(bgr(highlight), bgr(edge), t * t * (3. - 2. * t))
            })
            .collect();
        blit(
            dc,
            r.left,
            r.top,
            width,
            r.bottom - r.top,
            &row.repeat((r.bottom - r.top) as usize),
        );
    }
    if art {
        draw_banner(
            dc,
            RECT {
                left: r.left + offset,
                ..r
            },
            base,
            edge,
        );
    }
}

unsafe fn draw_banner(dc: HDC, r: RECT, background: u32, edge: u32) {
    if !illustrated() || RectVisible(dc, &r) == 0 {
        return;
    }
    let h = r.bottom - r.top;
    let w = r.right - r.left;
    if w <= 0 || h <= 0 {
        return;
    }
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let bg = bgr(background);
    // Only fade into the text at the left. The sky, right edge and ground
    // meet the bounds of the header, including the menu's native padding.
    // A broad, slightly curved transition keeps the distant sky visible
    // before the darker foreground. Leave the narrower menu's centre clear.
    let span = 0.52;
    bands(dc, r, bg, h as f32 / 120., |art| {
        art.landscape(style, night, false);
        let len = (art.bottom - art.top) as usize * art.width;
        for (i, row) in art.pixels[..len].chunks_exact_mut(art.width).enumerate() {
            let y = (art.top as f32 + i as f32 + 0.5) / h as f32;
            // Soften the sky behind the hide glyph without drawing a button edge.
            if w > 4 * h && y < 0.5 {
                let scale = h as f32 / 76.;
                let dy = y * 76. - 17.;
                for (x, pixel) in row
                    .iter_mut()
                    .rev()
                    .take((40. * scale).ceil() as usize)
                    .enumerate()
                {
                    let dx = (x as f32 + 0.5) / scale - 20.;
                    let t = (1. - dx.hypot(dy) / 20.).max(0.);
                    *pixel = blend(*pixel, bg, 0.62 * t * t * (3. - 2. * t));
                }
            }
            let fade = w as f32 * (span + 0.13 * y * y * (3. - 2. * y));
            for (x, pixel) in row[..fade.ceil() as usize].iter_mut().enumerate() {
                let t = x as f32 / fade;
                let opacity = t * t * t * (10. + t * (6. * t - 15.));
                let sky = if edge == background {
                    bg
                } else {
                    blend(bgr(edge), bg, t * t * (3. - 2. * t))
                };
                *pixel = blend(sky, *pixel, opacity);
            }
        }
    });
}

pub(in crate::view) unsafe fn ornament(dc: HDC, r: RECT, sidebar: bool) {
    let Some(p) = palette() else { return };
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let scale = (r.right - r.left) as f32 / if sidebar { 184. } else { 100. };
    bands(dc, r, bgr(p.bg), scale, |art| {
        art.ornament(style, night, sidebar);
        if !sidebar {
            // Composite the two small motifs as groups, so intersecting strokes
            // stay at the same 65% opacity as the rest of each ornament.
            let left = art.width * 39 / 100;
            let right = art.width * 65 / 100;
            let count = (art.bottom - art.top) as usize * art.width;
            for row in art.pixels[..count].chunks_exact_mut(art.width) {
                let (first, rest) = row.split_at_mut(left);
                for pixel in first.iter_mut().chain(&mut rest[right - left..]) {
                    *pixel = blend(bgr(p.bg), *pixel, 0.65);
                }
            }
        }
    });
}

pub(crate) unsafe fn season_icon(dc: HDC, r: RECT, style: u32, bg: u32) {
    let night = dark();
    if style == settings::AUTO_SEASON || colors(style, night).is_some() {
        bands(dc, r, bgr(bg), (r.right - r.left) as f32 / 24., |a| {
            a.emblem(
                style,
                night,
                12.,
                match style {
                    settings::MOON => 8.5,
                    settings::SEA => 13.,
                    _ => 12.,
                },
                match style {
                    settings::SEA | settings::MOON => 0.59,
                    // Four square petals fill more of the tile than the other silhouettes.
                    settings::AUTO_SEASON => 0.64,
                    settings::AUTUMN => 0.63,
                    _ => 0.74,
                },
                0.,
            )
        });
    }
}

fn round_corners(a: &mut Art, height: i32, radius: i32, bg: u32) {
    let width = a.width as i32;
    for y in a.top..a.bottom {
        let dy = radius - y.min(height - 1 - y);
        if dy <= 0 {
            continue;
        }
        for x in 0..radius {
            let d = ((radius as f32 - x as f32 - 0.5).powi(2) + (dy as f32 - 0.5).powi(2)).sqrt();
            for col in [x, width - 1 - x] {
                let k = (y - a.top) as usize * a.width + col as usize;
                a.pixels[k] = blend(bg, a.pixels[k], radius as f32 + 0.5 - d);
            }
        }
    }
}

// Keep the language picker independent of the active Vietnamese input mode.
// Both the button and popup render the same design at their own native DPI.
pub(crate) unsafe fn language_flag(dc: HDC, cx: i32, cy: i32, dpi: i32, english: bool, bg: u32) {
    let scaled = |n: i32| (n * dpi + 48) / 96;
    let (w, h) = (scaled(18), scaled(13));
    let left = cx - w / 2;
    let top = cy - h / 2;
    let rect = RECT {
        left,
        top,
        right: left + w,
        bottom: top + h,
    };
    let base = if english { 0x012169 } else { 0xda251d };
    bands(dc, rect, base, 1., |a| {
        let (width, height) = (w as f32, h as f32);
        let (x, y) = (width / 2., height / 2.);
        if english {
            let red = 0xc8102e;
            let white = 0xffffff;
            // Opposite quadrants of the diagonal cross have offset red stripes.
            for sx in [-1., 1.] {
                for sy in [-1., 1.] {
                    let end = x + sx * x;
                    let tip = y + sy * y;
                    let mut stripe = |color, from: f32, to: f32| {
                        a.fill_alpha(
                            color,
                            &[
                                (x, y + from),
                                (end, tip + from),
                                (end, tip + to),
                                (x, y + to),
                            ],
                            1.,
                        );
                    };
                    stripe(white, -height * 0.12, height * 0.12);
                    stripe(red, 0., -sx * height * 0.08);
                }
            }
            for (color, half) in [(white, height / 6.), (red, height / 10.)] {
                a.fill_alpha(
                    color,
                    &[
                        (0., y - half),
                        (width, y - half),
                        (width, y + half),
                        (0., y + half),
                    ],
                    1.,
                );
                a.fill_alpha(
                    color,
                    &[
                        (x - half, 0.),
                        (x + half, 0.),
                        (x + half, height),
                        (x - half, height),
                    ],
                    1.,
                );
            }
        } else {
            let star: [(f32, f32); 10] = std::array::from_fn(|i| {
                let angle = i as f32 * std::f32::consts::PI / 5.;
                let radius = height * if i % 2 == 0 { 0.305 } else { 0.1165 };
                (x + angle.sin() * radius, y - angle.cos() * radius)
            });
            a.fill_alpha(0xffff00, &star, 1.);
        }
        round_corners(a, h, scaled(3), bgr(bg));
    });
}

pub(in crate::view) unsafe fn preview(dc: HDC, r: RECT) {
    let Some(p) = palette() else { return };
    if RectVisible(dc, &r) == 0 {
        return;
    }
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let radius = px(11).min(width / 2).min(height / 2);
    // Render directly into the actual pixel width. Rounding up a larger
    // offscreen canvas previously left a partly covered last column.
    bands(dc, r, bgr(p.bg), height as f32 / 120., |a| {
        a.landscape(style, night, false);
        round_corners(a, height, radius, bgr(p.bg));
    });
}

#[test]
fn language_flags_follow_dpi_and_keep_the_rounded_background() {
    unsafe {
        crate::tests::bitmap(320, 100, "target/language-flags.bmp", |dc| {
            for (i, dpi) in [96, 120, 144, 168, 192].into_iter().enumerate() {
                let cx = i as i32 * 64 + 32;
                let scaled = |n: i32| (n * dpi + 48) / 96;
                for (cy, english, bg) in [(25, false, 0xf7f7f7), (75, true, 0x29231a)] {
                    let r = RECT {
                        left: cx - 32,
                        right: cx + 32,
                        top: cy - 25,
                        bottom: cy + 25,
                    };
                    SetDCBrushColor(dc, bg);
                    FillRect(dc, &r, GetStockObject(DC_BRUSH));
                    language_flag(dc, cx, cy, dpi, english, bg);
                    assert_eq!(
                        GetPixel(dc, cx, cy),
                        bgr(if english { 0xc8102e } else { 0xffff00 })
                    );
                    let (left, top) = (cx - scaled(18) / 2, cy - scaled(13) / 2);
                    assert_eq!(GetPixel(dc, left, top), bg);
                    assert_ne!(GetPixel(dc, left, cy), bg);
                    assert_eq!(GetPixel(dc, left - 1, cy), bg);
                }
            }
        });
    }
}

#[test]
fn automatic_season_has_four_distinct_petals() {
    let saved = assist::FLAGS.get();
    unsafe {
        crate::tests::bitmap(48, 24, "target/auto-season.bmp", |dc| {
            for (left, mode) in [(0, 0), (24, telex::smart::DARK)] {
                assist::FLAGS.set(settings::BLOSSOM | mode);
                let bg = surface(WHITE);
                let r = RECT {
                    left,
                    top: 0,
                    right: left + 24,
                    bottom: 24,
                };
                season_icon(dc, r, settings::AUTO_SEASON, bg);
                assert_eq!(GetPixel(dc, left, 0), bg);
                for y in 0..24 {
                    assert_eq!(GetPixel(dc, left + 3, y), bg);
                    assert_eq!(GetPixel(dc, left + 20, y), bg);
                }
                let mut colors =
                    [(5, 7), (16, 5), (18, 16), (7, 18)].map(|(x, y)| GetPixel(dc, left + x, y));
                assert!(!colors.contains(&bg));
                colors.sort_unstable();
                assert!(colors.windows(2).all(|pair| pair[0] != pair[1]));
            }
        });
    }
    assist::FLAGS.set(saved);
}
