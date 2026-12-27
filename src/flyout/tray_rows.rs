//! Owner-drawn rows for the notification area. User32 still handles capture,
//! dismissal, keyboard navigation and placement on the current monitor.
use super::*;
use crate::{assist, options, view, EXIT, OPEN, OPTIONS, TRAY_COMMANDS};

pub(super) fn width() -> i32 {
    if crate::english_ui() {
        303
    } else {
        278
    }
}

fn padding(id: u32) -> (i32, i32) {
    match id {
        1 => (7, 6),
        2 | 6 => (6, 0),
        5 | 7 => (0, 6),
        8 => (6, 7),
        _ => (0, 0),
    }
}
pub(super) fn height(id: u32) -> i32 {
    let (top, bottom) = padding(id);
    (if id == 1 { 54 } else { 40 }) + top + bottom
}

pub(super) unsafe fn round_menu(state: &Rows, window: HWND) {
    // Only shape our own popup. Some Windows versions paint to a memory
    // DC first, so the owner also checks the HWND supplied by WM_ENTERIDLE.
    if window.is_null()
        || GetWindowThreadProcessId(window, std::ptr::null_mut())
            != windows_sys::Win32::System::Threading::GetCurrentThreadId()
        || SendMessageW(window, MN_GETHMENU, 0, 0) as HMENU != state.menu
    {
        return;
    }
    let mut bounds = RECT::default();
    let mut first = RECT::default();
    let mut last = RECT::default();
    if GetWindowRect(window, &mut bounds) == 0
        || GetMenuItemRect(std::ptr::null_mut(), state.menu, 0, &mut first) == 0
        || GetMenuItemRect(
            std::ptr::null_mut(),
            state.menu,
            (state.items.len() - 1) as u32,
            &mut last,
        ) == 0
        || first.left < bounds.left
        || first.top < bounds.top
        || last.bottom > bounds.bottom
        || last.right > bounds.right
    {
        return;
    }
    let radius = (16 * state.scale + 48) / 96;
    let rect = RECT {
        left: first.left - bounds.left,
        top: first.top - bounds.top,
        right: last.right - bounds.left,
        bottom: last.bottom - bounds.top,
    };
    state.shaped.set(true);
    crate::rim::custom_frame(window);
    if !crate::rim::shape(window, rect, radius) {
        state.shaped.set(false);
        return;
    }
    let banner = if state.tray && state.palette.is_some() {
        Some(((84 * state.scale + 48) / 96, first.bottom - first.top))
    } else {
        None
    };
    first.bottom = last.bottom;
    first.right = last.right;
    let bg = state
        .palette
        .map_or(if state.dark { 0x141414 } else { 0xffffff }, |p| p.panel);
    let paint = crate::rim::Paint {
        bg,
        banner,
        header: state.header.get(),
    };
    let layer = crate::rim::show(window, first, radius, paint, true);
    if layer.is_null() {
        SetWindowRgn(window, std::ptr::null_mut(), 1);
    } else if state.tray {
        state.layer.set(Some(crate::rim::MenuLayer {
            hwnd: layer,
            size: SIZE {
                cx: first.right - first.left,
                cy: first.bottom - first.top,
            },
            radius,
            paint,
        }));
    }
}

// Short paths in a 32-unit square. Each segment has round ends, including
// the two strokes of the logo. This avoids font-dependent icon substitutions.
const CHECK: i32 = -1;
fn paths(command: i32) -> &'static [&'static [u8]] {
    match command {
        CHECK => &[&[6, 16, 13, 23, 26, 9]],
        assist::ABBR => &[&[18, 2, 5, 18, 15, 18, 13, 30, 27, 13, 17, 13, 18, 2]],
        assist::JOINED => &[
            &[12, 14, 7, 19, 6, 22, 7, 25, 10, 27, 13, 27, 16, 25, 20, 21],
            &[12, 11, 17, 6, 20, 5, 23, 5, 26, 8, 26, 12, 24, 15, 20, 19],
            &[11, 21, 21, 11],
        ],
        assist::SPELL => &[
            &[3, 18, 8, 5, 13, 18],
            &[5, 14, 11, 14],
            &[17, 13, 21, 17, 29, 7],
            &[3, 26, 7, 24, 11, 26, 15, 24, 19, 26, 23, 24, 27, 26],
        ],
        assist::CAPS => &[
            &[2, 24, 8, 8, 14, 24],
            &[4, 19, 12, 19],
            &[29, 13, 29, 24],
            &[
                29, 16, 26, 13, 22, 13, 19, 15, 18, 19, 19, 22, 22, 24, 26, 24, 29, 21,
            ],
        ],
        OPTIONS => &[
            &[
                13, 3, 19, 3, 20, 7, 23, 8, 27, 7, 30, 12, 27, 15, 27, 18, 30, 21, 27, 26, 23, 25,
                20, 26, 19, 30, 13, 30, 12, 26, 9, 25, 5, 26, 2, 21, 5, 18, 5, 15, 2, 12, 5, 7, 9,
                8, 12, 7, 13, 3,
            ],
            &[
                16, 11, 20, 13, 21, 16, 20, 20, 16, 22, 12, 20, 11, 16, 12, 13, 16, 11,
            ],
        ],
        options::UPDATE => &[
            &[5, 12, 9, 7, 14, 5, 19, 5, 24, 7, 27, 11],
            &[27, 5, 27, 12, 20, 12],
            &[27, 20, 23, 25, 18, 27, 13, 27, 8, 25, 5, 21],
            &[5, 27, 5, 20, 12, 20],
        ],
        EXIT => &[
            &[16, 2, 16, 15],
            &[
                9, 6, 6, 9, 4, 13, 4, 18, 6, 23, 10, 27, 16, 29, 22, 27, 26, 23, 28, 18, 28, 13,
                26, 9, 23, 6,
            ],
        ],
        _ => &[],
    }
}

unsafe fn icon(dc: HDC, id: i32, x: i32, y: i32, size: i32, ink: u32, bg: u32) {
    let rgb = |c: u32| c.swap_bytes() >> 8;
    let mut pixels = vec![rgb(bg); (size * size) as usize];
    let scale = size as f32 / 32.;
    let weight = match id {
        CHECK => 1.9,
        _ => 1.15,
    };
    let radius = scale * weight + 0.5;
    let map = |v: u8| v as f32 * scale - 0.5;
    for path in paths(id) {
        for segment in path.windows(4).step_by(2) {
            let (a, b) = (map(segment[0]), map(segment[1]));
            let (c, d) = (map(segment[2]), map(segment[3]));
            let (dx, dy) = (c - a, d - b);
            let len = dx * dx + dy * dy;
            let range = |s: f32, t: f32| {
                ((s.min(t) - radius) as i32).max(0)..=((s.max(t) + radius) as i32).min(size - 1)
            };
            for j in range(b, d) {
                for i in range(a, c) {
                    let (u, v) = (i as f32 - a, j as f32 - b);
                    let t = ((u * dx + v * dy) / len).clamp(0., 1.);
                    let (u, v) = (u - t * dx, v - t * dy);
                    let alpha = radius - (u * u + v * v).sqrt();
                    let p = &mut pixels[(j * size + i) as usize];
                    *p = view::blend(*p, rgb(ink), alpha);
                }
            }
        }
    }
    view::blit(dc, x, y, size, size, &pixels);
}

pub(super) unsafe fn paint(state: &Rows, b: &DRAWITEMSTRUCT, label: &str, checked: bool) {
    let px = |v: i32| (v * state.scale + 48) / 96;
    let dc = b.hDC;
    let command = TRAY_COMMANDS[b.itemID as usize - 1];
    let (base, text, muted, line, accent, hover) = match state.palette {
        Some(p) => (p.panel, p.text, p.muted, p.line, p.accent, p.tint),
        None if state.dark => (0x141414, 0xf2f2f2, 0xb7b7b7, 0x343434, 0xcfe26b, 0x242808),
        None => (
            0xffffff,
            view::INK,
            view::MUTED,
            view::LINE,
            view::TEAL,
            0xeef3e1,
        ),
    };
    let mut r = b.rcItem;
    let fill = |area: RECT, c| {
        SetDCBrushColor(dc, c);
        FillRect(dc, &area, GetStockObject(DC_BRUSH));
    };
    fill(r, base);
    let (top, bottom) = padding(b.itemID);
    if top == 6 {
        fill(
            RECT {
                left: r.left + px(18),
                right: r.right - px(18),
                bottom: r.top + px(1),
                ..r
            },
            line,
        );
    }
    r.top += px(top);
    r.bottom -= px(bottom);
    let hot = b.itemState & ODS_SELECTED != 0;
    let bg = if hot && command == OPEN {
        view::blend(base, accent, if state.dark { 0.18 } else { 0.15 })
    } else if hot {
        hover
    } else {
        base
    };
    let illustrated = command == OPEN && state.palette.is_some();
    if hot && command != OPEN {
        view::rounded_on(
            dc,
            RECT {
                left: r.left + px(7),
                right: r.right - px(7),
                top: r.top + px(1),
                bottom: r.bottom - px(1),
            },
            bg,
            bg,
            11,
            base,
        );
    }
    let cy = (r.top + r.bottom) / 2;
    let cx = r.left + px(28);
    let size = px(16);
    let color = if hot { accent } else { muted };
    if command == OPEN {
        state.header.set(Some(bg));
        if let Some(mut layer) = state.layer.get() {
            if layer.recolor(bg) {
                state.layer.set(Some(layer));
                #[cfg(test)]
                super::tests::LAST_LAYER.set(Some(layer.paint));
            }
        }
        view::menu_header(dc, b.rcItem, px(84), base, bg, illustrated);
        let badge = px(20);
        let (x, y) = (cx - badge / 2, cy - badge / 2);
        crate::badge::paint(dc, x, y, badge, bg, state.palette);
    } else {
        icon(dc, command, cx - size / 2, cy - size / 2, size, color, bg);
    }
    if checked && state.palette.is_some() {
        let side = px(22);
        let left = r.right - px(28) - side / 2;
        let top = cy - side / 2;
        view::season_icon(
            dc,
            RECT {
                left,
                top,
                right: left + side,
                bottom: top + side,
            },
            crate::season::effective(assist::FLAGS.get()),
            bg,
        );
    } else if checked {
        icon(
            dc,
            CHECK,
            r.right - px(28) - size / 2,
            cy - size / 2,
            size,
            accent,
            bg,
        );
    }
    r.left += px(49);
    r.right -= px(46);
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(dc, if hot { accent } else { text });
    let header = if command == OPEN {
        view::font(16, true)
    } else {
        std::ptr::null_mut()
    };
    let old = SelectObject(dc, if header.is_null() { state.font } else { header });
    DrawTextW(
        dc,
        crate::wide(label).as_ptr(),
        -1,
        &mut r,
        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
    SelectObject(dc, old);
    if !header.is_null() {
        DeleteObject(header);
    }
}
