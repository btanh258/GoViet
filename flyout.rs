//! Use Windows menu navigation and capture, draw each item ourselves.
use std::ptr::null;
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        UI::{Controls::*, HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
};
struct Rows<'a> {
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
            info.itemWidth = px(218) as u32;
            info.itemHeight = px(40) as u32;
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
            let brush = CreateSolidBrush(if hot { 0x636700 } else { 0xfbfbf9 });
            FillRect(dc, &r, brush);
            DeleteObject(brush);
            let saved = SaveDC(dc);
            SelectObject(dc, state.font);
            SetBkMode(dc, TRANSPARENT as _);
            SetTextColor(dc, if hot { 0xffffff } else { 0x31261b });
            r.left += px(14);
            r.right -= px(14);
            let flags = DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX;
            if key != 0 {
                DrawTextW(dc, &key, 1, &mut r, flags | DT_RIGHT);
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
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    let scale = GetDpiForWindow(h).max(96) as i32;
    let font = CreateFontW(
        -((16 * scale + 48) / 96),
        0,
        0,
        0,
        550,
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
    let state = Rows {
        menu,
        items,
        scale,
        font,
    };
    let id = &state as *const _ as usize;
    let mut chosen = 0;
    if SetWindowSubclass(h, Some(draw), id, id) != 0 {
        if (1..=items.len()).all(|i| AppendMenuW(menu, MF_OWNERDRAW, i, id as _) != 0) {
            chosen = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_RETURNCMD,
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
