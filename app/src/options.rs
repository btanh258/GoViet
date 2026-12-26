use super::*;
use telex::{smart, typing};
pub const TABLE: i32 = 320;
pub const VISIBLE: usize = 11;
pub const LAST: i32 = TABLE + VISIBLE as i32 * 2 - 1;
pub const DROP: i32 = LAST + 1;
pub const END: i32 = DROP + VISIBLE as i32 - 1;
pub const SEARCH: i32 = 308;
pub const SCROLL: i32 = 309;
pub const CLEAR_SEARCH: i32 = 318;
pub const THEME: i32 = 319;
pub const ADD: i32 = 310;
pub const IMPORT: i32 = 311;
pub const EXPORT: i32 = 312;
pub const LANGUAGE: i32 = 313;
pub const LOGIN: i32 = 314;
pub const TRAY_LOGIN: i32 = 315;
pub const AUTO: i32 = 316;
pub const ADMIN: i32 = 317;
pub const SORT_CODE: i32 = 360;
pub const SORT_VALUE: i32 = 361;
pub const LIGHT: i32 = 362;
pub const DARK: i32 = 363;
pub const SYSTEM_THEME: i32 = 364;
pub const GITHUB: i32 = 365;
pub const AUTO_BACKUP: i32 = 366;
pub const PROJECT_URL: &str = "https://github.com/btanh258/GoViet";
pub fn row_field(id: i32) -> bool {
    (TABLE..=LAST).contains(&id)
}
pub fn usage() -> usize {
    ROWS.with_borrow(|rows| {
        rows.iter()
            .filter(|(a, b)| !a.is_empty() || !b.is_empty())
            .map(|(a, b)| a.encode_utf16().count() + b.encode_utf16().count() + 3)
            .sum::<usize>()
            .saturating_sub(2)
    })
}
type Rows = Vec<(String, String)>;
thread_local! {
    pub static SORT:Cell<(i32,bool)>=const{Cell::new((0,false))};
    static ROWS:RefCell<Rows>=const{RefCell::new(Vec::new())};
    static COMMITTED:RefCell<Rows>=const{RefCell::new(Vec::new())};
    static OFFSET:Cell<usize>=const{Cell::new(0)};
    static FILTER:RefCell<String>=const{RefCell::new(String::new())};
    static MATCHES:RefCell<Vec<usize>>=const{RefCell::new(Vec::new())};
    static WHEEL:Cell<i32>=const{Cell::new(0)};
}
pub fn count() -> usize {
    MATCHES.with(|v| v.borrow().len())
}
pub fn total() -> usize {
    ROWS.with(|v| v.borrow().len())
}
pub fn filtering() -> bool {
    FILTER.with(|v| !v.borrow().is_empty())
}
pub fn field(id: i32) -> bool {
    id == SEARCH || (TABLE..=LAST).contains(&id)
}
pub fn visible(id: i32) -> bool {
    match id {
        CLEAR_SEARCH => filtering(),
        SCROLL => count() > VISIBLE,
        TABLE..=LAST => OFFSET.get() + (((id - TABLE) / 2) as usize) < count(),
        DROP..=END => OFFSET.get() + ((id - DROP) as usize) < count(),
        _ => true,
    }
}
fn normalize(value: &str) -> String {
    telex::fold(&value.to_lowercase())
}
// Keep the visible row number separate from its index in the saved table.
// Rebuild the index on filter or structure changes, never under the caret.
fn index_rows() {
    let mut indices: Vec<usize> = ROWS.with(|rows| {
        FILTER.with(|f| {
            let query = f.borrow();
            let key = query.trim();
            rows.borrow()
                .iter()
                .enumerate()
                .filter_map(|(index, (code, value))| {
                    (key.is_empty()
                        || normalize(code).contains(key)
                        || normalize(value).contains(key))
                    .then_some(index)
                })
                .collect()
        })
    });
    let (sort, desc) = SORT.get();
    if sort != 0 {
        ROWS.with_borrow(|rows| {
            indices.sort_by_cached_key(|&i| {
                normalize(if sort == SORT_CODE {
                    &rows[i].0
                } else {
                    &rows[i].1
                })
            });
        });
        if desc {
            indices.reverse();
        }
    }
    MATCHES.with(|m| m.replace(indices));
    OFFSET.set(OFFSET.get().min(count().saturating_sub(VISIBLE)));
}
fn index(visible: usize) -> Option<usize> {
    MATCHES.with(|m| m.borrow().get(OFFSET.get() + visible).copied())
}
pub fn is_value(id: i32) -> bool {
    field(id) && id % 2 == 1
}
fn original() -> Rows {
    settings::macros()
        .lines()
        .filter_map(|s| s.split_once('='))
        .map(|(a, b)| (a.into(), b.into()))
        .collect()
}
unsafe fn display(h: HWND) {
    LOADING.set(true);
    for i in 0..VISIBLE {
        let row = index(i)
            .and_then(|idx| ROWS.with(|r| r.borrow().get(idx).cloned()))
            .unwrap_or_default();
        for (col, s) in [row.0, row.1].iter().enumerate() {
            SetWindowTextW(
                GetDlgItem(h, TABLE + (2 * i + col) as i32),
                wide(s).as_ptr(),
            );
        }
    }
    if panels::PAGE.get() == EXPANSIONS {
        for id in (TABLE..=END).chain([CLEAR_SEARCH, SCROLL]) {
            ShowWindow(
                GetDlgItem(h, id),
                if visible(id) { SW_SHOWNA } else { SW_HIDE },
            );
        }
    }
    scrollbar::update(GetDlgItem(h, SCROLL), count(), VISIBLE, OFFSET.get());
    LOADING.set(false);
    InvalidateRect(h, &view::area(19, 112, 562, 434), 0);
}
unsafe fn read(h: HWND, id: i32) -> String {
    let mut buf = [0u16; 128];
    let n = GetWindowTextW(GetDlgItem(h, id), buf.as_mut_ptr(), 128);
    String::from_utf16_lossy(&buf[..n as usize]).trim().into()
}
unsafe fn capture(h: HWND) {
    for i in 0..VISIBLE {
        if let Some(idx) = index(i) {
            let id = TABLE + 2 * i as i32;
            let row = (read(h, id), read(h, id + 1));
            ROWS.with(|r| r.borrow_mut()[idx] = row);
        }
    }
}
unsafe fn clear_query(h: HWND) {
    reset();
    LOADING.set(true);
    SetWindowTextW(GetDlgItem(h, SEARCH), w!(""));
    LOADING.set(false);
    FILTER.with(|f| f.borrow_mut().clear());
    OFFSET.set(0);
    WHEEL.set(0);
}
pub unsafe fn search(h: HWND) {
    if LOADING.get() {
        return;
    }
    capture(h);
    FILTER.with(|f| f.replace(normalize(&read(h, SEARCH))));
    OFFSET.set(0);
    WHEEL.set(0);
    index_rows();
    display(h);
}
unsafe fn reset_table(h: HWND) {
    DIRTY.set(false);
    status(h, "");
    let rows = original();
    COMMITTED.with(|v| v.replace(rows.clone()));
    ROWS.with(|r| r.replace(rows));
    clear_query(h);
    index_rows();
    display(h);
}
pub unsafe fn edit_row(h: HWND, slot: Option<usize>) {
    flush(h);
    capture(h);
    let idx = match slot {
        Some(i) => {
            let Some(n) = index(i) else {
                return;
            };
            n
        }
        None => total(),
    };
    let mut pair = ROWS.with_borrow(|v| v.get(idx).cloned().unwrap_or_default());
    while popup::expansion(h, &mut pair, slot.is_none()) {
        let mut next = ROWS.with_borrow(Clone::clone);
        if idx == next.len() {
            next.push(pair.clone());
        } else {
            next[idx] = pair.clone();
        }
        let text = next
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\r\n");
        if pair.0.is_empty()
            || pair.0.contains(['=', '\r', '\n'])
            || pair.1.is_empty()
            || pair.1.contains(['\r', '\n'])
        {
            notice(
                h,
                ui(
                    "Điền mã và nội dung trên một dòng.",
                    "Complete both fields using a single line.",
                ),
            );
        } else if let Err(e) = typing::validate_localized(&text, english_ui()) {
            notice(h, &e);
        } else if !settings::save_macros(&text) {
            notice(
                h,
                ui(
                    "Không lưu được bảng gõ tắt.",
                    "Could not save text expansions.",
                ),
            );
        } else {
            COMMITTED.set(next.clone());
            ROWS.set(next);
            DIRTY.set(false);
            if slot.is_none() {
                clear_query(h);
            }
            index_rows();
            if let Some(at) = MATCHES.with_borrow(|v| v.iter().position(|&i| i == idx)) {
                OFFSET.set(OFFSET.get().min(at).max((at + 1).saturating_sub(VISIBLE)));
            }
            display(h);
            portable::changed();
            status(h, ui("Đã lưu bảng gõ tắt", "Text expansions saved"));
            break;
        }
        if cfg!(test) {
            break;
        }
    }
}
unsafe fn navigate(h: HWND, id: i32) {
    capture(h);
    {
        let Some(idx) = index((id - DROP) as usize) else {
            return;
        };
        let (code, value) = ROWS.with(|r| r.borrow()[idx].clone());
        let saved = COMMITTED.with(|r| r.borrow().get(idx).cloned().unwrap_or_default());
        let body = if code.is_empty() && value.is_empty() && saved.0.is_empty() {
            ui("Bỏ hàng trống này?", "Discard this empty row?").to_string()
        } else {
            let code = if code.is_empty() { &saved.0 } else { &code };
            let value = if value.is_empty() { &saved.1 } else { &value };
            let code = if code.is_empty() {
                ui("(chưa có mã)", "(no shortcut)")
            } else {
                code
            };
            let value = if value.is_empty() {
                ui("(chưa có nội dung)", "(no replacement)")
            } else {
                value
            };
            ui_format!(
                "“{code}”  →  “{value}”\n\nSau khi xóa, bạn không thể hoàn tác.",
                "“{code}”  →  “{value}”\n\nThis action cannot be undone."
            )
        };
        if !popup::confirm_delete(h, &body) {
            return;
        }
        ROWS.with(|r| r.borrow_mut().remove(idx));
        COMMITTED.with(|r| {
            let mut saved = r.borrow_mut();
            if idx < saved.len() {
                saved.remove(idx);
            }
        });
        index_rows();
        display(h);
        dirty(h);
        flush(h);
        SetFocus(GetDlgItem(h, if count() == 0 { SEARCH } else { TABLE }));
    }
}
pub(super) unsafe fn move_to(h: HWND, position: usize) {
    let next = position.min(count().saturating_sub(VISIBLE));
    if OFFSET.get() == next {
        return;
    }
    flush(h);
    capture(h);
    let focus = GetDlgCtrlID(GetFocus());
    if (TABLE..=END).contains(&focus) {
        SetFocus(GetDlgItem(h, SEARCH));
    }
    OFFSET.set(next);
    display(h);
}
pub unsafe fn scroll(h: HWND, w: usize) {
    let offset = OFFSET.get();
    let pos = match (w & 0xffff) as i32 {
        SB_LINEUP => offset.saturating_sub(1),
        SB_LINEDOWN => offset + 1,
        SB_PAGEUP => offset.saturating_sub(VISIBLE),
        SB_PAGEDOWN => offset + VISIBLE,
        SB_THUMBPOSITION | SB_THUMBTRACK => (w >> 16) & 0xffff,
        SB_TOP => 0,
        SB_BOTTOM => count(),
        _ => return,
    };
    move_to(h, pos);
}
pub unsafe fn wheel(h: HWND, w: usize) {
    let delta = WHEEL.get() + (w >> 16) as i16 as i32;
    WHEEL.set(delta % 120);
    move_to(
        h,
        OFFSET.get().saturating_add_signed(-(delta / 120) as isize),
    );
}
pub const TIMER: usize = 3001;
thread_local! {
    static LOADING:Cell<bool>=const{Cell::new(false)};
    static DIRTY:Cell<bool>=const{Cell::new(false)};
    pub static STATUS:RefCell<String>=const{RefCell::new(String::new())};
}
unsafe fn status(h: HWND, msg: &str) {
    STATUS.with(|s| s.replace(msg.into()));
    InvalidateRect(h, &view::area(20, 550, 420, 42), 0);
}
pub unsafe fn dirty(h: HWND) {
    if !LOADING.get() {
        DIRTY.set(true);
        SetTimer(h, TIMER, 350, None);
    }
}
pub fn pending() -> bool {
    DIRTY.get()
}
pub unsafe fn flush(h: HWND) {
    KillTimer(h, TIMER);
    if !DIRTY.get() || LOADING.get() {
        return;
    }
    match autosave(h) {
        Ok(()) => {
            DIRTY.set(false);
            status(h, ui("Đã tự lưu bảng gõ tắt", "Text expansions saved"));
        }
        Err(e) => {
            status(h, &e);
        }
    }
}
pub const BACKUP: i32 = 302;
pub const RESTORE: i32 = 303;
pub const UPDATE: i32 = 304;
pub const REMOVE: i32 = 305;
pub const WIPE: i32 = 306;
pub const FORGET: i32 = 307;
thread_local! {pub static SMALL:Cell<HFONT>=const{Cell::new(null_mut())};}
pub unsafe fn create(h: HWND) {
    if !GetDlgItem(h, TABLE).is_null() {
        return;
    }
    for (id, x, y, w, ht) in [
        (panels::APPEARANCE, 20, 119, 190, 40),
        (panels::INPUT, 20, 166, 190, 40),
        (panels::PERSONALIZE, 20, 213, 190, 40),
        (panels::SYSTEM, 20, 260, 190, 40),
        (panels::DATA, 20, 307, 190, 40),
        (LANGUAGE, 416, 178, 162, 34),
        (LIGHT, 243, 289, 333, 43),
        (DARK, 243, 342, 333, 43),
        (SYSTEM_THEME, 243, 395, 333, 43),
        (assist::ABBR, 243, 159, 333, 46),
        (assist::SPELL, 243, 207, 333, 46),
        (assist::ACCENTS, 243, 255, 333, 46),
        (assist::PREDICT, 243, 303, 333, 46),
        (assist::CAPS, 243, 351, 333, 46),
        (assist::JOINED, 243, 399, 333, 46),
        (assist::ESC, 243, 447, 333, 46),
        (panels::TO_TABLE, 243, 498, 190, 36),
        (assist::PERSONAL, 243, 169, 333, 46),
        (FORGET, 243, 358, 333, 38),
        (LOGIN, 243, 169, 333, 46),
        (TRAY_LOGIN, 243, 169, 333, 46),
        (ADMIN, 243, 274, 333, 46),
        (REMOVE, 243, 423, 333, 38),
        (CLEAR_SEARCH, 261, 118, 29, 28),
        (IMPORT, 304, 115, 76, 35),
        (EXPORT, 388, 115, 76, 35),
        (ADD, 472, 115, 106, 35),
        (SORT_CODE, 30, 196, 124, 33),
        (SORT_VALUE, 157, 196, 388, 33),
        (GITHUB, 445, 166, 131, 36),
        (BACKUP, 243, 226, 162, 37),
        (RESTORE, 414, 226, 162, 37),
        (AUTO_BACKUP, 243, 271, 333, 40),
        (AUTO, 243, 353, 333, 40),
        (UPDATE, 243, 400, 333, 37),
        (WIPE, 243, 477, 333, 37),
    ] {
        view::make_button(h, id, x, y, w, ht, false);
    }

    let search = CreateWindowExW(
        0,
        w!("EDIT"),
        w!(""),
        WS_TABSTOP | WS_CHILD | (ES_AUTOHSCROLL | ES_MULTILINE) as u32,
        view::px(58),
        view::px(123),
        view::px(200),
        view::px(20),
        h,
        SEARCH as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    attach_edit(search, 80);
    scrollbar::create(h, SCROLL, 558, 232, 305);
    for i in 0..VISIBLE as i32 {
        let y = 230 + 28 * i;
        for (id, x, width, limit) in [
            (TABLE + 2 * i, 40, 116, 16),
            (TABLE + 2 * i + 1, 166, 337, 60),
        ] {
            let edit = CreateWindowExW(
                0,
                w!("EDIT"),
                w!(""),
                WS_TABSTOP | WS_CHILD | (ES_MULTILINE | ES_AUTOHSCROLL) as u32,
                view::px(x),
                view::px(y + 4),
                view::px(width),
                view::px(20),
                h,
                id as HMENU,
                GetModuleHandleW(null()),
                null(),
            );
            SendMessageW(edit, WM_SETFONT, SMALL.get() as usize, 1);
            SendMessageW(edit, EM_SETLIMITTEXT, limit, 0);
            ImmAssociateContextEx(edit, null_mut(), 0);
            SetWindowSubclass(edit, Some(table_proc), 2, 0);
            SetWindowSubclass(edit, Some(popup::context), 7, 0);
        }
        view::make_button(h, DROP + i, 517, y + 1, 38, 25, false);
    }
    reset_table(h);
}
pub(super) unsafe fn attach_edit(edit: HWND, limit: usize) {
    if SMALL.get().is_null() {
        SMALL.set(view::font(15, false));
    }
    SendMessageW(edit, WM_SETFONT, SMALL.get() as _, 1);
    SendMessageW(edit, EM_SETLIMITTEXT, limit, 0);
    SetWindowSubclass(edit, Some(table_proc), 2, 0);
    SetWindowSubclass(edit, Some(popup::context), 7, 0);
    ImmAssociateContextEx(edit, null_mut(), 0);
}
unsafe extern "system" fn table_proc(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    let id = GetDlgCtrlID(h);
    if matches!(msg, WM_PAINT | WM_PRINTCLIENT)
        && matches!(id, SEARCH | panels::HELP_SEARCH)
        && GetWindowTextLengthW(h) == 0
        && GetFocus() != h
    {
        let result = DefSubclassProc(h, msg, w, l);
        let dc = if msg == WM_PAINT { GetDC(h) } else { w as HDC };
        if !dc.is_null() {
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let hint = if id == SEARCH {
                ui("Tìm mã hoặc nội dung", "Search expansions")
            } else {
                ui("Tìm hướng dẫn", "Search guide")
            };
            view::text(dc, hint, r, 14, false, view::MUTED, DT_END_ELLIPSIS);
            if msg == WM_PAINT {
                ReleaseDC(h, dc);
            }
        }
        return result;
    }
    if matches!(msg, WM_SETFOCUS | WM_KILLFOCUS) && matches!(id, SEARCH | panels::HELP_SEARCH) {
        InvalidateRect(h, null(), 1);
    }
    if msg == WM_MOUSEWHEEL {
        if id == panels::HELP_SEARCH {
            panels::help_wheel(GetParent(h), w);
        } else if field(id) {
            wheel(GetParent(h), w);
        }
        return 0;
    }
    // A filter refresh repopulates the visible rows synchronously while the
    // search box is composing a word. Keep its Telex/VNI history intact.
    if msg == WM_SETTEXT && LOADING.get() {
        return DefSubclassProc(h, msg, w, l);
    }
    if msg == WM_CHAR && matches!(w, 10 | 13) {
        return 0;
    }
    if msg == WM_CHAR && !panels::held(VK_CONTROL) && !panels::held(VK_MENU) {
        let ch = char::from_u32(w as u32).unwrap_or_default();
        if VIET.get() && input_key(ch, l) && transform(h, ch) {
            return 0;
        }
        reset();
    }
    if matches!(
        msg,
        WM_LBUTTONDOWN | WM_KILLFOCUS | WM_SETFOCUS | WM_SETTEXT | WM_PASTE | WM_CUT | WM_UNDO
    ) || (msg == WM_KEYDOWN && matches!(w, 33..=40 | 46))
    {
        reset();
    }
    let result = DefSubclassProc(h, msg, w, l);
    if msg == WM_LBUTTONUP && row_field(id) && selection(h).0 == selection(h).1 {
        edit_row(GetParent(h), Some(((id - TABLE) / 2) as usize));
    }
    if msg == WM_SETTEXT && id == panels::HELP_SEARCH {
        panels::filter_help(GetParent(h));
    }
    if msg == WM_SETTEXT && field(id) {
        if GetDlgCtrlID(h) == SEARCH {
            search(GetParent(h));
        } else {
            dirty(GetParent(h));
        }
    }
    result
}
unsafe fn table(h: HWND) -> String {
    capture(h);
    ROWS.with(|r| {
        r.borrow()
            .iter()
            .filter(|(a, b)| !a.is_empty() || !b.is_empty())
            .map(|(a, b)| format!("{a}={b}"))
            .collect::<Vec<_>>()
            .join("\r\n")
    })
}
pub unsafe fn reload(h: HWND) {
    language_changed(h);
    reset_table(h);
    reset();
    assist::forget();
    assist::sync(GetDlgItem(h, EDIT));
    panels::tips(h);
    refresh(h);
    RedrawWindow(h, null(), null_mut(), RDW_ALLCHILDREN | RDW_INVALIDATE);
}
unsafe fn confirm(h: HWND, s: &str) -> bool {
    popup::confirm(h, ui("Xác nhận", "Confirm"), s, ui("Tiếp tục", "Continue"))
}
pub(super) unsafe fn checked(h: HWND) -> Result<String, String> {
    let text = table(h);
    if ROWS.with(|r| {
        r.borrow()
            .iter()
            .enumerate()
            .any(|(i, (a, b))| a.is_empty() && b.is_empty() && has_saved(i))
    }) {
        return Err(ui(
            "Điền lại hàng đã xóa trắng hoặc bấm Xóa để xác nhận.",
            "Refill the cleared row or click Delete to confirm.",
        )
        .into());
    }
    if ROWS.with(|r| r.borrow().iter().any(|(k, _)| k.contains('='))) {
        return Err(ui(
            "Mã chỉ gồm chữ cái, có thể có dấu. Ví dụ đc.",
            "Use letters only, including Vietnamese letters such as đ.",
        )
        .into());
    }
    if text
        .lines()
        .filter_map(|s| s.split_once('='))
        .any(|(a, b)| a.is_empty() || b.is_empty())
    {
        return Err(ui(
            "Điền cả mã và nội dung để tự lưu, hoặc bấm Xóa để bỏ hàng.",
            "Complete both fields to save or select Delete to remove the row.",
        )
        .into());
    }
    typing::validate_localized(&text, english_ui())?;
    Ok(text)
}
// Retain the last valid value for a half-edited row. Other rows can
// still be saved, including deletion while another row is incomplete.
fn has_saved(i: usize) -> bool {
    COMMITTED.with(|r| r.borrow().get(i).is_some_and(|(code, _)| !code.is_empty()))
}
unsafe fn autosave(h: HWND) -> Result<(), String> {
    capture(h);
    let mut next = ROWS.with(|v| v.borrow().clone());
    let mut pending = false;
    for (i, row) in next.iter_mut().enumerate() {
        if row.0.is_empty() && row.1.is_empty() && !has_saved(i) {
            continue;
        }
        if row.0.contains('=')
            || row.0.contains(['\r', '\n'])
            || row.1.contains(['\r', '\n'])
            || typing::validate(&format!("{}={}", row.0, row.1)).is_err()
        {
            pending = true;
            *row = COMMITTED.with(|v| v.borrow().get(i).cloned().unwrap_or_default());
        }
    }
    let text = next
        .iter()
        .filter(|(k, _)| !k.is_empty())
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("\r\n");
    typing::validate_localized(&text, english_ui())?;
    if settings::macros() != text {
        if !settings::save_macros(&text) {
            return Err(ui(
                "Không lưu được bảng gõ tắt.",
                "Could not save text expansions.",
            )
            .into());
        }
        portable::changed();
    }
    COMMITTED.with(|v| v.replace(next));
    if pending {
        return Err(ui(
            "Kiểm tra các hàng còn thiếu mã hoặc nội dung.",
            "Check rows with a missing shortcut or replacement.",
        )
        .into());
    }
    Ok(())
}
pub(super) unsafe fn save(h: HWND) -> Result<(), String> {
    let text = checked(h)?;
    if settings::macros() != text && !settings::save_macros(&text) {
        return Err(ui(
            "Không lưu được bảng gõ tắt.",
            "Could not save text expansions.",
        )
        .into());
    }
    portable::changed();
    Ok(())
}
const THEMES: [u32; 3] = [0, smart::DARK, smart::SYSTEM_THEME];
pub fn theme_names() -> [&'static str; 3] {
    [
        ui("Sáng", "Light"),
        ui("Tối", "Dark"),
        ui("Theo hệ thống", "System"),
    ]
}
pub fn theme_index() -> usize {
    let flags = assist::FLAGS.get();
    if flags & smart::SYSTEM_THEME != 0 {
        2
    } else {
        usize::from(flags & smart::DARK != 0)
    }
}

unsafe fn select_preference(h: HWND, id: i32) -> Result<(), String> {
    let (names, current, mask, values): (&[&str], usize, u32, &[u32]) = if id == LANGUAGE {
        (
            &["Tiếng Việt", "English"],
            usize::from(english_ui()),
            smart::UI_EN,
            &[0, smart::UI_EN],
        )
    } else {
        (&theme_names(), theme_index(), smart::THEME_MASK, &THEMES)
    };
    let mut r = RECT::default();
    if GetWindowRect(GetDlgItem(h, if id == THEME { LIGHT } else { id }), &mut r) == 0 {
        return Ok(());
    }
    let items = names.iter().map(|name| (*name, 0)).collect::<Vec<_>>();
    let choice = flyout::show(h, r.right, r.bottom + view::px(4), &items, Some(current));
    let Some(index) = choice.filter(|&i| i != current && i < values.len()) else {
        return Ok(());
    };
    set_preference(h, id, mask, values[index])
}
unsafe fn set_preference(h: HWND, id: i32, mask: u32, value: u32) -> Result<(), String> {
    let flags = (assist::FLAGS.get() & !mask) | value;
    if !settings::write(flags) {
        return Err(ui(
            "Không lưu được tùy chọn giao diện.",
            "Could not save the appearance preference.",
        )
        .into());
    }
    assist::FLAGS.set(flags);
    if id == LANGUAGE {
        language_changed(h);
    } else {
        view::apply_theme(h);
        panels::tips(h);
    }
    Ok(())
}
pub unsafe fn run(h: HWND, id: i32) -> Result<(), String> {
    match id{
        SORT_CODE|SORT_VALUE=>{
            capture(h);let (old,descending)=SORT.get();
            SORT.set((id,id==old && !descending));
            OFFSET.set(0);index_rows();display(h);
            RedrawWindow(h,null(),null_mut(),RDW_INVALIDATE|RDW_ALLCHILDREN);
        }
        ADD=>edit_row(h,None),
        DROP..=END=>navigate(h,id),
        LIGHT..=SYSTEM_THEME=>set_preference(h,THEME,smart::THEME_MASK,THEMES[(id-LIGHT)as usize])?,
        QUICK_THEME=>set_preference(h,THEME,smart::THEME_MASK,if view::dark(){0}else{smart::DARK})?,
        CLEAR_SEARCH=>{SetWindowTextW(GetDlgItem(h,SEARCH),w!(""));SetFocus(GetDlgItem(h,SEARCH));},
        IMPORT=>{if let Some(text)=transfer::import_txt(h)?{
            let rows=text.lines().filter_map(|s|s.split_once('=')).map(|(a,b)|(a.into(),b.into())).collect();
            ROWS.with(|r|r.replace(rows)); clear_query(h); index_rows(); display(h);dirty(h);flush(h);
        }}
        EXPORT=>transfer::export_txt(h,&checked(h)?)?,
        BACKUP=>{
            if !GetDlgItem(h,TABLE).is_null(){save(h)?;}
            if confirm(h,ui("Tệp .gvbackup chứa thiết lập, phím tắt, bảng gõ tắt và số lần chọn gợi ý. Tệp không mã hóa. Hãy lưu ở nơi riêng tư.","The .gvbackup file contains preferences, shortcuts, expansions and suggestion counts. It is unencrypted. Keep it private.")){transfer::backup(h)?;}
        }
        AUTO_BACKUP=>{
            if !transfer::auto::enabled() && !GetDlgItem(h,TABLE).is_null(){save(h)?;}
            transfer::auto::toggle(h)?;
        }
        RESTORE=>transfer::restore(h)?,
        LANGUAGE|THEME=>select_preference(h,id)?,
        LOGIN|TRAY_LOGIN=>{
            use startup::Mode::*;
            let previous=startup::load();
            let target=if id==LOGIN{Portable}else{Tray};
            if previous==target{startup::change(h,Off);}
            else if target==Tray || popup::confirm(h,ui("Portable cùng Windows","Portable at sign-in"),ui("Khi đăng nhập, Gõ Việt sẽ chạy ở khay, tự chuyển sang ENG (US) và bật gõ tiếng Việt trong ô nhập tương thích. Không đổi bàn phím mặc định của Windows.","At sign-in, Gõ Việt will run in the tray, switch to ENG (US) and enable Vietnamese in compatible fields. Your default Windows keyboard stays unchanged."),ui("Bật","Enable")){
                startup::change(h,target);
            }
        }
        AUTO=>updater::toggle(h)?,
        ADMIN=>startup::toggle_admin(h)?,
        UPDATE=>updater::check(h),
        GITHUB=>relaunch::open_project(h).map_err(|_|ui_format!(
            "Không mở được trình duyệt. Bạn có thể truy cập {PROJECT_URL}",
            "Could not open your browser. Visit {PROJECT_URL}"
        ))?,
        REMOVE=>{
            if setup::installed(){super::command(h,INSTALL);}
            else if !setup::offer_cleanup(h){notice(h,ui("Đã kiểm tra. Windows không còn đăng ký bộ gõ hay tệp DLL của Gõ Việt trong Program Files\\GoViet. Để bỏ bản chạy trực tiếp, xóa thiết lập nếu muốn, thoát ứng dụng từ khay rồi xóa tệp GoViet.exe.","Checked. No Gõ Việt registration or input method DLLs remain in Program Files\\GoViet. To remove the portable app, reset your settings if desired, exit from the tray, then delete GoViet.exe."));}
        }
        FORGET=>{
            if confirm(h,ui("Xóa số lần chọn gợi ý đã lưu trên tài khoản này? Nếu bật sao lưu tự động, tệp đó cũng sẽ được cập nhật.","Clear saved suggestion counts for this account? If enabled, the automatic backup will also be updated.")){
                if !settings::save_counts(&vec![0;smart::dictionary_len()]){return Err(ui("Chưa xóa được dữ liệu.","Could not clear the data.").into())}
                assist::sync(GetDlgItem(h,EDIT));
                notice(h,ui("Đã xóa dữ liệu cá nhân hóa. Tắt Học từ gợi ý đã chọn để ngừng học.","Learned data cleared. Turn off Learn from my choices to stop collecting counts."));
            }
        }
        WIPE if confirm(h,ui("Xóa tùy chọn, quyền quản trị khi mở, khởi động cùng Windows, phím tắt, bảng gõ tắt và dữ liệu học của tài khoản này, kể cả bảng chưa lưu? Bản nháp, tệp sao lưu và bộ gõ Windows vẫn được giữ.","Reset preferences, administrator prompts, shortcuts, text expansions, startup and learned data, including unsaved rows? Your draft, backups and installed Windows input method will be kept."))=>{
                if !startup::save(startup::Mode::Off)||!settings::clear(){return Err(ui("Chưa xóa hết thiết lập. Hãy kiểm tra quyền ghi.","Some settings could not be cleared. Check write permissions.").into())}
                assist::FLAGS.set(smart::DEFAULTS);
                transfer::auto::reset(h);
                updater::reset(h);
                panels::BINDINGS.set(shortcuts::DEFAULT);
        mode_key::sync(h);
                reload(h);
                notice(h,ui("Đã xóa dữ liệu riêng và khôi phục mặc định.","Personal data cleared and defaults restored."));
        }
        _=>{}
    }
    Ok(())
}
pub unsafe fn reload_status(h: HWND) {
    startup::sync_install(h, false);
    let remove = GetDlgItem(h, REMOVE);
    if !remove.is_null() {
        SetWindowTextW(remove, wide(view::caption(REMOVE)).as_ptr());
    }
}
