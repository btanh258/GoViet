#![windows_subsystem = "windows"]
use std::{
    cell::{Cell, RefCell},
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::*,
        UI::{
            Controls::*,
            HiDpi::*,
            Input::{Ime::*, KeyboardAndMouse::*},
            Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
macro_rules! ui_format {
    ($vi:literal,$en:literal $(,$arg:expr)* $(,)?) => {if english_ui(){format!($en $(,$arg)*)}else{format!($vi $(,$arg)*)}};
}
fn english_ui() -> bool {
    assist::FLAGS.get() & telex::smart::UI_EN != 0
}
fn ui(vi: &'static str, en: &'static str) -> &'static str {
    if english_ui() {
        en
    } else {
        vi
    }
}
fn action_label(i: usize) -> &'static str {
    const ENGLISH: [&str; shortcuts::N] = [
        "",
        "Restore keystrokes",
        "Remove accent",
        "Select all",
        "Copy selection",
        "Cut",
        "Paste",
        "Undo",
        "Switch VI / EN",
        "Copy all",
        "Clear",
        "Guide",
        "Shortcuts",
        "Type",
        "Hide to tray",
        "",
        "",
        "",
    ];
    ui(shortcuts::LABEL[i], ENGLISH[i])
}
mod assist;
mod badge;
mod flyout;
mod guide;
mod handoff;
mod instance;
mod layout;
mod options;
mod panels;
mod popup;
mod portable;
mod relaunch;
mod rim;
mod scrollbar;
mod season;
mod settings;
mod shortcuts;
mod startup;
#[cfg(test)]
mod tests;
mod transfer;
mod updater;
mod view;
mod window_layout;
const TITLE: *const u16 = w!("Gõ Việt 2.1.6");
// A running previous version may still hold an unsaved draft.
const RELEASE_CLASS: *const u16 = w!("GoViet.Telex.2.1.6");
#[cfg(not(test))]
const CLASS: *const u16 = RELEASE_CLASS;
#[cfg(test)]
const CLASS: *const u16 = w!("GoViet.WindowTest");
const EDIT: i32 = 100;
const EDIT_BAR: i32 = 390;
const VI: i32 = 101;
const EN: i32 = 102;
const CLEAR: i32 = 103;
const COPY: i32 = 104;
const OPEN_SYSTEM: i32 = 105;
const HIDE: i32 = 106;
const OPEN: i32 = 107;
const EXIT: i32 = 108;
const HOME: i32 = 109;
const GUIDE: i32 = 110;
const KEYS: i32 = 111;
const OPTIONS: i32 = 112;
const EXPANSIONS: i32 = 117;
const TABS: [i32; 5] = [HOME, EXPANSIONS, KEYS, OPTIONS, GUIDE];
const PORTABLE: i32 = 113;
const TELEX: i32 = 114;
const VNI: i32 = 115;
fn vni() -> bool {
    assist::FLAGS.get() & telex::smart::VNI != 0
}
fn input_key(c: char, l: isize) -> bool {
    // WM_CHAR retains the physical scan code. The numeric keypad must stay literal.
    c.is_ascii_alphabetic()
        || matches!(c, '\u{8}' | '\u{1b}')
        || (vni() && c.is_ascii_digit() && !matches!((l >> 16) & 255, 0x47..=0x53))
}
const PORT_MODE: u32 = WM_APP + 57;
fn icon_id() -> usize {
    if VIET.get() {
        1
    } else {
        2
    }
}
unsafe fn mode_icons(h: HWND) {
    VIET.set(assist::FLAGS.get() & telex::smart::ENGLISH == 0);
    badge::update(h);
    if HAS_TRAY.get() && !tray(h, NIM_MODIFY) {
        attach_tray(h);
    }
}
const TRAY: u32 = WM_APP + 7;
const TRAY_RETRY: usize = 3003;
const TRAY_CLICK: usize = 3004;
const TRAY_CLEANUP: usize = 3005;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Click {
    Idle,
    Pending,
    Double,
}
thread_local! {
 static TRAY_ONLY:Cell<bool>=const{Cell::new(false)};
 static VIET:Cell<bool>=const{Cell::new(true)};
 static WORD:RefCell<(telex::Word,usize)>=RefCell::new(Default::default());
 static ICON:Cell<HICON>=const{Cell::new(null_mut())};
 static RESTART:Cell<u32>=const{Cell::new(0)};
 static COPIED:Cell<bool>=const{Cell::new(false)};
 static FONT:Cell<HFONT>=const{Cell::new(null_mut())};
 static HAS_TRAY:Cell<bool>=const{Cell::new(false)};
 static CLICK:Cell<Click>=const{Cell::new(Click::Idle)};
 static TRAY_DELAY:Cell<u32>=const{Cell::new(1000)};
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
unsafe fn notice(h: HWND, s: &str) {
    popup::info(h, s);
}
fn reset() {
    WORD.with(|v| *v.borrow_mut() = Default::default());
}
unsafe fn selection(edit: HWND) -> (usize, usize) {
    let (mut a, mut b) = (0u32, 0u32);
    SendMessageW(
        edit,
        EM_GETSEL,
        &mut a as *mut u32 as usize,
        &mut b as *mut u32 as isize,
    );
    (a as usize, b as usize)
}
unsafe fn replace(edit: HWND, text: &str) {
    SendMessageW(edit, EM_REPLACESEL, 1, wide(text).as_ptr() as isize);
}
// This control is a Unicode multiline EDIT. Borrow its buffer only while
// inspecting the small area around the caret, including wrapped lines.
unsafe fn with_text<T>(edit: HWND, at: usize, f: impl FnOnce(&[u16], &[u16]) -> T) -> Option<T> {
    use windows_sys::Win32::System::Memory::{LocalLock, LocalSize, LocalUnlock};
    let len = GetWindowTextLengthW(edit).max(0) as usize;
    if at > len || len == 0 {
        return None;
    }
    let handle = SendMessageW(edit, EM_GETHANDLE, 0, 0) as HLOCAL;
    if handle.is_null() || LocalSize(handle) / 2 < len {
        return None;
    }
    let ptr = LocalLock(handle).cast::<u16>();
    if ptr.is_null() {
        return None;
    }
    let left = at.min(telex::smart::CONTEXT);
    let right = (len - at).min(telex::LIMIT);
    let view = std::slice::from_raw_parts(ptr.add(at - left), left + right);
    let result = f(&view[..left], &view[left..]);
    LocalUnlock(handle);
    Some(result)
}
unsafe fn transform(edit: HWND, ch: char) -> bool {
    let (a, b) = selection(edit);
    let (mut word, expected) = WORD.with(|state| std::mem::take(&mut *state.borrow_mut()));
    word.advance_joined(assist::FLAGS.get());
    if a != b || a != expected || word.full() {
        word = Default::default();
    }
    if a == b && word.text.is_empty() && (telex::revision_key(ch, vni()) || ch == '\u{8}') {
        if let Some(Some(change)) = with_text(edit, a, |l, r| telex::revise_mode(l, r, ch, vni())) {
            SendMessageW(
                edit,
                EM_SETSEL,
                a - change.left,
                (a + change.right) as isize,
            );
            replace(edit, &change.replacement);
            let pos = a - change.left + change.replacement.encode_utf16().count() - change.right;
            SendMessageW(edit, EM_SETSEL, pos, pos as isize);
            return true;
        }
    }
    if a == b && a > 0 && word.text.is_empty() && telex::Word::can_extend(ch) {
        if let Some(Some(resumed)) = with_text(edit, a, |left, right| {
            if right
                .first()
                .and_then(|v| char::from_u32(*v as u32))
                .is_some_and(char::is_alphabetic)
            {
                return None;
            }
            let start = left.len().saturating_sub(telex::LIMIT);
            telex::Word::resume(&String::from_utf16_lossy(&left[start..]), ch)
        }) {
            word = resumed;
        }
    }
    let before = word.text.clone();
    let old = before.encode_utf16().count();
    if old == 0 && !ch.is_ascii_alphabetic() {
        return false;
    }
    let ch = if old == 0
        && ch.is_ascii_lowercase()
        && assist::toggle(assist::CAPS)
        && GetDlgCtrlID(edit) == EDIT
        && (a == 0
            || with_text(edit, a, |l, _| {
                telex::typing::sentence_at(&String::from_utf16_lossy(l), a == l.len())
            })
            .unwrap_or(false))
    {
        ch.to_ascii_uppercase()
    } else {
        ch
    };
    word.press_configured(ch, assist::FLAGS.get());
    let start = a.saturating_sub(old);
    let end = start + word.text.encode_utf16().count();
    // Only replace the suffix affected by a Telex key. Every Telex character fits in one UTF-16 unit.
    let common = before
        .chars()
        .zip(word.text.chars())
        .take_while(|(x, y)| x == y)
        .count();
    let offset = word
        .text
        .char_indices()
        .nth(common)
        .map_or(word.text.len(), |(i, _)| i);
    if start + common != a {
        SendMessageW(edit, EM_SETSEL, start + common, b as isize);
    }
    replace(edit, &word.text[offset..]);
    if ch != '\u{1b}' && !word.text.is_empty() {
        WORD.with(|v| *v.borrow_mut() = (word, end));
    }
    true
}
unsafe extern "system" fn edit_proc(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if msg == WM_MOUSEWHEEL {
        scrollbar::editor_wheel(GetParent(h), w);
        return 0;
    }
    // DefSubclassProc validates the update region. Keep its bounds for the artwork.
    let mut dirty = RECT::default();
    let repaint =
        msg == WM_PAINT && view::fade::draft_visible() && GetUpdateRect(h, &mut dirty, 0) != 0;
    // Reserve the picture below the last text line. Let EDIT handle its
    // normal update above it, without first flashing a blank background.
    let mut art = dirty;
    if repaint && GetWindowTextLengthW(h) != 0 {
        art.top = art.top.max(scrollbar::draft_clearance());
    }
    let redraw_art = repaint && art.bottom > art.top;
    if redraw_art {
        ValidateRect(h, &art);
    }
    let result = edit_message(h, msg, w, l);
    if redraw_art {
        let dc = GetDC(h);
        if !dc.is_null() {
            let hidden = GetFocus() == h && HideCaret(h) != 0;
            let saved = SaveDC(dc);
            if saved != 0 {
                IntersectClipRect(dc, art.left, art.top, art.right, art.bottom);
            }
            view::paint_edit(dc);
            if saved != 0 {
                RestoreDC(dc, saved);
            }
            if hidden {
                ShowCaret(h);
            }
            ReleaseDC(h, dc);
        }
    } else if msg == WM_PRINTCLIENT && w != 0 {
        view::paint_edit(w as HDC);
    }
    if matches!(
        msg,
        WM_SETTEXT
            | WM_VSCROLL
            | EM_SCROLL
            | EM_LINESCROLL
            | EM_SCROLLCARET
            | EM_REPLACESEL
            | EM_SETSEL
            | WM_TIMER
    ) || (msg == WM_KEYDOWN && matches!(w, 33..=40))
        || (msg == WM_MOUSEMOVE && w & 1 != 0)
    {
        scrollbar::editor_sync(h);
    }
    result
}
unsafe fn edit_message(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_KEYDOWN if !matches!(w, 16..=18 | 20 | 160..=165 | 8 | 27 | 65..=90 | 32 | 13 | 186..=192 | 219..=222 | 48..=57 | 106..=111) =>
        {
            assist::forget();
            reset()
        }
        WM_CHAR if VIET.get() && !panels::held(VK_CONTROL) && !panels::held(VK_MENU) => {
            let c = char::from_u32(w as u32).unwrap_or_default();
            if c.is_ascii_digit() && matches!((l >> 16) & 255, 0x47..=0x53) {
                assist::forget();
                reset();
                return DefSubclassProc(h, msg, w, l);
            }
            if (c == '\u{8}' && panels::BINDINGS.get()[shortcuts::ERASE] != 8)
                || (c == '\u{1b}' && panels::BINDINGS.get()[shortcuts::RESTORE] != 27)
            {
                reset();
                assist::forget();
                return DefSubclassProc(h, msg, w, l);
            }
            if assist::process(h, c) {
                return 0;
            }
            if input_key(c, l) && transform(h, c) {
                return 0;
            }
            reset();
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_KILLFOCUS | WM_PASTE | WM_CUT | WM_UNDO | WM_CLEAR
        | WM_SETTEXT => {
            assist::forget();
            reset();
        }
        _ => {}
    }
    DefSubclassProc(h, msg, w, l)
}
#[cfg(test)]
thread_local! {
    static TEST_EXPLORER: Cell<bool> = const { Cell::new(false) };
    static TEST_TRAY: Cell<(u32,HICON)> = const { Cell::new((u32::MAX,null_mut())) };
}
unsafe fn tray(h: HWND, action: u32) -> bool {
    let mut icon = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: TRAY,
        hIcon: badge::tray_icon(),
        ..Default::default()
    };
    let language = if VIET.get() {
        ui("Gõ Việt • Tiếng Việt", "Gõ Việt • Vietnamese")
    } else {
        ui("Gõ Việt • Tiếng Anh", "Gõ Việt • English")
    };
    let tip = wide(&format!(
        "{}\n{}",
        language,
        ui(
            "Bấm để đổi V/E · Bấm đúp để mở · Bấm phải để xem menu",
            "Click to switch V/E · Double-click to open · Right-click for menu"
        )
    ));
    icon.szTip[..tip.len()].copy_from_slice(&tip);
    #[cfg(test)]
    {
        TEST_TRAY.set((action, icon.hIcon));
        true
    }
    #[cfg(not(test))]
    {
        Shell_NotifyIconW(action, &icon) != 0
    }
}
// Explorer may still be starting when the logon task fires.
// Retry only while the tray is missing, without opening the editor.
unsafe fn attach_tray(h: HWND) {
    KillTimer(h, TRAY_RETRY);
    #[cfg(test)]
    let available = TEST_EXPLORER.get();
    #[cfg(not(test))]
    let available = true;
    let ready = available && (tray(h, NIM_ADD) || tray(h, NIM_MODIFY));
    HAS_TRAY.set(ready);
    if ready {
        TRAY_DELAY.set(1000);
    } else {
        let delay = TRAY_DELAY.get();
        SetTimer(h, TRAY_RETRY, delay, None);
        TRAY_DELAY.set((delay * 2).min(30000));
    }
}
// Defer the single click until Explorer can distinguish a double click.
// A double click also ends with WM_LBUTTONUP, which must not toggle V/E.
unsafe fn tray_event(h: HWND, event: u32) -> Option<i32> {
    match event {
        WM_LBUTTONDOWN if CLICK.get() != Click::Pending => CLICK.set(Click::Idle),
        WM_LBUTTONDBLCLK | WM_LBUTTONDOWN => {
            KillTimer(h, TRAY_CLICK);
            CLICK.set(Click::Double);
            return Some(OPEN);
        }
        WM_LBUTTONUP if CLICK.replace(Click::Idle) != Click::Double => {
            if SetTimer(h, TRAY_CLICK, GetDoubleClickTime(), None) == 0 {
                return Some(if VIET.get() { EN } else { VI });
            }
            CLICK.set(Click::Pending);
        }
        WM_TIMER if CLICK.get() == Click::Pending => {
            KillTimer(h, TRAY_CLICK);
            CLICK.set(Click::Idle);
            return Some(if VIET.get() { EN } else { VI });
        }
        _ => {}
    }
    None
}
unsafe fn prepare_editor(h: HWND) {
    if !TRAY_ONLY.replace(false) {
        return;
    }
    exit_item(h);
    view::controls(h);
    view::apply_theme(h);
    refresh(h);
    panels::tips(h);
}

unsafe fn show(h: HWND) {
    prepare_editor(h);
    panels::resume_tips(h);
    window_layout::ensure(h);
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
    panels::focus(h);
}
const TRAY_COMMANDS: [i32; 9] = [
    OPEN,
    assist::ABBR,
    assist::SPELL,
    assist::ACCENTS,
    assist::CAPS,
    assist::JOINED,
    OPTIONS,
    options::UPDATE,
    EXIT,
];
fn tray_items() -> [(&'static str, u16); TRAY_COMMANDS.len()] {
    TRAY_COMMANDS.map(|id| {
        (
            match id {
                OPEN => "Gõ Việt",
                EXIT => ui("Thoát ứng dụng", "Exit Gõ Việt"),
                _ => view::caption(id),
            },
            if assist::toggle(id) { 0x2713 } else { 0 },
        )
    })
}
unsafe fn menu(h: HWND) {
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let items = tray_items();
    if let Some(i) = flyout::tray(h, p.x, p.y, &items) {
        if matches!(TRAY_COMMANDS[i], OPTIONS | options::UPDATE) {
            show(h);
        }
        command(h, TRAY_COMMANDS[i]);
    }
    PostMessageW(h, WM_NULL, 0, 0);
}
thread_local! {static KEY_NAV:Cell<bool>=const{Cell::new(false)};}
unsafe fn navigation(m: &MSG) {
    let keyboard = match m.message {
        WM_KEYDOWN if matches!(m.wParam, 9 | 37..=40) => true,
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_NCLBUTTONDOWN => false,
        _ => return,
    };
    if KEY_NAV.replace(keyboard) != keyboard && !GetFocus().is_null() {
        InvalidateRect(GetFocus(), null(), 0);
    }
}
const SYSTEM_EXIT: usize = 0x1f40;
unsafe fn exit_item(h: HWND) {
    let menu = GetSystemMenu(h, 0);
    if menu.is_null() {
        return;
    }
    let title = wide(ui("Thoát Gõ Việt", "Exit Gõ Việt"));
    if GetMenuState(menu, SYSTEM_EXIT as u32, MF_BYCOMMAND) == u32::MAX {
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        AppendMenuW(menu, MF_STRING, SYSTEM_EXIT, title.as_ptr());
    } else {
        ModifyMenuW(
            menu,
            SYSTEM_EXIT as u32,
            MF_BYCOMMAND | MF_STRING,
            SYSTEM_EXIT,
            title.as_ptr(),
        );
    }
}
fn window_title(elevated: bool) -> String {
    let product = concat!("Gõ Việt ", env!("CARGO_PKG_VERSION"));
    if elevated {
        format!("{product} · {}", ui("Quản trị", "Administrator"))
    } else {
        product.into()
    }
}
unsafe fn refresh_title(h: HWND) {
    SetWindowTextW(h, wide(&window_title(IsUserAnAdmin() != 0)).as_ptr());
}
unsafe fn language_changed(h: HWND) {
    view::apply_theme(h);
    refresh_title(h);
    exit_item(h);
    for id in TABS
        .into_iter()
        .flat_map(panels::ids)
        .chain(TABS)
        .chain([HIDE])
    {
        let child = GetDlgItem(h, id);
        if !child.is_null()
            && id != EDIT
            && !matches!(id, EDIT_BAR | options::SCROLL | panels::HELP_SEARCH)
            && !options::field(id)
            && !(panels::BIND..=panels::END).contains(&id)
        {
            SetWindowTextW(child, wide(view::caption(id)).as_ptr());
        }
    }
    options::STATUS.with(|s| s.borrow_mut().clear());
    panels::tips(h);
    mode_icons(h);
    RedrawWindow(h, null(), null_mut(), RDW_INVALIDATE | RDW_ALLCHILDREN);
}
unsafe fn update_caption(h: HWND, id: i32) {
    if h.is_null() || TRAY_ONLY.get() {
        return;
    }
    let btn = GetDlgItem(h, id);
    if !btn.is_null() {
        SetWindowTextW(btn, wide(view::caption(id)).as_ptr());
        InvalidateRect(btn, null(), 0);
    }
}

unsafe fn refresh_modes(h: HWND, language: bool, method: bool) {
    if h.is_null() || TRAY_ONLY.get() {
        return;
    }
    if language {
        InvalidateRect(h, &view::area(22, 18, 40, 40), 0);
    }
    if panels::PAGE.get() != HOME {
        return;
    }
    for (changed, ids) in [(language, [VI, EN]), (method, [TELEX, VNI])] {
        if changed {
            for id in ids {
                let button = GetDlgItem(h, id);
                if !button.is_null() {
                    InvalidateRect(button, null(), 0);
                }
            }
        }
    }
    InvalidateRect(h, &view::area(23, 376, 338, 34), 0);
    if method {
        InvalidateRect(h, &view::area(22, 436, 556, 51), 0);
        panels::tips(h);
    }
}
unsafe fn refresh(h: HWND) {
    if h.is_null() || TRAY_ONLY.get() {
        return;
    }
    for id in [
        VI,
        EN,
        TELEX,
        VNI,
        PORTABLE,
        COPY,
        options::LOGIN,
        options::STYLE,
        options::AUTO,
        options::AUTO_BACKUP,
        options::ADMIN,
        options::UPDATE,
    ] {
        update_caption(h, id);
    }
    InvalidateRect(h, null(), 1);
}
unsafe fn command(h: HWND, id: i32) {
    if !matches!(
        id,
        VI | EN | TELEX | VNI | EXIT | HIDE | assist::SPELL..=assist::JOINED
    ) {
        prepare_editor(h);
    }
    let editor = GetDlgItem(h, EDIT);
    match id {
        HOME
        | GUIDE
        | KEYS
        | OPTIONS
        | EXPANSIONS
        | panels::TRY
        | panels::INPUT_HELP
        | panels::TO_TABLE
        | panels::APPEARANCE..=panels::DATA
        | panels::TOPIC..=panels::TOPIC_END
        | panels::BIND..=panels::END
        | panels::RESET
        | panels::CANCEL => panels::command(h, id),
        options::BACKUP..=options::THEME
        | options::DROP..=options::END
        | options::SORT_CODE..=options::STYLE => {
            if let Err(e) = options::run(h, id) {
                notice(h, &e)
            }
        }
        assist::SPELL..=assist::JOINED => {
            assist::action(h, id);
        }
        TELEX | VNI => {
            let flags = (assist::FLAGS.get() & !telex::smart::VNI)
                | if id == VNI { telex::smart::VNI } else { 0 };
            assist::FLAGS.set(flags);
            if !settings::write(flags) {
                notice(
                    h,
                    ui(
                        "Kiểu gõ chỉ đổi trong cửa sổ này.",
                        "The input method changed in this window only.",
                    ),
                )
            }
            reset();
            assist::forget();
            portable::changed();
            refresh_modes(h, false, true);
            if panels::PAGE.get() == HOME && GetForegroundWindow() == h {
                SetFocus(editor);
            }
        }
        VI | EN => {
            let flags = assist::FLAGS.get() & !telex::smart::ENGLISH
                | if id == EN { telex::smart::ENGLISH } else { 0 };
            assist::FLAGS.set(flags);
            if !settings::write(flags) {
                notice(
                    h,
                    ui(
                        "Chế độ chỉ đổi trong cửa sổ này.",
                        "The language changed in this window only.",
                    ),
                );
            }
            mode_icons(h);
            assist::forget();
            reset();
            refresh_modes(h, true, false);
            if panels::PAGE.get() == HOME && GetForegroundWindow() == h {
                SetFocus(editor);
            }
        }
        CLEAR => {
            assist::forget();
            SendMessageW(editor, EM_SETSEL, 0, -1);
            replace(editor, "");
            reset();
            SetFocus(editor);
        }
        COPY => {
            if GetWindowTextLengthW(editor) == 0 {
                SetFocus(editor);
                return;
            }
            let (a, b) = selection(editor);
            let sequence = windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber();
            SendMessageW(editor, EM_SETSEL, 0, -1);
            SendMessageW(editor, WM_COPY, 0, 0);
            SendMessageW(editor, EM_SETSEL, a, b as isize);
            if windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() != sequence {
                COPIED.set(true);
                SetTimer(h, 1, 1600, None);
                update_caption(h, COPY);
            } else {
                notice(
                    h,
                    ui(
                        "Chưa sao chép được. Hãy thử lại.",
                        "Could not copy. Please try again.",
                    ),
                );
            }
            SetFocus(editor);
        }
        PORTABLE => {
            let previous = portable::enabled();
            if portable::enabled() {
                portable::stop();
            } else if !portable::start_session(h) {
                notice(
                    h,
                    ui(
                        "Không thể bật bộ gõ. Hãy thử mở lại Gõ Việt.",
                        "Could not start typing. Reopen Gõ Việt and try again.",
                    ),
                );
            }
            if previous != portable::enabled() && !startup::remember_portable(portable::enabled()) {
                notice(
                    h,
                    ui(
                        "Trạng thái bộ gõ chỉ áp dụng cho phiên này.",
                        "Typing mode changed for this session only.",
                    ),
                );
            }
            refresh(h);
            panels::tips(h);
        }
        OPEN_SYSTEM => panels::command(h, panels::SYSTEM),
        HIDE => {
            options::flush(h);
            if HAS_TRAY.get() {
                ShowWindow(h, SW_HIDE);
                panels::pause_tips();
                settings::clear_input_cache();
                // Reopening immediately should not incur a second layout.
                SetTimer(h, TRAY_CLEANUP, 10_000, None);
            } else {
                ShowWindow(h, SW_MINIMIZE);
            }
        }
        OPEN => show(h),
        EXIT if !transfer::auto::exiting() && options::allow_exit(h) => {
            transfer::auto::request_exit(h)
        }
        _ => {}
    }
    if matches!(id,VI|EN|assist::SPELL..=assist::JOINED|options::BACKUP..=options::EXPORT) {
        portable::changed();
    }
}
unsafe extern "system" fn window(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg != 0 && msg == RESTART.get() {
        attach_tray(h);
        return 0;
    }
    match msg {
        WM_CREATE => {
            transfer::auto::attach(h);
            season::sync(h);
            view::sync_color_mode();
            if TRAY_ONLY.get() {
                view::window_frame(h);
            }
            mode_icons(h);
            if !cfg!(test) && !TRAY_ONLY.get() {
                attach_tray(h);
            }
            let deferred = TRAY_ONLY.replace(true);
            if !deferred {
                prepare_editor(h);
            }
            0
        }
        WM_WINDOWPOSCHANGED => {
            let result = DefWindowProcW(h, msg, w, l);
            rim::sync(h, false);
            result
        }
        WM_NCHITTEST => {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut pt);
            if pt.y >= 0 && pt.y < view::px(72) && !view::hide_button_contains(pt) {
                HTCAPTION as isize
            } else {
                DefWindowProcW(h, msg, w, l)
            }
        }
        WM_SHOWWINDOW if w == 0 => {
            view::suspend(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_SHOWWINDOW => {
            KillTimer(h, TRAY_CLEANUP);
            // Also covers a second instance restoring the hidden window.
            prepare_editor(h);
            panels::resume_tips(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_DPICHANGED if l != 0 => {
            window_layout::adapt(h, (w & 65535) as i32, *(l as *const RECT));
            0
        }
        WM_DISPLAYCHANGE | WM_EXITSIZEMOVE => {
            window_layout::ensure(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
            if msg == WM_SETTINGCHANGE && w == SPI_SETWORKAREA as usize {
                window_layout::ensure(h);
            }
            view::system_changed(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_TIMECHANGE => {
            season::refresh(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_TIMER if w == view::fade::DRAFT_TIMER => {
            view::fade::draft_tick(h);
            0
        }
        WM_TIMER if w == season::TIMER => {
            season::refresh(h);
            0
        }
        WM_POWERBROADCAST if w == PBT_APMRESUMEAUTOMATIC as usize => {
            season::refresh(h);
            portable::resume();
            transfer::auto::reconnected();
            1
        }
        WM_DEVICECHANGE if w == DBT_DEVICEARRIVAL as usize => {
            transfer::auto::reconnected();
            1
        }
        portable::STOPPED => {
            portable::restart_after_stop(h, w as u32);
            0
        }
        WM_TIMER if w == portable::RETRY => {
            portable::retry(h);
            0
        }
        PORT_MODE if portable::enabled() => {
            command(h, if w == 0 { VI } else { EN });
            0
        }
        WM_ACTIVATE if (w & 65535) != 0 => {
            view::system_changed(h);
            let flags = settings::read();
            let changed = flags ^ assist::FLAGS.get();
            let language = changed & telex::smart::ENGLISH != 0;
            let method = changed & telex::smart::VNI != 0;
            if language || method {
                transfer::auto::changed();
                assist::FLAGS.set(flags);
                portable::changed();
                reset();
                assist::forget();
                if changed & !(telex::smart::ENGLISH | telex::smart::VNI) != 0 {
                    mode_icons(h);
                    refresh(h);
                    panels::tips(h);
                } else {
                    if language {
                        mode_icons(h);
                    }
                    refresh_modes(h, language, method);
                }
            }
            DefWindowProcW(h, msg, w, l)
        }
        WM_ACTIVATE if (w & 65535) == 0 => {
            panels::ALT_SHIFT.with(shortcuts::AltShift::reset);
            DefWindowProcW(h, msg, w, l)
        }
        WM_COMMAND => {
            let id = (w & 65535) as i32;
            if id == panels::HELP_SEARCH {
                if w >> 16 == EN_CHANGE as usize {
                    panels::filter_help(h);
                }
            } else if id == options::SEARCH {
                if (w >> 16) == EN_CHANGE as usize {
                    options::search(h);
                }
            } else if options::field(id) && (w >> 16) == EN_CHANGE as usize {
                options::dirty(h);
            } else if options::field(id) && (w >> 16) == EN_KILLFOCUS as usize {
                options::flush(h);
            } else if id == EDIT
                && (w >> 16 == EN_CHANGE as usize || w >> 16 == EN_VSCROLL as usize)
            {
                scrollbar::editor_sync(GetDlgItem(h, EDIT));
                if w >> 16 == EN_CHANGE as usize && COPIED.replace(false) {
                    KillTimer(h, 1);
                    update_caption(h, COPY);
                }
            } else if w >> 16 == 0 {
                command(h, id);
            }
            0
        }
        scrollbar::MOVE_TO
            if panels::PAGE.get() == HOME && l as HWND == GetDlgItem(h, EDIT_BAR) =>
        {
            scrollbar::editor_move(h, w);
            0
        }
        WM_MOUSEWHEEL if panels::PAGE.get() == HOME => {
            scrollbar::editor_wheel(h, w);
            0
        }
        scrollbar::MOVE_TO
            if panels::PAGE.get() == EXPANSIONS && l as HWND == GetDlgItem(h, options::SCROLL) =>
        {
            options::move_to(h, w);
            0
        }
        WM_VSCROLL
            if panels::PAGE.get() == EXPANSIONS && l as HWND == GetDlgItem(h, options::SCROLL) =>
        {
            options::scroll(h, w);
            0
        }
        WM_MOUSEWHEEL if panels::PAGE.get() == EXPANSIONS => {
            options::wheel(h, w);
            0
        }
        updater::READY => {
            updater::complete(h);
            0
        }
        WM_TIMER if w == transfer::auto::EXIT_TIMER => {
            transfer::auto::poll_exit(h);
            0
        }
        WM_TIMER if w == transfer::auto::TIMER => {
            transfer::auto::tick(h);
            0
        }
        WM_TIMER if w == TRAY_CLEANUP => {
            KillTimer(h, TRAY_CLEANUP);
            panels::discard_hidden_pages(h);
            0
        }
        WM_TIMER if w == TRAY_CLICK => {
            if let Some(id) = tray_event(h, WM_TIMER) {
                if IsWindowEnabled(h) != 0 {
                    command(h, id);
                }
            }
            0
        }
        WM_TIMER if w == TRAY_RETRY => {
            if !HAS_TRAY.get() {
                attach_tray(h);
            }
            0
        }
        WM_TIMER if w == updater::TIMER => {
            updater::tick(h);
            0
        }
        WM_TIMER if w == options::TIMER => {
            options::flush(h);
            0
        }
        WM_TIMER if w == 1 => {
            KillTimer(h, 1);
            COPIED.set(false);
            update_caption(h, COPY);
            0
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            view::buffer::page(dc, ps.rcPaint);
            EndPaint(h, &ps);
            0
        }
        WM_DRAWITEM if l != 0 => {
            view::button(&*(l as *const DRAWITEMSTRUCT));
            1
        }
        WM_MOUSEMOVE | WM_MOUSELEAVE if panels::PAGE.get() == EXPANSIONS => {
            options::pointer(h, h, msg, l);
            DefWindowProcW(h, msg, w, l)
        }
        WM_CTLCOLORBTN => {
            view::button_brush(w as HDC, view::button_surface(GetDlgCtrlID(l as HWND)))
        }
        WM_PRINTCLIENT => {
            view::paint(w as HDC);
            0
        }
        WM_ERASEBKGND => 1,
        WM_CTLCOLOREDIT => {
            SetTextColor(w as HDC, view::ink(view::INK));
            let id = GetDlgCtrlID(l as HWND);
            let hot = options::row_field(id) && options::hot((id - options::TABLE) / 2);
            view::button_brush(w as HDC, if hot { 0xeeefe0 } else { view::WHITE })
        }
        // The icon and padding are painted by the parent. The EDIT and
        // clear button receive their own clicks, including caret placement.
        WM_LBUTTONDOWN => {
            let p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            if view::search_frame(panels::PAGE.get()).is_some_and(|r| PtInRect(&r, p) != 0) {
                panels::focus(h);
                return 0;
            }
            DefWindowProcW(h, msg, w, l)
        }
        WM_SETFOCUS => {
            panels::focus(h);
            0
        }
        WM_SYSCOMMAND if w & 0xfff0 == SYSTEM_EXIT => {
            command(h, EXIT);
            0
        }
        WM_CLOSE => {
            command(h, HIDE);
            0
        }
        WM_NCDESTROY => {
            let result = DefWindowProcW(h, msg, w, l);
            rim::release();
            badge::release();
            result
        }
        WM_DESTROY => {
            view::suspend(h);
            panels::release_tips();
            view::fade::draft_reset(h);
            KillTimer(h, season::TIMER);
            KillTimer(h, TRAY_RETRY);
            KillTimer(h, TRAY_CLICK);
            KillTimer(h, TRAY_CLEANUP);
            portable::stop();
            options::flush(h);
            transfer::auto::detach(h);
            if HAS_TRAY.get() {
                tray(h, NIM_DELETE);
            }
            settings::clear_input_cache();
            DeleteObject(FONT.get());
            if !options::SMALL.get().is_null() {
                DeleteObject(options::SMALL.replace(null_mut()));
            }
            PostQuitMessage(0);
            0
        }
        TRAY if IsWindowEnabled(h) != 0 => {
            if l as u32 == WM_RBUTTONUP {
                menu(h);
            } else if let Some(id) = tray_event(h, l as u32) {
                command(h, id);
            }
            0
        }
        _ => DefWindowProcW(h, msg, w, l),
    }
}
unsafe fn create() -> HWND {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    InitCommonControlsEx(&INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    });
    RESTART.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    let inst = GetModuleHandleW(null());
    ICON.set(LoadImageW(inst, 1usize as _, IMAGE_ICON, 48, 48, LR_SHARED));
    let wc = WNDCLASSW {
        lpfnWndProc: Some(window),
        hInstance: inst,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hIcon: ICON.get(),
        lpszClassName: CLASS,
        ..Default::default()
    };
    RegisterClassW(&wc);
    let style = WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let r = window_layout::initial();
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    CreateWindowExW(
        0,
        CLASS,
        TITLE,
        style,
        r.left,
        r.top,
        width,
        height,
        null_mut(),
        null_mut(),
        inst,
        null(),
    )
}
fn tray_launch(argument: &str) -> bool {
    matches!(argument, "--tray" | "--startup-tray" | "--startup-portable")
}
unsafe fn open_session(h: HWND, argument: &str) {
    startup::resume(h, argument);
    if !tray_launch(argument) {
        show(h);
    }
}
fn main() {
    unsafe {
        let argument = std::env::args().nth(1).unwrap_or_default();
        if argument == updater::CHECK_ARG {
            std::process::exit(updater::serve_check());
        }
        if argument == popup::browser::ARG {
            // A temporary Windows file dialog has no tray, input or update session.
            std::process::exit(if popup::browser::serve().is_ok() {
                0
            } else {
                1
            });
        }
        let start_in_tray = tray_launch(&argument);
        if !start_in_tray
            && !matches!(
                argument.as_str(),
                "" | "--admin-session" | relaunch::ARG | handoff::ARG
            )
        {
            return;
        }
        let existing = FindWindowW(CLASS, null());
        let change = relaunch::parse(&argument, existing);
        if argument == relaunch::ARG && change.is_none() {
            return;
        }
        let transferring = change.is_some() || argument == handoff::ARG;
        if !existing.is_null() && change.is_none() {
            if !start_in_tray && !transferring {
                instance::restore(existing);
            }
            return;
        }
        if !transferring {
            if let Some(old) = instance::legacy() {
                if !start_in_tray {
                    instance::restore(old);
                }
                return;
            }
        }
        let requested = startup::wants_elevation(&argument);
        if requested && startup::request_admin(&argument) {
            return;
        }
        if !start_in_tray {
            startup::refresh_display_name();
        }
        let Some(_instance) = instance::claim(transferring) else {
            if !start_in_tray && !transferring {
                instance::restore(FindWindowW(CLASS, null()));
            }
            return;
        };
        TRAY_ONLY.set(start_in_tray && !transferring);
        let h = create();
        if h.is_null() {
            notice(
                null_mut(),
                ui(
                    "Windows không mở được Gõ Việt.",
                    "Windows could not open Gõ Việt.",
                ),
            );
            return;
        }
        refresh_title(h);
        let mut return_admin = false;
        if let Some(change) = change {
            if change.receive(h).is_err() {
                DestroyWindow(h);
                return;
            }
        } else if argument == handoff::ARG {
            let Ok(restore) = handoff::receive(h) else {
                DestroyWindow(h);
                return;
            };
            return_admin = restore;
        } else {
            open_session(h, &argument);
        }
        if start_in_tray && !transferring && !HAS_TRAY.get() {
            attach_tray(h);
        }
        let cleanup = updater::cleanup();
        if return_admin && relaunch::restore_admin(h) {
            if let Some(job) = cleanup {
                let _ = job.join();
            }
            return;
        }
        if !transferring && !start_in_tray {
            startup::refresh_login();
        }
        updater::schedule(h);
        transfer::auto::warn_if_needed(h);
        let mut m = MSG::default();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            navigation(&m);
            if matches!(
                m.message,
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_KEYUP | WM_SYSKEYUP
            ) && (m.hwnd == h || IsChild(h, m.hwnd) != 0)
                && panels::modifier(h, m.wParam, matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN))
            {
                continue;
            }
            if matches!(m.message, WM_KEYDOWN | WM_SYSKEYDOWN)
                && (m.hwnd == h || IsChild(h, m.hwnd) != 0)
                && panels::dispatch(h, m.wParam, (m.lParam & (1 << 30)) != 0)
            {
                continue;
            }
            if m.message == WM_KEYDOWN
                && m.wParam == VK_RETURN as usize
                && options::row_field(GetDlgCtrlID(m.hwnd))
            {
                options::edit_row(
                    h,
                    Some(((GetDlgCtrlID(m.hwnd) - options::TABLE) / 2) as usize),
                );
                continue;
            }
            if m.message == WM_KEYDOWN && m.wParam == VK_TAB as usize {
                let next =
                    GetNextDlgTabItem(h, GetFocus(), (GetKeyState(VK_SHIFT as i32) < 0) as i32);
                SetFocus(next);
                continue;
            }
            if m.message == WM_KEYDOWN
                && m.wParam == VK_RETURN as usize
                && m.hwnd != h
                && m.hwnd != GetDlgItem(h, EDIT)
                && GetDlgCtrlID(m.hwnd) != panels::HELP_SEARCH
                && !options::field(GetDlgCtrlID(m.hwnd))
            {
                SendMessageW(m.hwnd, BM_CLICK, 0, 0);
                continue;
            }
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
