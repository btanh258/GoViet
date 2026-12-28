//! Owner-drawn rows for the notification area. User32 still handles capture,
//! dismissal, keyboard navigation and placement on the current monitor.
use super::*;
use crate::view::icons::{draw as icon, CHECK};
use crate::{assist, view, OPEN, TRAY_COMMANDS};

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
        2 | 7 => (6, 0),
        6 | 8 => (0, 6),
        9 => (6, 7),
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
    let paint = crate::rim::Paint {
        bg: state.background(),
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

pub(super) unsafe fn paint(state: &Rows, b: &DRAWITEMSTRUCT, label: &str, checked: bool) {
    let px = |v: i32| (v * state.scale + 48) / 96;
    let dc = b.hDC;
    let command = TRAY_COMMANDS[b.itemID as usize - 1];
    let base = state.background();
    let (text, muted, line, accent, hover) = match state.palette {
        Some(p) => (p.text, p.muted, p.line, p.accent, p.tint),
        None if state.dark => (0xf2f2f2, 0xb7b7b7, 0x343434, 0xcfe26b, 0x242808),
        None => (view::INK, view::MUTED, view::LINE, view::TEAL, 0xeef3e1),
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
