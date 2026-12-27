//! Static, click-through edges for the main window and tray popup. The band straddles
//! the native region so neither its staircase nor the system border is visible.
//! The centre is transparent. Native input, painting and navigation stay unchanged.
use super::*;
use crate::view::{blend, Palette};

fn pixels(data: &mut [u32], width: usize, radius: i32, p: &Palette) {
    let height = data.len() / width;
    let rgb = |c: u32| c.swap_bytes() >> 8;
    let face = rgb(p.panel);
    let line = blend(face, rgb(p.line), 0.58);
    let r = radius as f32;
    let outer = r + r / 8.;
    let center = 2. * r;
    // Signed distance from the rounded rectangle, mirrored to all corners.
    // The thin outside shadow fades to zero before the bitmap boundary.
    for y in 0..height.div_ceil(2) {
        let dy = center - y as f32 - 0.5;
        for x in 0..width.div_ceil(2) {
            let dx = center - x as f32 - 0.5;
            let d = if dx > 0. && dy > 0. {
                (dx * dx + dy * dy).sqrt()
            } else {
                dx.max(dy)
            };
            if d < 0.75 * r - 1.5 {
                break;
            }
            // Also smooth the inside edge where the menu artwork meets the rim.
            let coverage = (outer + 0.5 - d).clamp(0., 1.) * (d - (0.75 * r - 1.5)).clamp(0., 1.);
            let shadow = 0.20 * (1. - (d - outer).max(0.) / (0.8 * r)).max(0.).powi(2);
            let alpha = coverage + (1. - coverage) * shadow;
            let color = blend(line, face, outer - 0.5 - d);
            // UpdateLayeredWindow expects premultiplied BGRA.
            let pixel = (((alpha * 255.).round() as u32) << 24) | blend(0, color, coverage);
            for row in [y, height - 1 - y] {
                data[row * width + x] = pixel;
                data[(row + 1) * width - 1 - x] = pixel;
            }
        }
    }
}

// Windows owns the layer and destroys it together with its owner. The app
// additionally releases it on hide/minimize, including when running in the tray.
pub unsafe fn show(owner: HWND, rows: RECT, radius: i32, palette: &Palette, tray: bool) -> HWND {
    let size = SIZE {
        cx: rows.right - rows.left + 2 * radius,
        cy: rows.bottom - rows.top + 2 * radius,
    };
    if size.cx < 4 * radius || size.cy < 4 * radius {
        return null_mut();
    }
    let pos = POINT {
        x: rows.left - radius,
        y: rows.top - radius,
    };
    let mut result = null_mut();
    render(size, radius, palette, |dc, blend| {
        let rim = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW,
            w!("STATIC"),
            null(),
            WS_POPUP,
            pos.x,
            pos.y,
            size.cx,
            size.cy,
            owner,
            null_mut(),
            null_mut(),
            null(),
        );
        if rim.is_null() {
            return;
        }
        if UpdateLayeredWindow(
            rim,
            null_mut(),
            &pos,
            &size,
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
    let mut client = RECT::default();
    let mut origin = POINT::default();
    if GetWindowRect(h, &mut outer) == 0
        || GetClientRect(h, &mut client) == 0
        || ClientToScreen(h, &mut origin) == 0
    {
        return;
    }
    let radius = view::px(16);
    // WS_CAPTION has an invisible resize margin. Align to the real client
    // edges and keep the native caption and its hit targets.
    // Extend the curve outside the existing frame. A region on a captioned
    // window would disable DWM caption painting and change button locations.
    let pad = view::px(4);
    let body = RECT {
        left: origin.x - pad,
        top: outer.top - pad - view::px(1),
        right: origin.x + client.right + pad,
        bottom: origin.y + client.bottom + pad,
    };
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
    let Some(mut colors) = view::palette().copied() else {
        return;
    };
    colors.panel = colors.bg;
    let layer = show(h, body, radius, &colors, false);
    release();
    FRAME.set(layer);
}

pub(super) unsafe fn render(
    size: SIZE,
    radius: i32,
    palette: &Palette,
    present: impl FnOnce(HDC, BLENDFUNCTION),
) {
    let dc = CreateCompatibleDC(null_mut());
    if dc.is_null() {
        return;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: size.cx,
            biHeight: -size.cy,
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
        let len = size.cx as usize * size.cy as usize;
        bits.cast::<u32>().write_bytes(0, len);
        pixels(
            std::slice::from_raw_parts_mut(bits.cast(), len),
            size.cx as usize,
            radius,
            palette,
        );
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
fn smooth_at_fractional_dpi() {
    let palette = crate::view::palette().unwrap();
    for radius in [16, 20, 24, 28, 32, 40, 48] {
        let width = (radius * 6 + 1) as usize;
        let mut data = vec![0; width * width];
        pixels(&mut data, width, radius, palette);
        let mut intermediate = 0;
        for (i, &pixel) in data.iter().enumerate() {
            let x = i % width;
            let y = i / width;
            assert_eq!(pixel, data[(y + 1) * width - 1 - x]);
            assert_eq!(pixel, data[(width - 1 - y) * width + x]);
            let alpha = pixel >> 24;
            for shift in [0, 8, 16] {
                assert!(((pixel >> shift) & 255) <= alpha);
            }
            if (55..250).contains(&alpha) {
                intermediate += 1;
            }
        }
        assert!(intermediate >= 4 * radius);
        assert_eq!(data[0], 0);
        assert_eq!(data[data.len() / 2], 0);
        assert_eq!(data[radius as usize * width + width / 2] >> 24, 255);
    }
}
