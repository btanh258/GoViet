//! Paint only the empty part of the draft in small antialiased bands.
//! The frame and native EDIT share the same coordinates and no bitmap cache.
use super::*;
mod seasons;

pub fn illustrated() -> bool {
    palette().is_some()
}

pub(super) unsafe fn paint_frame(dc: HDC) {
    if illustrated() && scrollbar::short_draft() {
        paint(dc, 0, 0);
    }
}
pub unsafe fn paint_edit(dc: HDC) {
    if !illustrated() || !scrollbar::short_draft() {
        return;
    }
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    IntersectClipRect(dc, 0, 0, px(504), px(162));
    paint(dc, px(40), px(185));
    RestoreDC(dc, saved);
}

unsafe fn paint(dc: HDC, x: i32, y: i32) {
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    OffsetViewportOrgEx(dc, px(22) - x, px(245) - y, null_mut());
    // Match the editor frame exactly, even when fractional DPI makes
    // rounding the absolute edges different from rounding their distance.
    let stroke = px(1);
    let width = px(578) - px(22);
    let height = px(366) - px(245) - stroke;
    if IntersectClipRect(dc, stroke, 0, width - stroke, height) > NULLREGION {
        let mut clip = RECT::default();
        if GetClipBox(dc, &mut clip) > NULLREGION {
            let style = season::effective(assist::FLAGS.get());
            let night = dark();
            let mut art = Art {
                scale: width as f32 / 556.,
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
                art.season(style, night);
                // Blend both lower corners with the frame and window instead
                // of using a binary GDI region to cut the landscape.
                let radius = px(EDITOR_RADIUS);
                let center = height + stroke - radius;
                if bottom > center {
                    let edge = bgr(ink(TEAL));
                    let outside = bgr(surface(BG));
                    for y in center.max(top)..bottom {
                        for x in stroke..radius {
                            let dx = (radius - x) as f32 - 0.5;
                            let dy = (y - center) as f32 + 0.5;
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
    fn shape(&mut self, color: u32, points: &[(i16, i16)]) {
        let mut vertices = [(0., 0.); 32];
        for (v, &(x, y)) in vertices.iter_mut().zip(points) {
            *v = (x as f32, y as f32);
        }
        self.fill_path(color, &vertices[..points.len()]);
    }

    // Smooth only the long outlines of hills and terraces, leaving the
    // silhouettes of trees, birds and houses sharp.
    fn hill(&mut self, color: u32, points: &[(i16, i16)]) {
        let mut vertices = [(0., 0.); 128];
        let xy = |(x, y): (i16, i16)| (x as f32, y as f32);
        let mut a = xy(points[0]);
        vertices[0] = a;
        let mut n = 1;
        for p in points.windows(3) {
            let (b, c) = (xy(p[1]), xy(p[2]));
            if b.1 >= 120. || b.0 >= 556. {
                vertices[n] = b;
                n += 1;
                a = b;
                continue;
            }
            let end = ((b.0 + c.0) * 0.5, (b.1 + c.1) * 0.5);
            for step in 1..=6 {
                let t = step as f32 / 6.;
                let u = 1. - t;
                vertices[n] = (
                    u * u * a.0 + 2. * u * t * b.0 + t * t * end.0,
                    u * u * a.1 + 2. * u * t * b.1 + t * t * end.1,
                );
                n += 1;
            }
            a = end;
        }
        vertices[n] = xy(points[points.len() - 1]);
        self.fill_path(color, &vertices[..=n]);
    }

    // Integrate horizontal coverage exactly at eight heights per pixel.
    // Accumulate signed edge deltas rather than allocating a large supersampled bitmap.
    fn fill_path(&mut self, color: u32, points: &[(f32, f32)]) {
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
                if cover.abs() > 0.9999 {
                    *p = color;
                } else {
                    *p = blend(*p, color, cover.abs());
                }
            }
            self.changes[start..end].fill(0.);
        }
    }

    fn ellipse(&mut self, x: i32, y: i32, w: i32, h: i32, shade: impl Fn(f32, u32) -> u32) {
        let s = self.scale;
        let (cx, cy, rx, ry) = (x as f32 * s, y as f32 * s, w as f32 * s, h as f32 * s);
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
    fn oval(&mut self, color: u32, x: i32, y: i32, w: i32, h: i32) {
        self.ellipse(x, y, w, h, |_, _| color);
    }
    fn glow(&mut self, color: u32, x: i32, y: i32, r: i32, intensity: f32) {
        self.ellipse(x, y, r, r, |t, bg| {
            blend(bg, color, (1. - t).max(0.).powi(2) * intensity)
        });
    }
    fn rect(&mut self, color: u32, l: i32, t: i32, r: i32, b: i32) {
        self.fill_path(
            color,
            &[
                (l as f32, t as f32),
                (r as f32, t as f32),
                (r as f32, b as f32),
                (l as f32, b as f32),
            ],
        );
    }
    fn stars(&mut self) {
        for (x, y) in [
            (197, 81),
            (263, 66),
            (279, 32),
            (307, 59),
            (332, 18),
            (372, 44),
            (400, 34),
            (417, 9),
            (473, 22),
            (488, 48),
            (495, 13),
            (525, 32),
            (547, 10),
        ] {
            self.oval(0xaacbbc, x, y, 1, 1);
        }
    }
}

#[test]
fn smooth_edges_and_seamless_partial_repaints() {
    for scale in [1., 1.25, 1.5, 2.] {
        let width = (556. * scale) as usize;
        let height = (120. * scale) as i32;
        let render = |style: u32, night: bool, top: i32, bottom: i32| {
            let mut art = Art {
                scale,
                width,
                top,
                bottom,
                pixels: vec![0x163630; width * (bottom - top) as usize],
                changes: vec![0.; width + 2],
            };
            art.season(style, night);
            art.pixels
        };
        for &style in &settings::STYLES[1..] {
            for night in [true, false] {
                let full = render(style, night, 0, height);
                let top = (59. * scale) as i32;
                let partial = render(style, night, top, top + 12);
                let start = width * top as usize;
                assert_eq!(partial, full[start..start + partial.len()]);
                assert!(full.windows(2).any(|p| p[0] != p[1]));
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
        sample.oval(0xffffff, 312, 51, 21, 21);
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
