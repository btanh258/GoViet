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
                match style {
                    settings::MOON => 8.5,
                    settings::SEA => 13.,
                    _ => 12.,
                },
                match style {
                    settings::SEA | settings::MOON => 0.59,
                    settings::AUTUMN => 0.63,
                    _ => 0.74,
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
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    let style = season::effective(assist::FLAGS.get());
    let night = dark();
    let radius = px(11).min(width / 2).min(height / 2);
    // Render directly into the actual pixel width. Rounding up a larger
    // offscreen canvas previously left a partly covered last column.
    bands(dc, r, bgr(p.bg), height as f32 / 120., |a| {
        a.landscape(style, night, false);
        for y in a.top..a.bottom {
            let dy = radius - y.min(height - 1 - y);
            if dy <= 0 {
                continue;
            }
            for x in 0..radius {
                let d =
                    ((radius as f32 - x as f32 - 0.5).powi(2) + (dy as f32 - 0.5).powi(2)).sqrt();
                for col in [x, width - 1 - x] {
                    let k = (y - a.top) as usize * a.width + col as usize;
                    a.pixels[k] = blend(bgr(p.bg), a.pixels[k], radius as f32 + 0.5 - d);
                }
            }
        }
    });
}
