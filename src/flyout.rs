//! Use Windows menu navigation and capture, draw each item ourselves.
mod tray_rows;
use std::{cell::Cell, ptr::null};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    UI::{Controls::*, Shell::*, WindowsAndMessaging::*},
};
struct Rows<'a> {
    dark: bool,
    palette: Option<&'static super::view::Palette>,
    tray: bool,
    shaped: Cell<bool>,
    header: Cell<Option<u32>>,
    layer: Cell<Option<crate::rim::MenuLayer>>,
    selected: Option<usize>,
    menu: HMENU,
    scale: i32,
    items: &'a [(&'a str, u16)],
    font: HFONT,
}
impl Rows<'_> {
    // Use the same background for the native rows and antialiased rim.
    // Only settings dropdowns have a selected value and use the panel color.
    fn background(&self) -> u32 {
        match (self.palette, self.selected) {
            (Some(p), None) => p.bg,
            (Some(p), Some(_)) => p.panel,
            (None, None) => {
                if self.dark {
                    0
                } else {
                    crate::view::BG
                }
            }
            (None, Some(_)) => {
                if self.dark {
                    0x141414
                } else {
                    crate::view::WHITE
                }
            }
        }
    }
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
    if m == WM_ENTERIDLE && w == MSGF_MENU as usize && l != 0 && !state.shaped.get() {
        tray_rows::round_menu(state, l as HWND);
    }
    if m == WM_ENTERIDLE && w == MSGF_MENU as usize && l != 0 && state.shaped.get() {
        let popup = l as HWND;
        // Some versions of User32 give menus a separate rectangular shadow.
        // Touch only the shadow owned by this exact popup on our UI thread.
        let mut shadow = popup;
        for _ in 0..16 {
            shadow = GetWindow(shadow, GW_HWNDNEXT);
            if shadow.is_null() {
                break;
            }
            let mut name = [0u16; 32];
            if !shadow.is_null()
                && GetWindow(shadow, GW_OWNER) == popup
                && GetWindowThreadProcessId(shadow, std::ptr::null_mut())
                    == windows_sys::Win32::System::Threading::GetCurrentThreadId()
                && GetClassNameW(shadow, name.as_mut_ptr(), 32) == 9
                && name[..9].iter().copied().eq("SysShadow".encode_utf16())
                && IsWindowVisible(shadow) != 0
            {
                ShowWindow(shadow, SW_HIDE);
                break;
            }
        }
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
                    213
                } else if compact {
                    172
                } else if state.tray {
                    tray_rows::width()
                } else {
                    218
                },
            ) as u32;
            info.itemHeight = px(if state.tray {
                tray_rows::height(info.itemID)
            } else {
                let pad = if info.itemID == 1 || info.itemID as usize == state.items.len() {
                    6
                } else {
                    0
                };
                39 + pad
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
            if !state.shaped.get() {
                tray_rows::round_menu(state, WindowFromDC(dc));
            }
            let saved = SaveDC(dc);
            if saved != 0 {
                crate::view::buffer::item(b, |item| {
                    if state.tray {
                        tray_rows::paint(state, item, label, key != 0);
                    } else {
                        paint_choice(state, item, label);
                    }
                });
                RestoreDC(dc, saved);
            }
            return 1;
        }
    }
    DefSubclassProc(h, m, w, l)
}
unsafe fn paint_choice(state: &Rows, b: &DRAWITEMSTRUCT, label: &str) {
    use crate::{settings, view};
    let px = |n: i32| (n * state.scale + 48) / 96;
    let dc = b.hDC;
    let i = b.itemID as usize - 1;
    let selected = state.selected == Some(i);
    let hot = b.itemState & ODS_SELECTED != 0;
    let mut r = b.rcItem;
    let base = state.background();
    let (accent, muted, ink, tint) = if let Some(p) = state.palette {
        (p.accent, p.muted, p.text, p.tint)
    } else if state.dark {
        (0xcfe26b, 0xb7b7b7, 0xf2f2f2, 0x242808)
    } else {
        (view::TEAL, view::MUTED, view::INK, 0xeef3e1)
    };
    SetDCBrushColor(dc, base);
    FillRect(dc, &r, GetStockObject(DC_BRUSH));
    r.left += px(6);
    r.right -= px(6);
    r.top += px(if i == 0 { 7 } else { 1 });
    r.bottom -= px(if i + 1 == state.items.len() { 7 } else { 1 });
    let bg = if hot {
        tint
    } else if selected {
        view::blend(base, tint, 0.62)
    } else {
        base
    };
    if selected || hot {
        view::rounded_on(
            dc,
            r,
            bg,
            if hot && selected { accent } else { bg },
            9,
            base,
        );
    }
    let cy = (r.top + r.bottom) / 2;
    let cx = r.left + px(21);
    let mark = RECT {
        left: cx - px(11),
        top: cy - px(11),
        right: cx + px(11),
        bottom: cy + px(11),
    };
    let color = if selected || hot { accent } else { muted };
    if state.selected.is_some() && state.items.len() == 2 {
        view::language_flag(dc, cx, cy, state.scale, i == 1, bg);
    } else if state.selected.is_some() && state.items.len() == settings::STYLES.len() {
        view::season_icon(dc, mark, settings::STYLES[i], bg);
    } else {
        let glyph = match (state.selected, state.items.len()) {
            (None, 5) => [0xe7a7, 0xe8c6, 0xe8c8, 0xe77f, 0xe8b3][i],
            (Some(_), 3) => [0xe706, 0xe708, 0xe977][i],
            _ => 0xe787,
        };
        view::glyph(dc, glyph, mark, 16, color);
    }
    if selected {
        view::glyph(
            dc,
            0xe73e,
            RECT {
                left: r.right - px(36),
                ..r
            },
            14,
            accent,
        );
    }
    r.left += px(42);
    r.right -= px(34);
    SelectObject(dc, state.font);
    SetBkMode(dc, TRANSPARENT as _);
    SetTextColor(dc, if hot || selected { accent } else { ink });
    DrawTextW(
        dc,
        crate::wide(label).as_ptr(),
        -1,
        &mut r,
        DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS,
    );
}
pub unsafe fn choose(h: HWND, x: i32, y: i32, items: &[(&str, u16)]) -> Option<usize> {
    show(h, x, y, items, None, false)
}
pub unsafe fn tray(
    h: HWND,
    x: i32,
    y: i32,
    items: &[(&str, u16); crate::TRAY_COMMANDS.len()],
) -> Option<usize> {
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
    show_native(h, x, y, items, selected, tray)
}
unsafe fn show_native(
    h: HWND,
    x: i32,
    y: i32,
    items: &[(&str, u16)],
    selected: Option<usize>,
    tray: bool,
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    let scale = crate::window_layout::dpi();
    let font = super::view::font(15, true);
    let flags = super::assist::FLAGS.get();
    let dark = super::settings::use_dark(flags, super::settings::windows_dark);
    let state = Rows {
        dark,
        palette: super::view::colors(flags, dark),
        tray,
        header: Cell::new(None),
        layer: Cell::new(None),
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
    if tray {
        crate::view::buffer::discard();
        if IsWindowVisible(h) == 0 {
            crate::view::discard_scratch();
        }
    }
    if !font.is_null() {
        DeleteObject(font);
    }
    (chosen as usize)
        .checked_sub(1)
        .filter(|&i| i < items.len())
}

#[cfg(test)]
mod tests;
