//! Native windows own all solid pixels. The shadow and fractional corners
//! are composited by a transparent, non-interactive owned window.
use super::*;
use crate::view::blend;

pub unsafe fn custom_frame(hwnd: HWND) {
    use windows_sys::Win32::Graphics::Dwm::*;
    for (attribute, value) in [
        (DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND),
        (DWMWA_NCRENDERING_POLICY, DWMNCRP_DISABLED),
    ] {
        DwmSetWindowAttribute(
            hwnd,
            attribute as u32,
            (&value as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
}

// Signed distance to the same curve used by the click region. Leave every
// solid pixel transparent so the shadow cannot tint the client or the text.
fn shadow(data: &mut [u32], size: SIZE, r: i32, pad: i32) {
    let (w, h) = (size.cx, size.cy);
    let stride = (w + 2 * pad) as usize;
    for y in -pad..h + pad {
        let dy = (r - y.min(h - 1 - y)) as f32 - 0.5;
        for x in -pad..(w + 1) / 2 {
            let dx = (r - x) as f32 - 0.5;
            let distance = if dx > 0. && dy > 0. {
                dx.hypot(dy)
            } else {
                dx.max(dy)
            } - r as f32;
            if distance <= -0.5 {
                break;
            }
            let t = (1. - distance.max(0.) / pad as f32).max(0.);
            let strength = 34. + 8. * ((y as f32 - h as f32 * 0.5) / r as f32).clamp(-1., 1.);
            let alpha = (strength * t * t * (distance + 0.5).min(1.)).round() as u32;
            let start = ((y + pad) as usize) * stride;
            let col = (x + pad) as usize;
            data[start + col] = alpha << 24;
            data[start + stride - 1 - col] = alpha << 24;
        }
    }
}

fn coverage(r: i32, x: i32, y: i32) -> f32 {
    let dx = (r - x) as f32 - 0.5;
    let dy = (r - y) as f32 - 0.5;
    (r as f32 + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.)
}

pub unsafe fn shape(h: HWND, rect: RECT, r: i32) -> bool {
    let RECT {
        left,
        top,
        right,
        bottom,
    } = rect;
    let region = CreateRectRgn(left, top + r, right, bottom - r);
    if region.is_null() {
        return false;
    }
    for y in 0..r {
        let inset = (0..r).find(|&x| coverage(r, x, y) >= 1.).unwrap_or(r);
        for row in [top + y, bottom - 1 - y] {
            let strip = CreateRectRgn(left + inset, row, right - inset, row + 1);
            if strip.is_null() || CombineRgn(region, region, strip, RGN_OR) == 0 {
                DeleteObject(strip);
                DeleteObject(region);
                return false;
            }
            DeleteObject(strip);
        }
    }
    if SetWindowRgn(h, region, 1) == 0 {
        DeleteObject(region);
        return false;
    }
    true
}

#[derive(Clone, Copy)]
pub struct Paint {
    pub bg: u32,
    pub header: Option<u32>,
    pub banner: Option<(i32, i32)>,
}

pub unsafe fn show(owner: HWND, rows: RECT, radius: i32, paint: Paint, tray: bool) -> HWND {
    let size = SIZE {
        cx: rows.right - rows.left,
        cy: rows.bottom - rows.top,
    };
    if size.cx < 4 * radius || size.cy < 4 * radius {
        return null_mut();
    }
    let pad = radius;
    let full = SIZE {
        cx: size.cx + 2 * pad,
        cy: size.cy + 2 * pad,
    };
    let pos = POINT {
        x: rows.left - pad,
        y: rows.top - pad,
    };
    let mut result = null_mut();
    render_padded(size, radius, paint, pad, |dc, blend| {
        let rim = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            null(),
            WS_POPUP,
            pos.x,
            pos.y,
            full.cx,
            full.cy,
            owner,
            null_mut(),
            null_mut(),
            null(),
        );
        if rim.is_null() {
            return;
        }
        custom_frame(rim);
        if UpdateLayeredWindow(
            rim,
            null_mut(),
            &pos,
            &full,
            dc,
            &POINT::default(),
            0,
            &blend,
            ULW_ALPHA,
        ) == 0
            || SetWindowPos(
                rim,
                if tray { HWND_TOPMOST } else { HWND_TOP },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_NOOWNERZORDER,
            ) == 0
        {
            DestroyWindow(rim);
        } else {
            result = rim;
        }
    });
    result
}

// A menu owns its layer. Only update the bitmap on transitions into/out
// of the header, keeping position, z-order and input capture untouched.
#[derive(Clone, Copy)]
pub struct MenuLayer {
    pub hwnd: HWND,
    pub size: SIZE,
    pub radius: i32,
    pub paint: Paint,
}
impl MenuLayer {
    pub unsafe fn recolor(&mut self, header: u32) -> bool {
        if self.paint.header.unwrap_or(self.paint.bg) == header {
            return true;
        }
        let next = Paint {
            header: Some(header),
            ..self.paint
        };
        let mut updated = false;
        render_padded(self.size, self.radius, next, self.radius, |dc, blend| {
            updated = UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                null(),
                &SIZE {
                    cx: self.size.cx + 2 * self.radius,
                    cy: self.size.cy + 2 * self.radius,
                },
                dc,
                &POINT::default(),
                0,
                &blend,
                ULW_ALPHA,
            ) != 0;
        });
        if updated {
            self.paint = next;
        }
        updated
    }
}
thread_local! {
    static FRAME: Cell<HWND> = const {Cell::new(null_mut())};
    static BUSY: Cell<bool> = const {Cell::new(false)};
}

pub unsafe fn release() {
    let layer = FRAME.replace(null_mut());
    if !layer.is_null() {
        DestroyWindow(layer);
    }
}

// Creating or hiding owned windows can synchronously change the Z order.
pub unsafe fn sync(h: HWND, repaint: bool) {
    if BUSY.replace(true) {
        return;
    }
    update(h, repaint);
    BUSY.set(false);
}

unsafe fn update(h: HWND, repaint: bool) {
    if IsWindowVisible(h) == 0 || IsIconic(h) != 0 || IsZoomed(h) != 0 {
        release();
        return;
    }
    let mut outer = RECT::default();
    if GetWindowRect(h, &mut outer) == 0 {
        return;
    }
    let radius = view::px(18);
    let body = outer;
    let previous = FRAME.get();
    if !repaint && !previous.is_null() {
        SetWindowPos(
            previous,
            null_mut(),
            body.left - radius,
            body.top - radius,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER,
        );
        return;
    }
    let rect = RECT {
        left: 0,
        top: 0,
        right: body.right - body.left,
        bottom: body.bottom - body.top,
    };
    let paint = Paint {
        header: None,
        bg: view::surface(view::BG),
        banner: view::palette().map(|_| (view::px(140), view::px(76))),
    };
    let layer = show(h, body, radius, paint, false);
    if layer.is_null() || !shape(h, rect, radius) {
        if !layer.is_null() {
            DestroyWindow(layer);
        }
        release();
        SetWindowRgn(h, null_mut(), 1);
        return;
    }
    release();
    FRAME.set(layer);
}

pub(super) unsafe fn render_padded(
    size: SIZE,
    radius: i32,
    paint: Paint,
    pad: i32,
    present: impl FnOnce(HDC, BLENDFUNCTION),
) {
    let stride = size.cx + 2 * pad;
    let height = size.cy + 2 * pad;
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() {
        return;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: stride,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if !bmp.is_null() {
        let prev = SelectObject(dc, bmp);
        let len = stride as usize * height as usize;
        let data = std::slice::from_raw_parts_mut(bits.cast::<u32>(), len);
        data.fill(0);
        let (w, h) = (size.cx, size.cy);
        let mut sky = Vec::new();
        if let Some((left, bottom)) = paint.banner {
            view::banner(
                dc,
                RECT {
                    left,
                    top: 0,
                    right: w,
                    bottom,
                },
                paint.bg,
            );
            GdiFlush();
            for y in 0..radius {
                for x in 0..radius {
                    sky.push(data[(y * stride + w - 1 - x) as usize]);
                }
            }
            data.fill(0);
        }
        if pad > 0 {
            shadow(data, size, radius, pad);
        }
        let base = paint.bg.swap_bytes() >> 8;
        let header = paint.header.unwrap_or(paint.bg).swap_bytes() >> 8;
        for y in 0..radius {
            for x in 0..radius {
                let a = coverage(radius, x, y);
                if a == 0. || a == 1. {
                    continue;
                }
                let px = |color, under: u32| {
                    let opacity = ((a * 255.).round() as u32 + (under >> 24)).min(255);
                    (opacity << 24) | blend(0, color, a)
                };
                for row in [y, h - 1 - y] {
                    let left = ((row + pad) * stride + pad + x) as usize;
                    let right = ((row + pad) * stride + pad + w - 1 - x) as usize;
                    data[left] = px(if row == y { header } else { base }, data[left]);
                    let color = if row == y && !sky.is_empty() {
                        sky[(y * radius + x) as usize]
                    } else {
                        base
                    };
                    data[right] = px(color, data[right]);
                }
            }
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        present(dc, blend);
        SelectObject(dc, prev);
        DeleteObject(bmp);
    }
    DeleteDC(dc);
}

#[test]
fn soft_shadow_has_no_seams() {
    for r in [16, 18, 20, 24, 27, 32, 36, 48] {
        let size = SIZE {
            cx: 8 * r,
            cy: 6 * r,
        };
        let stride = 10 * r;
        let mut pixels = vec![0; (stride * 8 * r) as usize];
        shadow(&mut pixels, size, r, r);
        for row in pixels.chunks_exact(stride as usize) {
            assert_eq!(row[0], 0);
            assert!(row.iter().eq(row.iter().rev()));
            assert!(row.iter().all(|p| p & 0xffffff == 0));
        }
        let mid = &pixels[(4 * r * stride) as usize..];
        assert!(mid[..r as usize].windows(2).all(|p| p[0] <= p[1]));
        assert!(mid[r as usize - 1] > 0);
        assert_eq!(mid[r as usize], 0);
    }
}

#[test]
fn smooth_corners_at_multiple_dpis() {
    for r in [16, 18, 20, 24, 27, 32, 36, 48] {
        let mut partial = 0;
        for y in 0..r {
            for x in 0..r {
                let a = coverage(r, x, y);
                assert_eq!(a, coverage(r, y, x));
                if a > 0. && a < 1. {
                    partial += 1;
                }
            }
        }
        assert!(partial >= r);
    }
}

#[test]
fn only_upper_left_arc_tracks_header() {
    unsafe {
        for radius in [16, 20, 24, 32] {
            let size = SIZE {
                cx: radius * 8,
                cy: radius * 8,
            };
            let paint = Paint {
                bg: 0xffffff,
                header: Some(0x4080a0),
                banner: None,
            };
            render_padded(size, radius, paint, radius, |dc, _| {
                GdiFlush();
                let mut count = 0;
                for y in 0..radius {
                    for x in 0..radius {
                        let a = coverage(radius, x, y);
                        if a > 0. && a < 1. {
                            count += 1;
                            let expected = blend(0, 0xa08040, a).swap_bytes() >> 8;
                            assert_eq!(GetPixel(dc, radius + x, radius + y), expected);
                            assert_eq!(
                                GetPixel(dc, radius + x, radius + size.cy - 1 - y),
                                blend(0, 0xffffff, a)
                            );
                        }
                    }
                }
                assert!(count >= radius);
            });
        }
    }
}
