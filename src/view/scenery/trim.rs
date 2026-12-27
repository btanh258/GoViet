//! Static accents. Reuse the draft scan converter and a short scratch strip.
//! No persistent surfaces or timers. A clipped repaint skips unrelated art.
use super::*;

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
    let mut art = Art {
        width: width as usize,
        scale,
        top: 0,
        bottom: 0,
        pixels: vec![0; width as usize * 12],
        changes: vec![0.; width as usize + 2],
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
}

pub(crate) unsafe fn banner(dc: HDC, r: RECT, background: u32) {
    if !illustrated() || RectVisible(dc, &r) == 0 {
        return;
    }
    let h = r.bottom - r.top;
    let w = r.right - r.left;
    if w <= 0 || h <= 0 {
        return;
    }
    let scale = h as f32 / 120.;
    let bounds = RECT {
        left: r.right - (556. * scale).ceil() as i32,
        top: r.bottom - (120. * scale).ceil() as i32,
        ..r
    };
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let bg = bgr(background);
    let left = r.left.max(bounds.left);
    bands(dc, bounds, bg, scale, |art| {
        art.season(style, night);
        for j in art.top..art.bottom {
            let y = (bounds.top + j - r.top) as f32 / h as f32;
            let fade = (y * 4.8).min(1.);
            let row = (j - art.top) as usize * art.width;
            for x in (left - bounds.left) as usize..art.width {
                let pixel = &mut art.pixels[row + x];
                let t = (bounds.left + x as i32 - left) as f32 / (r.right - left) as f32;
                *pixel = blend(bg, *pixel, fade * (t * 3.).min(1.));
            }
        }
    });
    RestoreDC(dc, saved);
}

pub(in crate::view) unsafe fn ornament(dc: HDC, r: RECT, sidebar: bool) {
    let Some(p) = palette() else { return };
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let scale = (r.right - r.left) as f32 / if sidebar { 184. } else { 76. };
    bands(dc, r, bgr(p.bg), scale, |art| {
        art.ornament(style, night, sidebar);
    });
}

pub(crate) unsafe fn season_icon(dc: HDC, r: RECT, style: u32, bg: u32) {
    let night = dark();
    if colors(style, night).is_some() {
        bands(dc, r, bgr(bg), (r.right - r.left) as f32 / 24., |a| {
            a.emblem(
                style,
                night,
                12.,
                if style == settings::MOON { 8.5 } else { 12. },
                if matches!(style, settings::SEA | settings::MOON) {
                    0.59
                } else {
                    0.74
                },
                0.,
            )
        });
    }
}

pub(in crate::view) unsafe fn preview(dc: HDC, r: RECT) {
    let Some(p) = palette() else { return };
    if RectVisible(dc, &r) == 0 {
        return;
    }
    let scale = (r.bottom - r.top) as f32 / 120.;
    let bounds = RECT {
        left: r.right - (scale * 556.).ceil() as i32,
        ..r
    };
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let radius = px(11);
    let sky = blend(bgr(p.panel), bgr(p.tint), 0.76);
    bands(dc, bounds, sky, scale, |a| {
        a.season(style, night);
        for y in a.top..a.bottom {
            let dy = radius - y.min(r.bottom - r.top - 1 - y);
            if dy <= 0 {
                continue;
            }
            for x in 0..radius {
                let d =
                    ((radius as f32 - x as f32 - 0.5).powi(2) + (dy as f32 - 0.5).powi(2)).sqrt();
                for col in [r.left - bounds.left + x, r.right - bounds.left - 1 - x] {
                    let k = (y - a.top) as usize * a.width + col as usize;
                    a.pixels[k] = blend(bgr(p.bg), a.pixels[k], radius as f32 + 0.5 - d);
                }
            }
        }
    });
    RestoreDC(dc, saved);
}
