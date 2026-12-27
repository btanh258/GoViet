//! Paint only the empty part of the draft in small antialiased bands.
//! The frame and native EDIT share the same coordinates and no bitmap cache.
use super::*;
pub(crate) mod fade;
mod seasons;
mod trim;
pub(crate) use trim::{banner, menu_header, season_icon};
pub(super) use trim::{ornament, preview};

// Paint only the corner of large badges, preserving the system icon's alpha.
pub(crate) fn badge_mark(pixels: &mut [u32], size: usize, style: u32, night: bool) {
    let start = size * 26 / 40;
    let width = size - start;
    let mut art = Art {
        width,
        scale: size as f32 / 40.,
        top: 0,
        bottom: width as i32,
        pixels: Vec::with_capacity(width * width),
        changes: vec![0.; width + 2],
    };
    for row in pixels.chunks_exact(size).skip(start) {
        art.pixels.extend_from_slice(&row[start..]);
    }
    let offset = start as f32 / art.scale;
    art.emblem(style, night, 33. - offset, 32. - offset, 0.36, 0.);
    for (row, src) in pixels
        .chunks_exact_mut(size)
        .skip(start)
        .zip(art.pixels.chunks_exact(width))
    {
        for (dst, &rgb) in row[start..].iter_mut().zip(src) {
            *dst = (*dst & 0xff000000) | (rgb & 0xffffff);
        }
    }
}

pub fn illustrated() -> bool {
    palette().is_some()
}

pub(super) unsafe fn paint_frame(dc: HDC) {
    if fade::draft_visible() {
        paint(dc, 0, 0, null_mut());
    }
}
pub unsafe fn paint_edit(dc: HDC) {
    if !fade::draft_visible() {
        return;
    }
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    let clear = if fade::visibility().0 {
        0
    } else {
        scrollbar::draft_clearance()
    };
    IntersectClipRect(dc, 0, clear, px(504), px(162));
    paint(dc, px(40), px(185), null_mut());
    RestoreDC(dc, saved);
}

unsafe fn paint(dc: HDC, x: i32, y: i32, mirror: HDC) {
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    let (empty, opacity) = fade::visibility();
    let origin = px(166) + px(1);
    let guard = if empty {
        0
    } else {
        px(185) - origin + scrollbar::draft_clearance()
    };
    OffsetViewportOrgEx(dc, px(22) - x, origin - y, null_mut());
    // Match the editor frame exactly, even when fractional DPI makes
    // rounding the absolute edges different from rounding their distance.
    let stroke = px(1);
    let width = px(578) - px(22);
    let height = px(366) - origin - stroke;
    if IntersectClipRect(dc, stroke, 0, width - stroke, height) > NULLREGION {
        let mut clip = RECT::default();
        if GetClipBox(dc, &mut clip) > NULLREGION {
            let style = season::effective(assist::FLAGS.get());
            let night = dark();
            let mut art = Art {
                scale: height as f32 / 120.,
                width: width as usize,
                top: 0,
                bottom: 0,
                pixels: vec![0; width as usize * 12],
                changes: vec![0.; width as usize + 2],
            };
            // Only the visible bands are rasterized. The editor and its parent
            // can paint independently and always get the same edge pixels.
            let sky = bgr(surface(WHITE));
            for top in (clip.top.max(0)..height.min(clip.bottom)).step_by(12) {
                let bottom = (top + 12).min(height).min(clip.bottom);
                let n = ((bottom - top) * width) as usize;
                art.top = top;
                art.bottom = bottom;
                art.pixels[..n].fill(sky);
                art.landscape(style, night, true);
                if opacity < 1. || !empty {
                    for row in top..bottom {
                        let u = if empty {
                            1.
                        } else {
                            ((row - guard) as f32 / (art.scale * 34.)).clamp(0., 1.)
                        };
                        let alpha = opacity * u * u * (3. - 2. * u);
                        let start = (row - top) as usize * art.width;
                        for pixel in &mut art.pixels[start..start + art.width] {
                            *pixel = blend(sky, *pixel, alpha);
                        }
                    }
                }
                // Blend all four corners against the editor frame.
                let radius = px(EDITOR_RADIUS);
                let center = radius - stroke;
                if top < center || bottom > height - center {
                    let edge = bgr(ink(TEAL));
                    let outside = bgr(surface(BG));
                    for y in top..bottom {
                        let dy = center as f32 - y.min(height - y - 1) as f32 - 0.5;
                        if dy <= 0. {
                            continue;
                        }
                        for x in stroke..radius {
                            let dx = (radius - x) as f32 - 0.5;
                            let cov = radius as f32 + 0.5 - (dx * dx + dy * dy).sqrt();
                            let border = blend(outside, edge, cov);
                            for col in [x, width - 1 - x] {
                                let i = ((y - top) * width + col) as usize;
                                art.pixels[i] = blend(border, art.pixels[i], cov - stroke as f32);
                            }
                        }
                    }
                }
                blit(dc, 0, top, width, bottom - top, &art.pixels[..n]);
                if !mirror.is_null() && bottom > guard {
                    let start = top.max(guard);
                    let offset = (start - top) as usize * art.width;
                    blit(
                        mirror,
                        px(22) - px(40),
                        start + origin - px(185),
                        width,
                        bottom - start,
                        &art.pixels[offset..n],
                    );
                }
            }
        }
    }
    RestoreDC(dc, saved);
}
struct Art {
    scale: f32,
    width: usize,
    top: i32,
    bottom: i32,
    pixels: Vec<u32>,
    changes: Vec<f32>,
}
impl Art {
    // Integrate horizontal coverage exactly at eight heights per pixel.
    // Accumulate signed edge deltas rather than allocating a large supersampled bitmap.
    fn fill_alpha(&mut self, color: u32, points: &[(f32, f32)], opacity: f32) {
        let s = self.scale;
        let mut lo = self.bottom;
        let mut hi = self.top;
        for &(_, y) in points {
            lo = lo.min((y * s).floor() as i32);
            hi = hi.max((y * s).ceil() as i32);
        }
        for row in lo.max(self.top)..hi.min(self.bottom) {
            let mut start = self.width;
            let mut end = 0;
            let mut last = points[points.len() - 1];
            for &next in points {
                let ((ax, ay), (bx, by)) = (last, next);
                last = next;
                let y0 = ay * s - row as f32;
                let y1 = by * s - row as f32;
                if y0 == y1 || y0.min(y1) >= 1. || y0.max(y1) <= 0. {
                    continue;
                }
                let delta = if y1 > y0 { 0.125 } else { -0.125 };
                let slope = (bx - ax) / (by - ay);
                for step in 0..8 {
                    let y = (step as f32 + 0.5) * 0.125;
                    if y < y0.min(y1) || y >= y0.max(y1) {
                        continue;
                    }
                    let x = (ax * s + (y - y0) * slope).clamp(0., self.width as f32);
                    let i = x as usize;
                    let sub = x - i as f32;
                    self.changes[i] += delta * (1. - sub);
                    self.changes[i + 1] += delta * sub;
                    start = start.min(i);
                    end = end.max(i + 2);
                }
            }
            if end == 0 {
                continue;
            }
            let mut cover = 0_f32;
            let offset = (row - self.top) as usize * self.width;
            for x in start..end.min(self.width) {
                cover += self.changes[x];
                let p = &mut self.pixels[offset + x];
                if cover.abs() > 0.9999 && opacity == 1. {
                    *p = color;
                } else {
                    *p = blend(*p, color, cover.abs() * opacity);
                }
            }
            self.changes[start..end].fill(0.);
        }
    }

    fn ellipse_at(&mut self, x: f32, y: f32, w: f32, h: f32, shade: impl Fn(f32, u32) -> u32) {
        let s = self.scale;
        let (cx, cy, rx, ry) = (x * s, y * s, w * s, h * s);
        let left = ((cx - rx - 1.) as usize).min(self.width);
        let right = ((cx + rx + 1.).ceil() as usize).min(self.width);
        for j in self.top.max((cy - ry - 1.) as i32)..self.bottom.min((cy + ry + 1.).ceil() as i32)
        {
            let v = (j as f32 + 0.5 - cy) / ry;
            for i in left..right {
                let u = (i as f32 + 0.5 - cx) / rx;
                let t = (u * u + v * v).sqrt();
                if t > 1. + 0.5 / rx.min(ry) {
                    continue;
                }
                let coverage = (1. - t) * rx.min(ry) + 0.5;
                let p = &mut self.pixels[(j - self.top) as usize * self.width + i];
                *p = blend(*p, shade(t, *p), coverage);
            }
        }
    }
}

#[test]
fn smooth_edges_and_seamless_partial_repaints() {
    for scale in [1., 1.25, 1.5, 2.] {
        let width = (556. * scale) as usize;
        let height = (120. * scale) as i32;
        for (w, h) in [(333, 103), (460, 76), (194, 67), (219, 67), (556, 198)] {
            let width = (w as f32 * scale).round() as usize;
            let height = (h as f32 * scale).round() as i32;
            let render = |style: u32, night: bool, top: i32, bottom: i32| {
                let mut art = Art {
                    scale: height as f32 / 120.,
                    width,
                    top,
                    bottom,
                    pixels: vec![0x163630; width * (bottom - top) as usize],
                    changes: vec![0.; width + 2],
                };
                art.landscape(style, night, w == 556);
                art.pixels
            };
            for &style in &settings::STYLES[1..] {
                for night in [true, false] {
                    let full = render(style, night, 0, height);
                    if w == 460 {
                        // In the left third only the gently sloping hills cross
                        // the gradient. No vertical step should span several rows.
                        for x in 1..width / 3 {
                            let mut run = 0;
                            for row in full.chunks_exact(width) {
                                let jump = [0, 8, 16].into_iter().any(|s| {
                                    ((row[x] >> s) & 255u32).abs_diff((row[x - 1] >> s) & 255) > 12
                                });
                                run = if jump { run + 1 } else { 0 };
                                assert!(run < 6, "vertical edge in style {style} at x={x}");
                            }
                        }
                    }
                    // The snow and sand should cover the last pixel completely,
                    // including the 333 × 103 settings preview at fractional DPI.
                    let edge = match style {
                        settings::SEA => Some(0xffde9b),
                        settings::NOEL => Some(if night { 0xa4d2df } else { 0xf7ffff }),
                        _ => None,
                    };
                    if let Some(color) = edge {
                        for row in height * 84 / 100..height * 88 / 100 {
                            assert_eq!(
                                full[(row as usize + 1) * width - 1],
                                color,
                                "right edge at {w}x{h}, style {style}, scale {scale}, row {row}"
                            );
                        }
                    }
                    for top in (0..height).step_by(12) {
                        let partial = render(style, night, top, (top + 12).min(height));
                        let start = width * top as usize;
                        assert!(
                            partial == full[start..start + partial.len()],
                            "seam at {w}x{h}, style {style}, night {night}, scale {scale}, row {top}"
                        );
                    }
                    assert!(full.windows(2).any(|p| p[0] != p[1]));
                }
            }
        }
        let mut sample = Art {
            scale,
            width,
            top: 0,
            bottom: height,
            pixels: vec![0; width * height as usize],
            changes: vec![0.; width + 2],
        };
        sample.ellipse_at(312., 51., 21., 21., |_, _| 0xffffff);
        let blended = sample
            .pixels
            .iter()
            .filter(|&&c| c != 0 && c != 0xffffff)
            .count();
        assert!(blended >= (50. * scale) as usize);
    }
}

#[test]
#[ignore = "isolated memory and CPU benchmark"]
fn bench_artwork() {
    #[link(name = "kernel32")]
    extern "system" {
        fn K32GetProcessMemoryInfo(h: HANDLE, p: *mut u64, len: u32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetGuiResources(h: HANDLE, flags: u32) -> u32;
    }
    unsafe {
        let memory = || {
            GdiFlush();
            let h = -1isize as HANDLE;
            let mut m = [0u64; 12];
            m[0] = 96;
            assert_ne!(K32GetProcessMemoryInfo(h, m.as_mut_ptr(), 96), 0);
            (m[10] / 1024, GetGuiResources(h, 0))
        };
        let setup = assist::FLAGS.get();
        TRAY_ONLY.set(true);
        assist::FLAGS.set(settings::TET);
        let h = create();
        let base = memory();
        assist::FLAGS.set(settings::AUTO_SEASON);
        season::sync(h);
        let scheduled = memory();
        let clock = std::time::Instant::now();
        for _ in 0..1000 {
            season::refresh(h);
        }
        let nanos = clock.elapsed().as_nanos() / 1000;
        let end = memory();
        println!(
            "calendar fixed {} auto {} end {} gdi {} {} ns {}",
            base.0, scheduled.0, end.0, base.1, end.1, nanos
        );
        DestroyWindow(h);
        crate::tests::bitmap(px(600), px(390), "target/bench-art.bmp", |dc| {
            let fill = |dc| {
                SetDCBrushColor(dc, 0x303616);
                FillRect(dc, &area(0, 0, 600, 390), GetStockObject(DC_BRUSH));
            };
            fill(dc);
            let pre = memory();
            for style in settings::STYLES.into_iter().skip(1) {
                assist::FLAGS.set(style | telex::smart::DARK);
                for _ in 0..8 {
                    paint_frame(dc);
                }
                let start = memory();
                let mut measures = Vec::with_capacity(200);
                for _ in 0..200 {
                    let now = std::time::Instant::now();
                    paint_frame(dc);
                    GdiFlush();
                    measures.push(now.elapsed().as_micros());
                }
                let end = memory();
                measures.sort_unstable();
                println!(
                    "art {} pre {} warm {} end {} gdi {} {} us {} p95 {}",
                    style, pre.0, start.0, end.0, start.1, end.1, measures[100], measures[190]
                );
            }
        });
        assist::FLAGS.set(setup);
    }
}
