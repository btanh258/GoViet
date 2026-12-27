//! Use Windows menu navigation and capture, draw each item ourselves.
use crate::rim;
mod tray_rows;
use std::{cell::Cell, ptr::null};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
};
struct Rows<'a> {
    dark: bool,
    palette: Option<&'static super::view::Palette>,
    tray: bool,
    shaped: Cell<bool>,
    selected: Option<usize>,
    menu: HMENU,
    scale: i32,
    items: &'a [(&'a str, u16)],
    font: HFONT,
}
unsafe extern "system" fn draw(
    h: HWND,
    m: u32,
    w: usize,
    l: isize,
    id: usize,
    data: usize,
) -> isize {
    let state = &*(data as *const Rows<'_>);
    let px = |n: i32| (n * state.scale + 48) / 96;
    if state.tray && m == WM_ENTERIDLE && w == MSGF_MENU as usize && l != 0 && !state.shaped.get() {
        tray_rows::round_menu(state, l as HWND);
    }
    if m == WM_MENUCHAR && l as HMENU == state.menu {
        if let Some(i) = state
            .items
            .iter()
            .position(|v| v.1 != 0 && v.1 == (w as u8).to_ascii_uppercase() as u16)
        {
            return (2 << 16) | i as isize;
        }
    }
    if m == WM_MEASUREITEM && w == 0 && l != 0 {
        let info = &mut *(l as *mut MEASUREITEMSTRUCT);
        if info.CtlType == ODT_MENU && info.itemData == id {
            let compact = state.selected.is_some();
            info.itemWidth = px(
                if compact && state.items.len() == crate::settings::STYLES.len() {
                    186
                } else if compact {
                    154
                } else if state.tray {
                    if super::english_ui() {
                        271
                    } else {
                        246
                    }
                } else {
                    218
                },
            ) as u32;
            info.itemHeight = px(if state.tray {
                tray_rows::height(info.itemID)
            } else if compact {
                35
            } else {
                40
            }) as u32;
            return 1;
        }
    }
    if m == WM_DRAWITEM && w == 0 && l != 0 {
        let b = &*(l as *const DRAWITEMSTRUCT);
        if b.CtlType == ODT_MENU && b.hwndItem == state.menu && b.itemData == id {
            let Some(&(label, key)) = state.items.get(b.itemID.wrapping_sub(1) as usize) else {
                return 0;
            };
            let dc = b.hDC;
            let mut r = b.rcItem;
            let hot = b.itemState & ODS_SELECTED != 0;
            if state.tray {
                if !state.shaped.get() {
                    tray_rows::round_menu(state, WindowFromDC(dc));
                }
                let saved = SaveDC(dc);
                if saved != 0 {
                    tray_rows::paint(state, b, label, key != 0);
                    RestoreDC(dc, saved);
                }
                return 1;
            }
            let brush = CreateSolidBrush(if let Some(colors) = state.palette {
                if hot {
                    colors.tint
                } else {
                    colors.panel
                }
            } else {
                match (state.dark, hot) {
                    (true, true) => 0x6d7607,
                    (true, false) => 0x141414,
                    (false, true) => 0x636700,
                    _ => 0xfbfbf9,
                }
            });
            FillRect(dc, &r, brush);
            DeleteObject(brush);
            let saved = SaveDC(dc);
            SelectObject(dc, state.font);
            SetBkMode(dc, TRANSPARENT as _);
            SetTextColor(
                dc,
                if let Some(colors) = state.palette {
                    if hot {
                        colors.accent
                    } else {
                        colors.text
                    }
                } else if hot {
                    0xffffff
                } else if state.dark {
                    0xf2f2f2
                } else {
                    0x31261b
                },
            );
            r.left += px(14);
            r.right -= px(14);
            let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
            if state.selected == Some(b.itemID.wrapping_sub(1) as usize) {
                DrawTextW(dc, w!("✓"), 1, &mut r, flags | DT_RIGHT);
                r.right -= px(20);
            }
            if key != 0 {
                let old = GetTextColor(dc);
                if let Some(colors) = state.palette {
                    SetTextColor(dc, colors.accent);
                }
                DrawTextW(dc, &key, 1, &mut r, flags | DT_RIGHT);
                SetTextColor(dc, old);
                r.right -= px(30);
            }
            let wide: Vec<_> = label.encode_utf16().collect();
            DrawTextW(
                dc,
                wide.as_ptr(),
                wide.len() as i32,
                &mut r,
                flags | DT_END_ELLIPSIS,
            );
            RestoreDC(dc, saved);
            return 1;
        }
    }
    DefSubclassProc(h, m, w, l)
}
pub unsafe fn choose(h: HWND, x: i32, y: i32, items: &[(&str, u16)]) -> Option<usize> {
    show(h, x, y, items, None, false)
}
pub unsafe fn tray(h: HWND, x: i32, y: i32, items: &[(&str, u16); 8]) -> Option<usize> {
    show(h, x, y, items, None, true)
}
#[cfg(test)]
thread_local! {pub static NEXT_CHOICE: std::cell::Cell<Option<usize>>=const{std::cell::Cell::new(None)};}
pub unsafe fn show(
    h: HWND,
    x: i32,
    y: i32,
    items: &[(&str, u16)],
    selected: Option<usize>,
    tray: bool,
) -> Option<usize> {
    #[cfg(test)]
    if selected.is_some() || NEXT_CHOICE.get().is_some() {
        return NEXT_CHOICE.take().filter(|&index| index < items.len());
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    let scale = GetDpiForWindow(h).max(96) as i32;
    let font = CreateFontW(
        -(((if selected.is_some() { 15 } else { 16 }) * scale + 48) / 96),
        0,
        0,
        0,
        if tray { 400 } else { 550 },
        0,
        0,
        0,
        DEFAULT_CHARSET as _,
        0,
        0,
        CLEARTYPE_QUALITY as _,
        0,
        w!("Segoe UI"),
    );
    let flags = super::assist::FLAGS.get();
    let dark = super::settings::use_dark(flags, super::settings::windows_dark);
    let state = Rows {
        dark,
        palette: super::view::colors(flags, dark),
        tray,
        shaped: Cell::new(false),
        selected,
        menu,
        items,
        scale,
        font,
    };
    let id = &state as *const _ as usize;
    let mut chosen = 0;
    if SetWindowSubclass(h, Some(draw), id, id) != 0 {
        if (1..=items.len()).all(|i| AppendMenuW(menu, MF_OWNERDRAW, i, id as _) != 0) {
            let align = if selected.is_some() {
                TPM_RIGHTALIGN
            } else {
                TPM_LEFTALIGN
            };
            chosen = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_RETURNCMD | align,
                x,
                y,
                0,
                h,
                null(),
            );
        }
        RemoveWindowSubclass(h, Some(draw), id);
    }
    DestroyMenu(menu);
    if !font.is_null() {
        DeleteObject(font);
    }
    (chosen as usize)
        .checked_sub(1)
        .filter(|&i| i < items.len())
}

#[cfg(test)]
mod tests;
