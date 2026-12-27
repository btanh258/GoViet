//! Keep the fixed design inside the active monitor's usable rectangle.
//! Existing EDITs stay alive during DPI changes to preserve the selection,
//! input composition, scroll state and undo buffer.
use super::*;
thread_local! {
    static DPI:Cell<i32>=const {Cell::new(0)};
    static BUSY:Cell<bool>=const {Cell::new(false)};
}
pub fn dpi() -> i32 {
    let current = DPI.get();
    if current > 0 {
        current
    } else {
        unsafe { GetDpiForSystem() as i32 }
    }
}
unsafe fn work(m: HMONITOR) -> RECT {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    if GetMonitorInfoW(m, &mut info) != 0 {
        info.rcWork
    } else {
        RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        }
    }
}
fn fit(bounds: RECT, requested: i32) -> i32 {
    let w = (bounds.right - bounds.left - 8).max(1);
    let h = (bounds.bottom - bounds.top - 8).max(1);
    requested.min(w * 96 / 600).min(h * 96 / 594).max(64)
}
fn clamp(rect: RECT, bounds: RECT) -> RECT {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let x = rect
        .left
        .clamp(bounds.left, (bounds.right - w).max(bounds.left));
    let y = rect
        .top
        .clamp(bounds.top, (bounds.bottom - h).max(bounds.top));
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub unsafe fn initial() -> RECT {
    let b = work(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY));
    DPI.set(fit(b, GetDpiForSystem() as i32));
    let (w, h) = (view::px(600), view::px(594));
    let x = b.left + ((b.right - b.left - w) / 2).max(0);
    let y = b.top + ((b.bottom - b.top - h) / 2).max(0);
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}
pub unsafe fn ensure(h: HWND) {
    if IsIconic(h) != 0 {
        return;
    }
    let mut r = RECT::default();
    if GetWindowRect(h, &mut r) != 0 {
        adapt(h, GetDpiForWindow(h) as i32, r);
    }
}
pub unsafe fn adapt(h: HWND, requested: i32, mut rect: RECT) {
    if requested <= 0 || BUSY.replace(true) {
        return;
    }
    let bounds = work(MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST));
    let scale = fit(bounds, requested);
    let old = dpi();
    let changed = scale != old;
    if changed {
        let unscale = |n: i32| (n * 96 + old / 2) / old;
        let mut children = vec![];
        let mut child = GetWindow(h, GW_CHILD);
        while !child.is_null() {
            let mut r = RECT::default();
            if GetWindowRect(child, &mut r) != 0 {
                let mut p = POINT {
                    x: r.left,
                    y: r.top,
                };
                ScreenToClient(h, &mut p);
                children.push((
                    child,
                    unscale(p.x),
                    unscale(p.y),
                    unscale(r.right - r.left),
                    unscale(r.bottom - r.top),
                ));
            }
            child = GetWindow(child, GW_HWNDNEXT);
        }
        DPI.set(scale);
        view::release_fonts();
        let old_large = FONT.get();
        let old_small = options::SMALL.get();
        if !old_large.is_null() {
            FONT.set(view::font(21, false));
        }
        if !old_small.is_null() {
            options::SMALL.set(view::font(15, false));
        }
        for (child, x, y, w, height) in children {
            let id = GetDlgCtrlID(child);
            SetWindowPos(
                child,
                null_mut(),
                view::px(x),
                view::px(y),
                view::px(w),
                view::px(height),
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW,
            );
            if id == EDIT || options::field(id) || id == panels::HELP_SEARCH {
                let font = if id == EDIT {
                    FONT.get()
                } else {
                    options::SMALL.get()
                };
                SendMessageW(child, WM_SETFONT, font as usize, 0);
            }
        }
        for font in [old_large, old_small] {
            if !font.is_null() {
                DeleteObject(font);
            }
        }
        let edit = GetDlgItem(h, EDIT);
        if !edit.is_null() {
            scrollbar::remeasure(edit);
        }
    }
    rect.right = rect.left + view::px(600);
    rect.bottom = rect.top + view::px(594);
    let r = clamp(rect, bounds);
    let mut current = RECT::default();
    GetWindowRect(h, &mut current);
    if changed
        || r.left != current.left
        || r.top != current.top
        || r.right != current.right
        || r.bottom != current.bottom
    {
        SetWindowPos(
            h,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOACTIVATE | SWP_NOZORDER,
        );
    }
    if changed {
        rim::sync(h, true);
        if !TRAY_ONLY.get() {
            panels::tips(h);
        }
        RedrawWindow(h, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
    }
    BUSY.set(false);
}
#[test]
fn bounds_and_dpi() {
    for (w, h) in [(1366, 708), (1920, 1032), (2560, 1360)] {
        let b = RECT {
            left: -w,
            top: 0,
            right: 0,
            bottom: h,
        };
        for requested in [96, 120, 144, 168, 192] {
            let d = fit(b, requested);
            let r = clamp(
                RECT {
                    left: 3200,
                    top: -700,
                    right: 3200 + (600 * d + 48) / 96,
                    bottom: -700 + (594 * d + 48) / 96,
                },
                b,
            );
            assert!(r.left >= b.left && r.top >= 0 && r.right <= 0 && r.bottom <= h);
        }
    }
}
#[test]
fn changing_scale_keeps_controls() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        SetWindowTextW(edit, w!("Tiếng Việt"));
        SendMessageW(edit, EM_SETSEL, 2, 5);
        for page in [EXPANSIONS, OPTIONS, GUIDE, HOME] {
            command(h, page);
        }
        for dpi in [120, 144, 96] {
            let mut r = RECT::default();
            GetWindowRect(h, &mut r);
            adapt(h, dpi, r);
            assert_eq!(GetDlgItem(h, EDIT), edit);
            assert_eq!(selection(edit), (2, 5));
            assert_eq!(GetWindowTextLengthW(edit), 10);
            let mut c = RECT::default();
            GetClientRect(h, &mut c);
            assert_eq!((c.right, c.bottom), (view::px(600), view::px(594)));
        }
        DestroyWindow(h);
    }
}
