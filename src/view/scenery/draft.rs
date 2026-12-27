use super::*;

#[derive(PartialEq, Eq, Clone, Copy)]
struct Geometry {
    style: u32,
    night: bool,
    dpi: i32,
}

struct Draft {
    key: Geometry,
    width: usize,
    height: usize,
    art: Vec<u32>,
    pixels: Vec<u32>,
    last: Option<(i32, f32)>,
}

thread_local! {
    static DRAFT: RefCell<Option<Draft>> = const { RefCell::new(None) };
}

pub(crate) fn discard() {
    DRAFT.with_borrow_mut(|slot| *slot = None);
}

impl Draft {
    fn new(key: Geometry) -> Self {
        let width = (px(578) - px(22)) as usize;
        let height = (px(366) - px(166)) as usize;
        let inside = height as i32 - 2 * px(1);
        let mut art = Art {
            scale: inside as f32 / 120.,
            width,
            top: 0,
            bottom: inside,
            pixels: vec![bgr(surface(WHITE)); width * height],
            changes: vec![0.; width + 2],
        };
        art.landscape(key.style, key.night, true);
        // Use the landscape allocation for the fully opaque, framed picture.
        // Keep a second image only while text or a fade covers the landscape.
        let stroke = px(1) as usize;
        let edge = bgr(ink(TEAL));
        let mut pixels = art.pixels;
        pixels.copy_within(..width * inside as usize, stroke * width);
        pixels[..stroke * width].fill(edge);
        pixels[(height - stroke) * width..].fill(edge);
        for line in pixels.chunks_exact_mut(width) {
            line[..stroke].fill(edge);
            line[width - stroke..].fill(edge);
        }
        let mut draft = Self {
            key,
            width,
            height,
            pixels,
            art: Vec::new(),
            last: Some((0, 1.)),
        };
        draft.corners(None);
        draft
    }

    // Fade between two finished corners so that the border never fades.
    fn corners(&mut self, fade: Option<(i32, f32)>) {
        let (w, h) = (self.width, self.height);
        let stroke = px(1) as usize;
        let radius = px(EDITOR_RADIUS) as usize;
        let edge = bgr(ink(TEAL));
        let outside = bgr(surface(BG));
        let sky = bgr(surface(WHITE));
        for y in 0..radius {
            let dy = (radius - y) as f32 - 0.5;
            for x in 0..radius {
                let dx = (radius - x) as f32 - 0.5;
                let coverage = radius as f32 + 0.5 - (dx * dx + dy * dy).sqrt();
                let border = blend(outside, edge, coverage);
                let inner = coverage - stroke as f32;
                for row in [y, h - 1 - y] {
                    for col in [x, w - 1 - x] {
                        let i = row * w + col;
                        self.pixels[i] = if let Some((guard, opacity)) = fade {
                            let a = self.row_opacity(row, guard, opacity);
                            blend(blend(border, sky, inner), self.art[i], a)
                        } else {
                            blend(border, self.pixels[i], inner)
                        };
                    }
                }
            }
        }
    }

    fn row_opacity(&self, y: usize, guard: i32, opacity: f32) -> f32 {
        if guard == 0 {
            return opacity;
        }
        let ramp = (self.height - 2 * px(1) as usize) as f32 * 34. / 120.;
        let t = ((y as i32 - guard) as f32 / ramp).clamp(0., 1.);
        opacity * t * t * (3. - 2. * t)
    }

    fn compose(&mut self, guard: i32, opacity: f32) {
        let next = Some((guard, opacity));
        if self.last == next {
            return;
        }
        if guard == 0 && opacity == 1. {
            self.pixels = std::mem::take(&mut self.art);
        } else {
            if self.art.is_empty() {
                self.art = self.pixels.clone();
            }
            let w = self.width;
            let stroke = px(1) as usize;
            let sky = bgr(surface(WHITE));
            for y in stroke..self.height - stroke {
                let a = self.row_opacity(y, guard, opacity);
                let range = y * w + stroke..(y + 1) * w - stroke;
                let dst = &mut self.pixels[range.clone()];
                if a == 0. {
                    dst.fill(sky);
                } else {
                    for (pixel, &c) in dst.iter_mut().zip(&self.art[range]) {
                        *pixel = blend(sky, c, a);
                    }
                }
            }
            self.corners(next);
        }
        self.last = next;
    }
    unsafe fn present(&self, dc: HDC, field: bool, clear: i32) {
        let (w, h) = (self.width as i32, self.height as i32);
        if !field {
            blit(dc, px(22), px(166), w, h, &self.pixels);
            return;
        }
        // Copy just the unoccupied EDIT rectangle, never the border, caret
        // or typed lines. Both source and destination use top-down pixels.
        let width = px(504);
        let height = px(162) - clear;
        if height <= 0 {
            return;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as _,
                biWidth: w,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let first = (px(185) - px(166) + clear) as usize * self.width;
        StretchDIBits(
            dc,
            0,
            clear,
            width,
            height,
            px(40) - px(22),
            0,
            width,
            height,
            self.pixels[first..].as_ptr().cast(),
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

unsafe fn draw(dc: HDC, field: bool) {
    if !illustrated() {
        return;
    }
    let (empty, opacity) = fade::visibility();
    let clear = if empty {
        0
    } else {
        scrollbar::draft_clearance()
    };
    let guard = if empty { 0 } else { px(185) - px(166) + clear };
    let rect = if field {
        RECT {
            left: 0,
            top: clear,
            right: px(504),
            bottom: px(162),
        }
    } else {
        area(22, 166, 556, 200)
    };
    if rect.top >= rect.bottom || RectVisible(dc, &rect) == 0 {
        return;
    }
    let key = Geometry {
        style: season::effective(assist::FLAGS.get()),
        night: dark(),
        dpi: window_layout::dpi(),
    };
    DRAFT.with_borrow_mut(|slot| {
        if slot.as_ref().is_some_and(|d| d.key != key) {
            *slot = None;
        }
        let d = slot.get_or_insert_with(|| Draft::new(key));
        d.compose(guard, opacity);
        d.present(dc, field, clear);
    });
}

pub(in crate::view) unsafe fn paint_frame(dc: HDC) {
    draw(dc, false);
}
pub unsafe fn paint_edit(dc: HDC) {
    draw(dc, true);
}

#[test]
fn frame_edges_and_edit_crop_stay_aligned() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let fields = [
            "",
            "Oijoji",
            "Tiếng Việt\r\nDòng thứ hai",
            "Gõ",
            "",
            "abc",
            "",
        ];
        crate::tests::bitmap(px(600), px(390), "target/draft-edges.bmp", |dc| {
            for &style in &settings::STYLES[1..] {
                for mode in [0, telex::smart::DARK] {
                    assist::FLAGS.set(style | mode);
                    for s in fields {
                        SetWindowTextW(edit, wide(s).as_ptr());
                        paint_frame(dc);
                        let (x, y) = (px(40), px(185));
                        let save = SaveDC(dc);
                        OffsetViewportOrgEx(dc, x, y, null_mut());
                        let clear = if s.is_empty() {
                            0
                        } else {
                            scrollbar::draft_clearance()
                        };
                        let r = RECT {
                            left: 0,
                            top: 0,
                            right: px(504),
                            bottom: px(162),
                        };
                        SetDCBrushColor(dc, 0xff00ff);
                        FillRect(dc, &r, GetStockObject(DC_BRUSH));
                        paint_edit(dc);
                        RestoreDC(dc, save);
                        if clear > 0 {
                            assert_eq!(GetPixel(dc, x + 1, y + clear - 1), 0xff00ff);
                        }
                        DRAFT.with_borrow(|cache| {
                            let d = cache.as_ref().unwrap();
                            let edge = bgr(ink(TEAL));
                            // Include every straight-edge pixel in every rendered state.
                            for line in d
                                .pixels
                                .chunks_exact(d.width)
                                .skip(px(15) as usize)
                                .take(d.height - 2 * px(15) as usize)
                            {
                                assert_eq!(line[0], edge);
                                assert_eq!(line[d.width - 1], edge);
                            }
                            for i in px(15) as usize..d.width - px(15) as usize {
                                assert_eq!(d.pixels[i], edge);
                                assert_eq!(d.pixels[(d.height - 1) * d.width + i], edge);
                            }
                            for yy in (clear..r.bottom).step_by(11) {
                                for xx in [0, r.right / 2, r.right - 1] {
                                    let offset = (y + yy - px(166)) as usize * d.width
                                        + (x + xx - px(22)) as usize;
                                    assert_eq!(
                                        GetPixel(dc, x + xx, y + yy),
                                        bgr(d.pixels[offset]),
                                        "crop {xx} {yy} style {style} {s}"
                                    );
                                }
                                for col in [px(22), px(578) - 1] {
                                    assert_eq!(GetPixel(dc, col, y + yy), ink(TEAL));
                                }
                            }
                        });
                    }
                }
            }
        });
        command(h, OPTIONS);
        assert!(DRAFT.with_borrow(Option::is_none));
        DestroyWindow(h);
    }
}

#[test]
fn every_fade_step_preserves_the_entire_outline() {
    let saved = assist::FLAGS.get();
    for &style in &settings::STYLES[1..] {
        for night in [false, true] {
            assist::FLAGS.set(style | if night { telex::smart::DARK } else { 0 });
            let mut d = Draft::new(Geometry {
                style,
                night,
                dpi: window_layout::dpi(),
            });
            assert_eq!(d.art.capacity(), 0);
            let original = d.pixels.clone();
            let (w, h) = (d.width, d.height);
            let border = px(1) as usize;
            let straight = px(EDITOR_RADIUS) as usize;
            let edge = bgr(ink(TEAL));
            for i in 0..=24 {
                d.compose(
                    if i % 3 == 0 { 0 } else { px(51) },
                    0.65 + 0.35 * (i as f32 / 24.),
                );
                for line in d.pixels.chunks_exact(w).take(h - straight).skip(straight) {
                    assert!(line[..border]
                        .iter()
                        .chain(&line[w - border..])
                        .all(|&v| v == edge));
                }
                for y in (0..border).chain(h - border..h) {
                    assert!(d.pixels[y * w + straight..(y + 1) * w - straight]
                        .iter()
                        .all(|&v| v == edge));
                }
            }
            d.compose(0, 1.);
            assert_eq!(d.art.capacity(), 0);
            assert_eq!(d.pixels, original);
        }
    }
    assist::FLAGS.set(saved);
}
