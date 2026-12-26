use super::*;
use telex::{smart, typing};
pub const TABLE: i32 = 320;
pub const LAST: i32 = 327;
pub const DROP: i32 = 328;
pub const END: i32 = 331;
pub const PREV: i32 = 308;
pub const NEXT: i32 = 309;
pub const ADD: i32 = 310;
pub const IMPORT: i32 = 311;
pub const EXPORT: i32 = 312;
pub const LANGUAGE: i32 = 313;
pub const LOGIN: i32 = 314;
pub const TRAY_LOGIN: i32 = 315;
pub const AUTO: i32 = 316;
pub const ADMIN: i32 = 317;
type Rows = Vec<(String, String)>;
thread_local! {
    static ROWS:RefCell<Rows>=const{RefCell::new(Vec::new())};
    static COMMITTED:RefCell<Rows>=const{RefCell::new(Vec::new())};
    static OFFSET:Cell<usize>=const{Cell::new(0)};
}
pub fn pages() -> String {
    format!(
        "{} / {}",
        OFFSET.get() / 4 + 1,
        ROWS.with(|r| r.borrow().len().div_ceil(4).max(1))
    )
}
pub fn field(id: i32) -> bool {
    (TABLE..=LAST).contains(&id)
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
    let rows = ROWS.with(|r| r.borrow().clone());
    let offset = OFFSET.get();
    for i in 0..4 {
        let (a, b) = rows.get(offset + i).cloned().unwrap_or_default();
        for (col, s) in [a, b].iter().enumerate() {
            SetWindowTextW(
                GetDlgItem(h, TABLE + (2 * i + col) as i32),
                wide(s).as_ptr(),
            );
        }
    }
    LOADING.set(false);
    EnableWindow(GetDlgItem(h, PREV), (offset > 0) as i32);
    EnableWindow(GetDlgItem(h, NEXT), (offset + 4 < rows.len()) as i32);
    InvalidateRect(h, null(), 0);
}
unsafe fn capture(h: HWND) {
    let offset = OFFSET.get();
    let read = |id| {
        let mut buf = [0u16; 128];
        let n = GetWindowTextW(GetDlgItem(h, id), buf.as_mut_ptr(), 128);
        String::from_utf16_lossy(&buf[..n as usize]).trim().into()
    };
    for i in 0..4 {
        let row = (read(TABLE + 2 * i), read(TABLE + 2 * i + 1));
        ROWS.with(|r| {
            let mut rows = r.borrow_mut();
            if rows.len() < offset + 4 {
                rows.resize_with(offset + 4, Default::default)
            };
            rows[offset + i as usize] = row;
        });
    }
}
unsafe fn reset_table(h: HWND) {
    DIRTY.set(false);
    status(h, "");
    let rows = original();
    COMMITTED.with(|v| v.replace(rows.clone()));
    ROWS.with(|r| r.replace(rows));
    OFFSET.set(0);
    display(h);
}
unsafe fn navigate(h: HWND, id: i32) {
    capture(h);
    let mut off = OFFSET.get();
    let mut selected = 0;
    ROWS.with(|r| {
        let mut rows = r.borrow_mut();
        match id {
            PREV => off = off.saturating_sub(4),
            NEXT if off + 4 < rows.len() => off += 4,
            ADD => {
                let blank = rows
                    .iter()
                    .position(|(a, b)| a.is_empty() && b.is_empty())
                    .unwrap_or(rows.len());
                off = blank / 4 * 4;
                selected = blank % 4;
                if blank == rows.len() {
                    rows.push(Default::default());
                }
            }
            DROP..=END => {
                let index = off + (id - DROP) as usize;
                rows.remove(index);
                COMMITTED.with(|v| {
                    let mut previous = v.borrow_mut();
                    if index < previous.len() {
                        previous.remove(index);
                    }
                });
                while rows
                    .last()
                    .is_some_and(|(a, b)| a.is_empty() && b.is_empty())
                {
                    rows.pop();
                }
                off = off.min(rows.len().saturating_sub(1) / 4 * 4);
            }
            _ => {}
        }
    });
    OFFSET.set(off);
    display(h);
    if (DROP..=END).contains(&id) {
        dirty(h);
        flush(h);
    }
    SetFocus(GetDlgItem(h, TABLE + selected as i32 * 2));
}
pub const TIMER: usize = 3001;
thread_local! {
    static LOADING:Cell<bool>=const{Cell::new(false)};
    static DIRTY:Cell<bool>=const{Cell::new(false)};
    pub static STATUS:RefCell<String>=const{RefCell::new(String::new())};
}
unsafe fn status(h: HWND, msg: &str) {
    STATUS.with(|s| s.replace(msg.into()));
    InvalidateRect(h, &view::area(24, 192, 552, 43), 0);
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
        (LANGUAGE, 392, 87, 180, 34),
        (LOGIN, 28, 487, 264, 32),
        (TRAY_LOGIN, 308, 487, 264, 32),
        (assist::ABBR, 28, 127, 260, 32),
        (assist::ESC, 308, 127, 264, 32),
        (assist::PERSONAL, 28, 162, 260, 32),
        (FORGET, 308, 162, 252, 32),
        (PREV, 213, 239, 63, 31),
        (NEXT, 277, 239, 50, 31),
        (IMPORT, 339, 239, 67, 31),
        (EXPORT, 413, 239, 67, 31),
        (ADD, 487, 239, 85, 31),
        (BACKUP, 28, 440, 167, 36),
        (RESTORE, 207, 440, 167, 36),
        (AUTO, 308, 404, 264, 32),
        (UPDATE, 386, 440, 186, 36),
        (ADMIN, 28, 532, 198, 32),
        (WIPE, 234, 530, 166, 37),
        (REMOVE, 412, 530, 160, 37),
    ] {
        view::make_button(h, id, x, y, w, ht, false);
    }
    SMALL.set(view::font(15, false));
    for i in 0..4 {
        let y = 292 + 27 * i;
        for (id, x, width, limit) in [
            (TABLE + 2 * i, 40, 123, 16),
            (TABLE + 2 * i + 1, 188, 306, 60),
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
        view::make_button(h, DROP + i, 514, y + 1, 55, 25, false);
    }
    reset_table(h);
}
unsafe extern "system" fn table_proc(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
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
    if msg == WM_SETTEXT {
        dirty(GetParent(h));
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
unsafe fn checked(h: HWND) -> Result<String, String> {
    let text = table(h);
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
unsafe fn autosave(h: HWND) -> Result<(), String> {
    capture(h);
    let mut next = ROWS.with(|v| v.borrow().clone());
    let mut pending = false;
    for (i, row) in next.iter_mut().enumerate() {
        if row.0.is_empty() && row.1.is_empty() {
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
            "Đã lưu hàng hợp lệ. Kiểm tra mã và nội dung ở hàng còn lại.",
            "Valid rows saved. Complete the shortcut and replacement in the remaining row.",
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
pub unsafe fn run(h: HWND, id: i32) -> Result<(), String> {
    match id{
        PREV..=ADD|DROP..=END=>navigate(h,id),
        IMPORT=>{if let Some(text)=transfer::import_txt(h)?{
            let rows=text.lines().filter_map(|s|s.split_once('=')).map(|(a,b)|(a.into(),b.into())).collect();
            ROWS.with(|r|r.replace(rows)); OFFSET.set(0); display(h);dirty(h);flush(h);
        }}
        EXPORT=>transfer::export_txt(h,&checked(h)?)?,
        BACKUP=>{
            save(h)?;
            if confirm(h,ui("ZIP chứa ứng dụng, thiết lập, bảng gõ tắt và số lần chọn gợi ý đã lưu. Tệp không mã hóa. Chỉ lưu ở nơi riêng tư.","The ZIP contains the app, preferences, text expansions and suggestion counts. It is unencrypted. Keep it in a private location.")){transfer::backup(h)?;}
        }
        RESTORE=>transfer::restore(h)?,
        LANGUAGE=>{
            let flags=assist::FLAGS.get()^smart::UI_EN;
            if !settings::write(flags){return Err(ui("Không lưu được ngôn ngữ.","Could not save the language.").into())}
            assist::FLAGS.set(flags);language_changed(h);
        }
        LOGIN|TRAY_LOGIN=>{
            use startup::Mode::*;
            let previous=startup::load();
            let target=if id==LOGIN{Portable}else{Tray};
            if previous==target{startup::change(h,Off);}
            else if target==Tray || popup::confirm(h,ui("Portable cùng Windows","Portable at sign-in"),ui("Khi đăng nhập, Gõ Việt sẽ chạy ở khay và bật gõ tiếng Việt trong ô nhập tương thích với ENG (US). Lựa chọn này thay thế chế độ chỉ mở ở khay. Không đổi bàn phím mặc định của Windows.","At sign-in, Gõ Việt will run in the tray and enable Vietnamese typing in compatible fields with ENG (US). This replaces tray-only startup. Your default Windows keyboard stays unchanged."),ui("Bật","Enable")){
                startup::change(h,target);
            }
        }
        AUTO=>updater::toggle(h)?,
        ADMIN=>startup::toggle_admin(h)?,
        UPDATE=>updater::check(h),
        REMOVE=>{
            if setup::installed(){super::command(h,INSTALL);reload_status(h);}
            else{notice(h,ui("Máy chưa cài Gõ Việt Telex vào Windows. Để bỏ bản chạy trực tiếp, xóa thiết lập nếu muốn, thoát ứng dụng từ khay rồi xóa tệp GoViet.exe.","The Windows input method is not installed. To remove the portable app, reset your settings if desired, exit from the tray, then delete GoViet.exe."));}
        }
        FORGET=>{
            if confirm(h,ui("Xóa số lần chọn gợi ý đã lưu trên tài khoản này? Các tệp sao lưu không bị thay đổi.","Clear saved suggestion counts for this account? Existing backups will be kept.")){
                if !settings::save_counts(&vec![0;smart::dictionary_len()]){return Err(ui("Chưa xóa được dữ liệu.","Could not clear the data.").into())}
                assist::sync(GetDlgItem(h,EDIT));
                notice(h,ui("Đã xóa dữ liệu cá nhân hóa. Tắt Học từ gợi ý đã chọn để ngừng học.","Learned data cleared. Turn off Learn from my choices to stop collecting counts."));
            }
        }
        WIPE if confirm(h,ui("Xóa tùy chọn, quyền quản trị khi mở, khởi động cùng Windows, phím tắt, bảng gõ tắt và dữ liệu học của tài khoản này, kể cả bảng chưa lưu? Bản nháp, tệp sao lưu và bộ gõ Windows vẫn được giữ.","Reset preferences, administrator prompts, shortcuts, text expansions, startup and learned data, including unsaved rows? Your draft, backups and installed Windows input method will be kept."))=>{
                if !startup::save(startup::Mode::Off)||!settings::clear(){return Err(ui("Chưa xóa hết thiết lập. Hãy kiểm tra quyền ghi.","Some settings could not be cleared. Check write permissions.").into())}
                assist::FLAGS.set(smart::DEFAULTS);
                updater::reset(h);
                panels::BINDINGS.set(shortcuts::DEFAULT);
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
