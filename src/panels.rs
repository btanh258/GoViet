use super::*;
use shortcuts as key;
pub const TOPIC: i32 = 200;
pub const TOPIC_END: i32 = TOPIC + guide::TOPICS.len() as i32 - 1;
pub const BIND: i32 = 250;
pub const END: i32 = BIND + key::HIDE as i32;
pub const RESET: i32 = 280;
pub const CANCEL: i32 = 281;
thread_local! {
    pub static PAGE:Cell<i32>=const{Cell::new(HOME)};
    pub static SELECTED:Cell<i32>=const{Cell::new(TOPIC)};
    pub static RECORD:Cell<Option<usize>>=const{Cell::new(None)};
    pub static BINDINGS:Cell<key::Bindings>=Cell::new(key::read());
    pub static STATUS:RefCell<String>=const{RefCell::new(String::new())};
    static TIPS_PAUSED:Cell<bool>=const{Cell::new(false)};
    static TIP_PAGE:Cell<i32>=const{Cell::new(0)};
    pub(super) static TOOLS:Cell<HWND>=const{Cell::new(null_mut())};
}
pub const APPEARANCE: i32 = 380;
pub const INPUT: i32 = 381;
pub const SYSTEM: i32 = 383;
pub const DATA: i32 = 384;
pub const TO_TABLE: i32 = 385;
pub const INPUT_HELP: i32 = 386;
pub const HELP_SEARCH: i32 = 387;
pub const TRY: i32 = 389;
const _: () = assert!(guide::TOPICS.len() <= 10, "Guide must fit on one page");
thread_local! {
 pub static SECTION:Cell<i32>=const{Cell::new(APPEARANCE)};
 static FOUND:RefCell<Vec<i32>>=RefCell::new((TOPIC..=TOPIC_END).collect());
}
pub fn ids(page: i32) -> Vec<i32> {
    use options::*;
    match page {
        OPTIONS => [APPEARANCE, INPUT, SYSTEM, DATA, TO_TABLE]
            .into_iter()
            .chain([
                assist::SPELL,
                assist::ACCENTS,
                assist::CAPS,
                assist::ABBR,
                assist::ESC,
                assist::JOINED,
            ])
            .chain([BACKUP, RESTORE, UPDATE, WIPE])
            .chain([LANGUAGE, LOGIN, AUTO, ADMIN])
            .chain(LIGHT..=STYLE)
            .collect(),
        EXPANSIONS => (SEARCH..=EXPORT)
            .chain([CLEAR_SEARCH, assist::ABBR, SORT_CODE, SORT_VALUE])
            .chain(TABLE..=options::END)
            .collect(),
        GUIDE => (TOPIC..=TOPIC_END).chain([HELP_SEARCH, TRY]).collect(),
        KEYS => (BIND + 1..=self::END).chain([RESET, CANCEL]).collect(),
        _ => (EDIT..=OPEN_SYSTEM)
            .chain([EDIT_BAR, TELEX, VNI, PORTABLE, INPUT_HELP])
            .collect(),
    }
}
pub fn shown(id: i32) -> bool {
    if !options::visible(id) {
        return false;
    }
    use options::*;
    match PAGE.get() {
        HOME if id == EDIT_BAR => scrollbar::editor_overflows(),
        OPTIONS => match id {
            APPEARANCE..=DATA => true,
            LANGUAGE | STYLE | LIGHT..=SYSTEM_THEME => SECTION.get() == APPEARANCE,
            assist::SPELL..=assist::JOINED | TO_TABLE => SECTION.get() == INPUT,
            LOGIN | ADMIN => SECTION.get() == SYSTEM,
            BACKUP | RESTORE | UPDATE | AUTO | WIPE | GITHUB | AUTO_BACKUP => SECTION.get() == DATA,
            _ => true,
        },
        GUIDE => match id {
            TOPIC..=TOPIC_END => FOUND.with_borrow(|v| v.contains(&id)),
            TRY => has_help(),
            _ => true,
        },
        _ => id != CANCEL || RECORD.get().is_some(),
    }
}
pub fn has_help() -> bool {
    FOUND.with_borrow(|v| !v.is_empty())
}

unsafe fn layout_help(h: HWND) {
    for id in TOPIC..=TOPIC_END {
        let child = GetDlgItem(h, id);
        if shown(id) {
            let i = FOUND.with_borrow(|v| v.iter().position(|&i| i == id).unwrap());
            SetWindowPos(
                child,
                null_mut(),
                view::px(22),
                view::px(161 + 38 * i as i32),
                view::px(184),
                view::px(34),
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW | SWP_NOCOPYBITS | SWP_SHOWWINDOW,
            );
        } else {
            ShowWindow(child, SW_HIDE);
        }
    }
    ShowWindow(
        GetDlgItem(h, TRY),
        if has_help() { SW_SHOWNA } else { SW_HIDE },
    );
}
pub unsafe fn filter_help(h: HWND) {
    let mut buf = [0u16; 128];
    let n = GetDlgItemTextW(h, HELP_SEARCH, buf.as_mut_ptr(), 128);
    let key = telex::fold(
        &String::from_utf16_lossy(&buf[..n as usize])
            .trim()
            .to_lowercase(),
    );
    let mut ids = Vec::new();
    for (i, t) in guide::topics().iter().enumerate() {
        if key.is_empty()
            || [t.title, t.summary, t.detail, t.example]
                .iter()
                .any(|s| telex::fold(&guide::expand(s).to_lowercase()).contains(&key))
        {
            ids.push(TOPIC + i as i32);
        }
    }
    if !key.is_empty() {
        ids.sort_by_key(|&id| {
            !telex::fold(&guide::topics()[(id - TOPIC) as usize].title.to_lowercase())
                .contains(&key)
        });
    }
    let selected = if key.is_empty() {
        ids.iter().position(|&i| i == SELECTED.get()).unwrap_or(0)
    } else {
        0
    };
    if let Some(&first) = ids.get(selected) {
        SELECTED.set(first);
    }
    FOUND.set(ids);
    layout_help(h);
    // Repaint owner-drawn rows only after the filter has moved all buttons.
    redraw_body(h);
}

pub fn label(i: usize) -> String {
    if RECORD.get() == Some(i) {
        ui("Nhấn phím…", "Press keys…").to_owned()
    } else {
        key::name(BINDINGS.get()[i])
    }
}
pub fn binding_hint(i: usize) -> String {
    let scope = if matches!(i, key::RESTORE | key::ERASE) && BINDINGS.get()[i] > 255 {
        ui("Tổ hợp cũ chỉ dùng trong Gõ Việt. Bên ngoài dùng Esc để khôi phục, Backspace để gỡ dấu.","Legacy combination works in Gõ Việt only. Outside, use Esc to restore and Backspace to remove accents.")
    } else if i <= key::ERASE || i == key::MODE {
        ui(
            "Dùng trong ô thử và các ô nhập tương thích khi bật Bộ gõ.",
            "Works in the editor and in compatible fields while Typing is on.",
        )
    } else {
        ui(
            "Chỉ dùng trong cửa sổ Gõ Việt.",
            "Available in the Gõ Việt window only.",
        )
    };
    ui_format!(
        "{} • {}. {} Bấm để đổi. Mặc định là {}.",
        "{} • {}. {} Click to change. Default is {}.",
        action_label(i),
        label(i),
        scope,
        key::name(key::DEFAULT[i])
    )
}
unsafe fn page_controls(h: HWND, page: i32) {
    if matches!(page, OPTIONS | EXPANSIONS) {
        options::create(h, page);
        if page == OPTIONS && SECTION.get() == SYSTEM {
            startup::load();
        }
        let (x, y, w, ht) = if page == EXPANSIONS {
            (23, 155, 104, 36)
        } else {
            (243, 159, 333, 46)
        };
        let (x, w) = view::switch_bounds(x, w);
        // The shared toggle precedes the other options in the tab order
        // regardless of which page was created first.
        let toggle = GetDlgItem(h, assist::ABBR);
        let first = if page == EXPANSIONS {
            options::CLEAR_SEARCH
        } else {
            assist::SPELL
        };
        let previous = GetWindow(GetDlgItem(h, first), GW_HWNDPREV);
        SetWindowPos(
            toggle,
            previous,
            view::px(x),
            view::px(y),
            view::px(w),
            view::px(ht),
            SWP_NOACTIVATE | SWP_NOREDRAW | if previous == toggle { SWP_NOZORDER } else { 0 },
        );
        return;
    }
    if page == GUIDE && GetDlgItem(h, HELP_SEARCH).is_null() {
        let edit = CreateWindowExW(
            0,
            w!("EDIT"),
            w!(""),
            WS_CHILD | WS_TABSTOP | (ES_AUTOHSCROLL | ES_MULTILINE) as u32,
            view::px(56),
            view::px(123),
            view::px(156),
            view::px(21),
            h,
            HELP_SEARCH as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        options::attach_edit(edit, 80);
    }
    for id in ids(page) {
        if !GetDlgItem(h, id).is_null() {
            continue;
        }
        let (x, y, w, ht) = match id {
            TOPIC..=TOPIC_END => (22, 161 + 38 * (id - TOPIC), 184, 34),
            TRY => (247, 504, 163, 34),
            BIND..=END => {
                let i = id - BIND;
                match i {
                    8 => (22, 149, 268, 34),
                    1..=2 => (22, 149 + 36 * i, 268, 34),
                    3..=7 => (22, 309 + 36 * (i - 3), 268, 34),
                    9..=14 => (310, 149 + 44 * (i - 9), 268, 39),
                    _ => continue,
                }
            }
            RESET => (428, 517, 150, 29),
            CANCEL => (340, 517, 83, 29),
            _ => continue,
        };
        view::make_button(h, id, x, y, w, ht, false);
    }
}
pub(super) unsafe fn release_tips() {
    TIP_PAGE.set(0);
    let old = TOOLS.replace(null_mut());
    if !old.is_null() {
        DestroyWindow(old);
    }
}
pub unsafe fn pause_tips() {
    TIPS_PAUSED.set(true);
    release_tips();
}
// Rebuild off-screen pages through page_controls on their next use.
// Keep the editor, the active page and the shared expansion switch alive.
pub(super) unsafe fn discard_hidden_pages(h: HWND) {
    if IsWindowVisible(h) != 0 || !TIPS_PAUSED.get() {
        return;
    }
    for page in [KEYS, GUIDE, OPTIONS, EXPANSIONS] {
        if PAGE.get() == page || (page == EXPANSIONS && !options::can_discard_table(h)) {
            continue;
        }
        for id in ids(page) {
            if id == assist::ABBR || id == HELP_SEARCH {
                continue;
            }
            let child = GetDlgItem(h, id);
            if !child.is_null() {
                DestroyWindow(child);
            }
        }
        if page == EXPANSIONS {
            options::discard_table_data();
        }
    }
}
pub unsafe fn resume_tips(h: HWND) {
    if TIPS_PAUSED.replace(false) {
        tips(h);
    }
}
pub unsafe fn tips(h: HWND) {
    if TRAY_ONLY.get() || TIPS_PAUSED.get() {
        return;
    }
    let mut tt = TOOLS.get();
    if tt.is_null() {
        tt = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            TOOLTIPS_CLASSW,
            null(),
            WS_POPUP | TTS_ALWAYSTIP | TTS_NOPREFIX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            h,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if tt.is_null() {
            return;
        }
        TOOLS.set(tt);
        SetWindowTheme(tt, w!(""), w!(""));
    } else {
        SendMessageW(tt, TTM_POP, 0, 0);
    }
    // Window-backed tools can remain registered while a child is hidden.
    // The chart is a rectangle on the parent, so remove it on leaving Home.
    let old = TIP_PAGE.replace(PAGE.get());
    let changed = old != PAGE.get();
    if changed && old == HOME {
        let info = TTTOOLINFOW {
            cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32,
            hwnd: h,
            uFlags: TTF_SUBCLASS,
            uId: 1,
            ..Default::default()
        };
        SendMessageW(tt, TTM_DELTOOLW, 0, &info as *const _ as isize);
    }
    SendMessageW(tt, TTM_SETTIPBKCOLOR, view::surface(view::BG) as usize, 0);
    SendMessageW(tt, TTM_SETTIPTEXTCOLOR, view::ink(view::INK) as usize, 0);
    let margin = view::area(8, 6, 0, 0);
    SendMessageW(tt, TTM_SETMARGIN, 0, &margin as *const _ as isize);
    SendMessageW(tt, TTM_SETMAXTIPWIDTH, 0, view::px(346) as isize);
    SendMessageW(tt, TTM_SETDELAYTIME, TTDT_AUTOPOP as usize, 15000);
    SendMessageW(tt, TTM_SETDELAYTIME, TTDT_INITIAL as usize, 420);
    for id in ids(PAGE.get()).into_iter().chain(TABS).chain([HIDE]) {
        let target = GetDlgItem(h, id);
        if target.is_null() {
            continue;
        }
        let tip = guide::hint(id);
        debug_assert!(!tip.is_empty(), "Missing help for {id}");
        let mut text = wide(&tip);
        // TOOLINFO V2 is accepted by both the stock and themed common controls.
        let info = TTTOOLINFOW {
            cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32,
            uFlags: TTF_IDISHWND | TTF_SUBCLASS,
            hwnd: h,
            uId: target as usize,
            lpszText: text.as_mut_ptr(),
            ..Default::default()
        };
        let mut query = TTTOOLINFOW {
            lpszText: null_mut(),
            ..info
        };
        let registered = SendMessageW(tt, TTM_GETTOOLINFOW, 0, &mut query as *mut _ as isize) != 0;
        SendMessageW(
            tt,
            if registered {
                TTM_UPDATETIPTEXTW
            } else {
                TTM_ADDTOOLW
            },
            0,
            &info as *const _ as isize,
        );
    }
    if PAGE.get() == HOME {
        let (id, rect, tip) = (
            1,
            view::area(22, 430, 556, 66),
            if vni() {
                ui("Dùng hàng số trên. Ví dụ đay + 6 → đây, day + 9 → đay, uu7 → ưu. Bàn phím số bên phải luôn nhập số.","Use the top row. Try đay + 6 → đây, day + 9 → đay or uu7 → ưu. The numeric keypad always enters numbers.")
            } else {
                ui("Đặt con trỏ trong từ rồi nhấn phím dấu để sửa. Ví dụ, đay + a → đây, day + d → đay, uuw → ưu.","Place the caret in a word and press a tone key. Try đay + a → đây, day + d → đay or uuw → ưu.")
            },
        );
        {
            let mut text = wide(&guide::expand(tip));
            let info = TTTOOLINFOW {
                cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32,
                hwnd: h,
                uFlags: TTF_SUBCLASS,
                uId: id,
                rect,
                lpszText: text.as_mut_ptr(),
                ..Default::default()
            };
            SendMessageW(
                tt,
                if changed {
                    TTM_ADDTOOLW
                } else {
                    TTM_UPDATETIPTEXTW
                },
                0,
                &info as *const _ as isize,
            );
            if !changed {
                SendMessageW(tt, TTM_NEWTOOLRECTW, 0, &info as *const _ as isize);
            }
        }
    }
}
unsafe fn redraw_body(h: HWND) {
    // The title artwork and five tab backgrounds do not change with the page.
    let body = view::area(0, 108, 600, 486);
    RedrawWindow(h, &body, null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
}
unsafe fn renew(h: HWND, msg: &str) {
    STATUS.with(|s| s.replace(msg.into()));
    if PAGE.get() == KEYS {
        for i in key::RESTORE..=key::HIDE {
            let control = GetDlgItem(h, BIND + i as i32);
            // Setting unchanged text still makes a native button repaint.
            let caption = wide(&format!("{}  {}", action_label(i), label(i)));
            let mut old = [0u16; 160];
            let len = GetWindowTextW(control, old.as_mut_ptr(), old.len() as i32) as usize;
            if len + 1 >= old.len() || old[..=len] != caption[..] {
                SetWindowTextW(control, caption.as_ptr());
            }
        }
        ShowWindow(
            GetDlgItem(h, CANCEL),
            if RECORD.get().is_some() {
                SW_SHOWNA
            } else {
                SW_HIDE
            },
        );
    }
    redraw_body(h);
}
pub unsafe fn open(h: HWND, page: i32) {
    RECORD.set(None);
    if PAGE.get() == EXPANSIONS {
        options::flush(h);
    }
    let old = PAGE.replace(page);
    if old == HOME && page != HOME {
        view::fade::suspend(h);
    }
    if old == EXPANSIONS && page != old {
        options::clear_hover();
    }
    if old != page || page == OPTIONS {
        let visible = IsWindowVisible(h) != 0;
        if visible {
            SendMessageW(h, WM_SETREDRAW, 0, 0);
        }
        // Shared settings navigation stays visible while switching sections.
        let section_change = old == OPTIONS && page == OPTIONS;
        let previous = ids(old);
        let next = if section_change {
            None
        } else {
            Some(ids(page))
        };
        for &id in &previous {
            if section_change && shown(id) {
                continue;
            }
            let child = GetDlgItem(h, id);
            if !child.is_null() && GetWindowLongW(child, GWL_STYLE) as u32 & WS_VISIBLE != 0 {
                ShowWindow(child, SW_HIDE);
            }
        }
        if !section_change {
            page_controls(h, page);
        } else if SECTION.get() == SYSTEM {
            startup::load();
        }
        // Empty searches already have their final row positions. Only a
        // saved filter needs matching again (the UI language may have changed).
        let filter = page == GUIDE
            && (GetWindowTextLengthW(GetDlgItem(h, HELP_SEARCH)) != 0
                || !FOUND.with_borrow(|rows| rows.iter().copied().eq(TOPIC..=TOPIC_END)));
        for &id in next.as_ref().unwrap_or(&previous) {
            if (filter && id != HELP_SEARCH) || !shown(id) {
                continue;
            }
            let child = GetDlgItem(h, id);
            if !child.is_null() && GetWindowLongW(child, GWL_STYLE) as u32 & WS_VISIBLE == 0 {
                ShowWindow(child, SW_SHOWNA);
            }
        }
        if filter {
            filter_help(h);
        }
        if visible {
            SendMessageW(h, WM_SETREDRAW, 1, 0);
        }
    }
    if old != page {
        for tab in [old, page] {
            let button = GetDlgItem(h, tab);
            if !button.is_null() {
                InvalidateRect(button, null(), 0);
            }
        }
    }
    if old == OPTIONS && page == OPTIONS {
        // Leave the sidebar illustration and footer untouched.
        for id in [APPEARANCE, INPUT, SYSTEM, DATA] {
            let button = GetDlgItem(h, id);
            if !button.is_null() {
                InvalidateRect(button, null(), 0);
            }
        }
        RedrawWindow(
            h,
            &view::area(225, 108, 375, 442),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN,
        );
    } else {
        renew(h, "");
    }
    tips(h);
    focus(h);
}
pub unsafe fn focus(h: HWND) {
    SetFocus(GetDlgItem(
        h,
        match PAGE.get() {
            GUIDE => HELP_SEARCH,
            KEYS => BIND + key::MODE as i32,
            OPTIONS => SECTION.get(),
            EXPANSIONS => options::SEARCH,
            _ => EDIT,
        },
    ));
}
unsafe fn save(h: HWND, keys: key::Bindings, status: &str) {
    if key::save(&keys) {
        BINDINGS.set(keys);
        portable::changed();
        RECORD.set(None);
        renew(h, status);
        tips(h);
    } else {
        renew(
            h,
            ui(
                "Chưa lưu được. Kiểm tra quyền ghi cấu hình của tài khoản.",
                "Could not save. Check write permissions for this account.",
            ),
        )
    }
}
pub unsafe fn command(h: HWND, id: i32) {
    // Direct navigation back to the active page only restores keyboard focus.
    // Keep the normal path when a click ends recording or clears a status.
    let page = PAGE.get();
    let current = page == id || (page == OPTIONS && SECTION.get() == id);
    if current && RECORD.get().is_none() && (page != KEYS || STATUS.with_borrow(String::is_empty)) {
        if page == EXPANSIONS {
            options::flush(h);
        }
        if page == OPTIONS && SECTION.get() == SYSTEM {
            // Startup settings can have changed outside the application.
            startup::load();
            for control in [options::LOGIN, options::ADMIN] {
                let button = GetDlgItem(h, control);
                if !button.is_null() {
                    InvalidateRect(button, null(), 0);
                }
            }
        }
        focus(h);
        return;
    }
    match id {
        HOME | GUIDE | KEYS | OPTIONS | EXPANSIONS => open(h, id),
        TO_TABLE => open(h, EXPANSIONS),
        TRY => open(h, HOME),
        INPUT_HELP => {
            SECTION.set(INPUT);
            open(h, OPTIONS);
        }
        APPEARANCE..=DATA => {
            SECTION.set(id);
            open(h, OPTIONS);
        }
        TOPIC..=TOPIC_END => {
            let previous = SELECTED.replace(id);
            if previous != id {
                for row in [previous, id] {
                    let child = GetDlgItem(h, row);
                    if !child.is_null() {
                        InvalidateRect(child, null(), 0);
                    }
                }
                InvalidateRect(h, &view::area(240, 110, 350, 392), 0);
            }
        }
        BIND..=END => {
            let i = (id - BIND) as usize;
            RECORD.set(Some(i));
            SetFocus(GetDlgItem(h, id));
            renew(
                h,
                if i == key::MODE {
                    ui(
                        "Nhấn tổ hợp mới hoặc nhấn rồi thả Alt + Shift.",
                        "Press a new shortcut or tap and release Alt + Shift.",
                    )
                } else {
                    ui(
                        "Nhấn tổ hợp mới hoặc F1–F12. Bấm Hủy để giữ phím cũ.",
                        "Press a new shortcut or F1–F12. Choose Cancel to keep the old shortcut.",
                    )
                },
            );
        }
        RESET => {
            if popup::confirm(
                h,
                ui("Đặt lại phím tắt", "Reset shortcuts"),
                ui(
                    "Đưa tất cả phím tắt về mặc định? Các tùy chọn gõ vẫn được giữ.",
                    "Restore all default shortcuts? Typing preferences will be kept.",
                ),
                ui("Đặt lại", "Reset"),
            ) {
                save(
                    h,
                    key::DEFAULT,
                    ui("Đã khôi phục phím mặc định.", "Default shortcuts restored."),
                )
            }
        }
        CANCEL => {
            RECORD.set(None);
            renew(h, ui("Đã giữ phím cũ.", "Previous shortcut kept."));
            focus(h);
        }
        _ => {}
    }
}
pub(super) unsafe fn held(k: u16) -> bool {
    #[cfg(test)]
    {
        super::tests::MODIFIERS.with(|keys| keys.borrow()[k as usize] & 0x80 != 0)
    }
    #[cfg(not(test))]
    {
        GetKeyState(k as i32) < 0
    }
}
thread_local! {pub static ALT_SHIFT:key::AltShift=key::AltShift::default();}
pub unsafe fn modifier(h: HWND, k: usize, pressed: bool) -> bool {
    if !ALT_SHIFT.with(|a| a.event(k, pressed))
        || held(VK_CONTROL)
        || held(VK_LWIN)
        || held(VK_RWIN)
    {
        return false;
    }
    let mut keys = BINDINGS.get();
    if RECORD.get() == Some(key::MODE) {
        keys[key::MODE] = key::ALT_SHIFT;
        save(
            h,
            keys,
            ui(
                "Đã lưu Alt+Shift để đổi Việt / Anh.",
                "Saved Alt+Shift for switching VI / EN.",
            ),
        );
        true
    } else if RECORD.get().is_none() && keys[key::MODE] == key::ALT_SHIFT {
        super::command(h, if VIET.get() { EN } else { VI });
        true
    } else {
        false
    }
}
pub unsafe fn dispatch(h: HWND, k: usize, repeat: bool) -> bool {
    if k > 255 || matches!(k,16..=18|160..=165) || held(VK_LWIN) || held(VK_RWIN) {
        return false;
    }
    let ctrl = held(VK_CONTROL);
    let shift = held(VK_SHIFT);
    let alt = held(VK_MENU);
    let chord = k as u16 | (ctrl as u16) << 8 | (shift as u16) << 9 | (alt as u16) << 10;
    let mut keys = BINDINGS.get();
    if let Some(i) = RECORD.get() {
        if repeat {
            return true;
        }
        if chord == 27 && i != key::RESTORE {
            command(h, CANCEL);
            return true;
        }
        match key::check(&keys, i, chord) {
            Ok(()) => {
                keys[i] = chord;
                save(
                    h,
                    keys,
                    &ui_format!(
                        "Đã lưu {} cho “{}”.",
                        "Saved {} for “{}”.",
                        key::name(chord),
                        action_label(i)
                    ),
                );
            }
            Err(e) if matches!(i, key::RESTORE | key::ERASE) && chord > 255 => renew(h, &e),
            Err(_) if english_ui() => {
                let conflict = keys.iter().enumerate().find(|(j, v)| {
                    *j != i && (key::RESTORE..=key::HIDE).contains(j) && **v == chord
                });
                if let Some((j, _)) = conflict {
                    renew(
                        h,
                        &format!(
                            "{} is assigned to “{}”. Choose another shortcut.",
                            key::name(chord),
                            action_label(j)
                        ),
                    );
                } else {
                    renew(
                        h,
                        "Use F1–F12 or Ctrl or Alt with a letter, digit or function key.",
                    )
                }
            }
            Err(e) => renew(h, &e),
        }
        return true;
    }
    let Some(i) = (key::RESTORE..=key::HIDE).find(|&i| keys[i] == chord) else {
        // Don't let the EDIT translate an old Ctrl+letter into a second command.
        return ctrl && !alt && matches!(k, 65 | 67 | 86 | 88 | 90) && PAGE.get() == HOME;
    };
    let in_table = (PAGE.get() == EXPANSIONS && options::field(GetDlgCtrlID(GetFocus())))
        || (PAGE.get() == GUIDE && GetDlgCtrlID(GetFocus()) == HELP_SEARCH);
    let edit = if in_table {
        GetFocus()
    } else {
        GetDlgItem(h, EDIT)
    };
    let in_editor = GetFocus() == edit;
    if repeat && !matches!(i, key::ERASE | key::PASTE | key::UNDO) {
        return true;
    }
    match i {
        key::HOME => open(h, HOME),
        key::GUIDE => open(h, GUIDE),
        key::KEYS => open(h, KEYS),
        key::HIDE => super::command(h, HIDE),
        key::MODE => super::command(h, if VIET.get() { EN } else { VI }),
        _ if PAGE.get() != HOME
            && !(in_table && matches!(i, key::SELECT..=key::UNDO | key::ERASE | key::RESTORE)) =>
        {
            return false
        }

        key::COPY_ALL => super::command(h, COPY),
        key::CLEAR => super::command(h, CLEAR),
        _ if !in_editor => return false,
        key::SELECT => {
            reset();
            assist::forget();
            SendMessageW(edit, EM_SETSEL, 0, -1);
        }
        key::COPY | key::CUT | key::PASTE | key::UNDO => {
            let msg = match i {
                key::COPY => WM_COPY,
                key::CUT => WM_CUT,
                key::PASTE => WM_PASTE,
                _ => WM_UNDO,
            };
            SendMessageW(edit, msg, 0, 0);
        }
        _ if in_table => {
            if !VIET.get() || (i == key::ERASE && chord == 8) {
                return false;
            }
            if i == key::RESTORE || i == key::ERASE {
                transform(edit, if i == key::RESTORE { '\u{1b}' } else { '\u{8}' });
            }
        }
        _ if !VIET.get() => return false,
        key::RESTORE | key::ERASE => {
            let ch = if i == key::ERASE { '\u{8}' } else { '\u{1b}' };
            if !assist::process(edit, ch) && !transform(edit, ch) {
                reset();
                if i == key::ERASE {
                    let (a, b) = selection(edit);
                    if a == b && a > 0 {
                        let len = with_text(edit, a, |left, _| {
                            if left.ends_with(&[13, 10])
                                || left.last().is_some_and(|n| (0xdc00..=0xdfff).contains(n))
                            {
                                2
                            } else {
                                1
                            }
                        })
                        .unwrap_or(1);
                        SendMessageW(edit, EM_SETSEL, a.saturating_sub(len), a as isize);
                    }
                    replace(edit, "");
                }
            }
        }
        _ => return false,
    }
    true
}
