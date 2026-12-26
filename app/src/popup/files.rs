//! Keep the native list's selection, keyboard navigation and first visible row.
use super::*;

pub(super) unsafe fn attach(h: HWND, list: HWND) {
    let bar = CreateWindowExW(
        0,
        w!("SCROLLBAR"),
        w!(""),
        WS_CHILD | SBS_VERT as u32,
        px(445),
        px(146),
        px(17),
        px(199),
        h,
        BAR as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    scrollbar::attach(bar);
    SetWindowSubclass(list, Some(list_proc), 1, 0);
}

unsafe fn range(list: HWND) -> (usize, usize, usize) {
    let mut rect = RECT::default();
    GetClientRect(list, &mut rect);
    let item = SendMessageW(list, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
    let rows = SendMessageW(list, LB_GETCOUNT, 0, 0).max(0) as usize;
    let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0).max(0) as usize;
    (rows, (rect.bottom / item).max(1) as usize, top)
}

pub(super) unsafe fn layout(h: HWND) {
    let bar = GetDlgItem(h, BAR);
    if bar.is_null() {
        return;
    }
    let list = GetDlgItem(h, LIST);
    let (rows, page, top) = range(list);
    let show = rows > page;
    SetWindowPos(
        list,
        null_mut(),
        0,
        0,
        px(if show { 414 } else { 432 }),
        px(199),
        SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
    );
    scrollbar::update(bar, rows, page, top);
    ShowWindow(bar, if show { SW_SHOWNA } else { SW_HIDE });
}

unsafe extern "system" fn list_proc(
    list: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    if msg == WM_MOUSEWHEEL {
        return SendMessageW(GetParent(list), msg, w, l);
    }
    let result = DefSubclassProc(list, msg, w, l);
    if matches!(
        msg,
        WM_KEYDOWN
            | WM_CHAR
            | WM_LBUTTONDOWN
            | WM_TIMER
            | WM_VSCROLL
            | LB_SETCURSEL
            | LB_SETTOPINDEX
            | LB_SELECTSTRING
            | LB_SETCARETINDEX
    ) || (msg == WM_MOUSEMOVE && w & 1 != 0)
    {
        let bar = GetDlgItem(GetParent(list), BAR);
        let (rows, page, top) = range(list);
        if !bar.is_null() && GetScrollPos(bar, SB_CTL) != top as i32 {
            scrollbar::update(bar, rows, page, top);
        }
    }
    result
}

pub(super) unsafe fn move_to(h: HWND, pos: usize) {
    let list = GetDlgItem(h, LIST);
    let (rows, page, top) = range(list);
    let pos = pos.min(rows.saturating_sub(page));
    if pos != top {
        SendMessageW(list, LB_SETTOPINDEX, pos, 0);
    }
}

#[cfg(test)]
pub(super) unsafe fn test_scroll(h: HWND) {
    let list = GetDlgItem(h, LIST);
    let bar = GetDlgItem(h, BAR);
    layout(h);
    assert_eq!(GetWindowLongW(bar, GWL_STYLE) as u32 & WS_VISIBLE, 0);
    for i in 1..=20 {
        let name = wide(&format!("      Go-tat-{i:02}.txt"));
        SendMessageW(list, LB_ADDSTRING, 0, name.as_ptr() as _);
    }
    layout(h);
    let (rows, page, _) = range(list);
    let top = || range(list).2;
    let point = |y: i32| ((px(y) as isize) << 16) | px(8) as isize;
    assert_ne!(GetWindowLongW(bar, GWL_STYLE) as u32 & WS_VISIBLE, 0);
    for target in [list, bar] {
        SendMessageW(target, WM_MOUSEWHEEL, (-60i32 as u16 as usize) << 16, 0);
    }
    assert_eq!(top(), 1);
    SendMessageW(bar, WM_LBUTTONDOWN, 1, point(190));
    SendMessageW(bar, WM_LBUTTONUP, 0, point(190));
    assert_eq!(top(), (1 + page).min(rows - page));
    move_to(h, 0);
    SendMessageW(bar, WM_LBUTTONDOWN, 1, point(10));
    SendMessageW(bar, WM_MOUSEMOVE, 1, point(215));
    SendMessageW(bar, WM_LBUTTONUP, 0, point(215));
    assert_eq!(top(), rows - page);
    assert_ne!(GetCapture(), bar);
    SendMessageW(bar, WM_MOUSELEAVE, 0, 0);
    SendMessageW(list, LB_SETCURSEL, 0, 0);
    SendMessageW(list, WM_KEYDOWN, VK_END as usize, 0);
    assert_eq!(SendMessageW(list, LB_GETCURSEL, 0, 0) as usize, rows - 1);
    assert_eq!(GetScrollPos(bar, SB_CTL) as usize, top());
    SendMessageW(list, WM_KEYDOWN, VK_HOME as usize, 0);
    assert_eq!(top(), 0);
    assert_eq!(GetScrollPos(bar, SB_CTL), 0);
    SendMessageW(list, LB_SETCURSEL, usize::MAX, 0);
}
