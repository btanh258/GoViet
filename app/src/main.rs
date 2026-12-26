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
#[path = "../../flyout.rs"]
mod flyout;
mod guide;
mod handoff;
mod instance;
mod mode_key;
mod options;
mod panels;
mod popup;
mod portable;
mod relaunch;
mod scrollbar;
#[path = "../../settings.rs"]
mod settings;
mod setup;
#[path = "../../shortcuts.rs"]
mod shortcuts;
mod startup;
#[cfg(test)]
mod tests;
mod transfer;
mod updater;
mod view;
const TITLE: *const u16 = w!("Gõ Việt 1.7.8");
// A running previous version may still hold an unsaved draft.
const RELEASE_CLASS: *const u16 = w!("GoViet.Telex.1.7.8");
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
const INSTALL: i32 = 105;
const HIDE: i32 = 106;
const OPEN: i32 = 107;
const EXIT: i32 = 108;
const HOME: i32 = 109;
const GUIDE: i32 = 110;
const KEYS: i32 = 111;
const OPTIONS: i32 = 112;
const EXPANSIONS: i32 = 117;
const QUICK_THEME: i32 = 118;
const TABS: [i32; 5] = [HOME, EXPANSIONS, KEYS, OPTIONS, GUIDE];
const HEADER: [i32; 6] = [HOME, EXPANSIONS, KEYS, OPTIONS, GUIDE, QUICK_THEME];
const PORTABLE: i32 = 113;
const TELEX: i32 = 114;
const VNI: i32 = 115;
const REENABLE: i32 = 116;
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
const MODE_CHANGE: u32 = WM_APP + 25;
fn icon_id() -> usize {
    if VIET.get() {
        1
    } else {
        2
    }
}
unsafe fn mode_icons(h: HWND) {
    VIET.set(assist::FLAGS.get() & telex::smart::ENGLISH == 0);
    for (index, size) in [
        (ICON_SMALL, GetSystemMetrics(SM_CXSMICON)),
        (ICON_BIG, GetSystemMetrics(SM_CXICON)),
    ] {
        let icon = LoadImageW(
            GetModuleHandleW(null()),
            icon_id() as _,
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        );
        if !icon.is_null() {
            SendMessageW(h, WM_SETICON, index as usize, icon as isize);
        }
    }
    if HAS_TRAY.get() {
        tray(h, NIM_MODIFY);
    }
}
const TRAY: u32 = WM_APP + 7;
const TRAY_RETRY: usize = 3003;
const TRAY_CLICK: usize = 3004;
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
 static INSTALLED:Cell<bool>=const{Cell::new(false)};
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
    let result = edit_message(h, msg, w, l);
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
        WM_KEYDOWN if !matches!(w, 16..=18 | 20 | 160..=165 | 8 | 27 | 65..=90 | 32 | 13 | 186..=192 | 219..=222 | 48..=57 | 106..=111) => {
            reset()
        }
        WM_CHAR if VIET.get() && !panels::held(VK_CONTROL) && !panels::held(VK_MENU) => {
            let c = char::from_u32(w as u32).unwrap_or_default();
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
unsafe fn tray(h: HWND, action: u32) -> bool {
    let mut icon = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: h,
        uID: 1,
        uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
        uCallbackMessage: TRAY,
        hIcon: LoadImageW(
            GetModuleHandleW(null()),
            icon_id() as _,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_SHARED,
        ),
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
    Shell_NotifyIconW(action, &icon) != 0
}
// Explorer may still be starting when the logon task fires.
// Retry only while the tray is missing, without opening the editor.
unsafe fn attach_tray(h: HWND) {
    KillTimer(h, TRAY_RETRY);
    let ready = !cfg!(test) && (tray(h, NIM_ADD) || tray(h, NIM_MODIFY));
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
    panels::installation_layout(h);
    refresh(h);
    panels::tips(h);
}

unsafe fn show(h: HWND) {
    prepare_editor(h);
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
    panels::focus(h);
}
fn tray_commands() -> &'static [i32] {
    if INSTALLED.get() {
        &[
            OPEN,
            VI,
            TELEX,
            assist::ABBR,
            assist::JOINED,
            assist::SPELL,
            assist::CAPS,
            QUICK_THEME,
            OPTIONS,
            options::UPDATE,
            INSTALL,
            EXIT,
        ]
    } else {
        &[
            OPEN,
            VI,
            TELEX,
            assist::ABBR,
            assist::JOINED,
            assist::SPELL,
            assist::CAPS,
            QUICK_THEME,
            OPTIONS,
            options::UPDATE,
            PORTABLE,
            INSTALL,
            EXIT,
        ]
    }
}
unsafe fn menu(h: HWND) {
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let commands: Vec<_> = tray_commands()
        .iter()
        .map(|&id| match id {
            VI if VIET.get() => EN,
            TELEX if !vni() => VNI,
            _ => id,
        })
        .collect();
    let items: Vec<_> = commands
        .iter()
        .map(|&id| {
            (
                match id {
                    OPEN => ui("Mở Gõ Việt", "Open Gõ Việt"),
                    VI => ui("Gõ tiếng Việt", "Type Vietnamese"),
                    EN => ui("Gõ tiếng Anh", "Type English"),
                    TELEX => ui("Đổi sang Telex", "Switch to Telex"),
                    VNI => ui("Đổi sang VNI", "Switch to VNI"),
                    EXIT => ui("Thoát ứng dụng", "Exit Gõ Việt"),
                    _ => view::caption(id),
                },
                if assist::toggle(id) { 0x2713 } else { 0 },
            )
        })
        .collect();
    if let Some(i) = flyout::choose(h, p.x, p.y, &items) {
        if matches!(commands[i], OPTIONS | options::UPDATE) {
            show(h);
        }
        command(h, commands[i]);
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
    for id in TABS.into_iter().flat_map(panels::ids).chain(HEADER) {
        let child = GetDlgItem(h, id);
        if !child.is_null()
            && id != EDIT
            && !matches!(
                id,
                EDIT_BAR | options::SCROLL | panels::HELP_SEARCH | panels::HELP_BAR
            )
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
        REENABLE,
        INSTALL,
        COPY,
        options::LOGIN,
        options::TRAY_LOGIN,
        options::AUTO,
        options::AUTO_BACKUP,
        options::ADMIN,
        options::UPDATE,
        options::DLLS,
    ] {
        let btn = GetDlgItem(h, id);
        if !btn.is_null() {
            SetWindowTextW(btn, wide(view::caption(id)).as_ptr());
            InvalidateRect(btn, null(), 1);
        }
    }
    InvalidateRect(h, null(), 1);
}
unsafe fn command(h: HWND, id: i32) {
    if !panels::available(id) || setup::blocked(id) {
        return;
    }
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
        | options::SORT_CODE..=options::AUTO_BACKUP
        | QUICK_THEME => {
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
            refresh(h);
            panels::tips(h);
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
            panels::tips(h);
            assist::forget();
            reset();
            refresh(h);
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
                refresh(h);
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
            if portable::enabled(){portable::stop();}
            else if popup::confirm(h,ui("Bật Portable","Start Portable"),ui("Mỗi lần bật Portable, Gõ Việt tự chuyển sang ENG (US) cho phiên này. Bàn phím mặc định và các bàn phím khác vẫn được giữ.\n\nKhông cần cài đặt hoặc quyền quản trị. Chỉ sửa chữ vừa gõ. Để gõ trong cửa sổ quản trị, xem Cài đặt → Hệ thống → Quyền quản trị. Gõ Việt sẽ nhớ trạng thái Portable.","Starting Portable switches this session to ENG (US). Your default and other keyboards are preserved.\n\nNo installation or administrator access required. Only newly typed text can be edited. For elevated windows, see Settings → System → Administrator. Gõ Việt remembers the Portable setting."),ui("Bật Portable","Start Portable")) && !portable::start_session(h){notice(h,ui("Không thể bật Portable. Hãy thử mở lại Gõ Việt.","Could not start Portable. Reopen Gõ Việt and try again."));}
            if previous != portable::enabled() && !startup::remember_portable(portable::enabled()) {
                notice(
                    h,
                    ui(
                        "Trạng thái Portable chỉ áp dụng cho phiên này.",
                        "Portable mode changed for this session only.",
                    ),
                );
            }
            refresh(h);
            panels::tips(h);
        }
        REENABLE => setup::keyboard::repair(h),
        INSTALL => setup::setup(h),
        HIDE => {
            options::flush(h);
            if HAS_TRAY.get() {
                ShowWindow(h, SW_HIDE);
                view::release_fonts();
                settings::clear_input_cache();
            } else {
                ShowWindow(h, SW_MINIMIZE);
            }
        }
        OPEN => show(h),
        EXIT => {
            DestroyWindow(h);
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
        WM_INPUT => {
            mode_key::input(h, l, w & 0xff == 1);
            DefWindowProcW(h, msg, w, l)
        }
        WM_CREATE => {
            transfer::auto::attach(h);
            mode_icons(h);
            // This message can only re-read the current account's preferences.
            ChangeWindowMessageFilterEx(h, MODE_CHANGE, MSGFLT_ALLOW, null_mut());
            ChangeWindowMessageFilterEx(h, setup::followup::REFRESH, MSGFLT_ALLOW, null_mut());
            if !cfg!(test) && !TRAY_ONLY.get() {
                attach_tray(h);
            }
            let deferred = TRAY_ONLY.replace(true);
            startup::sync_install(h, false);
            if !deferred {
                prepare_editor(h);
            }
            0
        }
        setup::usage::READY => {
            setup::usage::ready(h);
            0
        }
        setup::followup::REFRESH => {
            if !setup::busy() {
                setup::upgrade::reset_status();
                if setup::installed() != INSTALLED.get() {
                    options::reload_status(h);
                } else {
                    setup::keyboard::invalidate();
                    mode_key::sync(h);
                }
                panels::tips(h);
                refresh(h);
                setup::usage::request(h, false, true);
            }
            0
        }
        WM_SHOWWINDOW if w != 0 => {
            // Also covers a second instance restoring the hidden window.
            prepare_editor(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
            view::system_changed(h);
            DefWindowProcW(h, msg, w, l)
        }
        WM_POWERBROADCAST if w == PBT_APMRESUMEAUTOMATIC as usize => {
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
        MODE_CHANGE | WM_ACTIVATE if msg == MODE_CHANGE || (w & 65535) != 0 => {
            view::system_changed(h);
            let flags = settings::read();
            if (flags ^ assist::FLAGS.get()) & (telex::smart::ENGLISH | telex::smart::VNI) != 0 {
                transfer::auto::changed();
                assist::FLAGS.set(flags);
                portable::changed();
                mode_icons(h);
                reset();
                assist::forget();
                refresh(h);
                panels::tips(h);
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
                    refresh(h);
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
            if panels::PAGE.get() == GUIDE && l as HWND == GetDlgItem(h, panels::HELP_BAR) =>
        {
            panels::help_move(h, w);
            0
        }
        WM_MOUSEWHEEL if panels::PAGE.get() == GUIDE => {
            panels::help_wheel(h, w);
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
        WM_TIMER if w == transfer::auto::TIMER => {
            transfer::auto::tick(h);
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
        WM_TIMER if w == setup::TIMER => {
            setup::poll(h);
            0
        }
        WM_TIMER if w == options::TIMER => {
            options::flush(h);
            0
        }
        WM_TIMER if w == 1 => {
            KillTimer(h, 1);
            COPIED.set(false);
            refresh(h);
            0
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            view::paint(dc);
            EndPaint(h, &ps);
            0
        }
        WM_DRAWITEM if l != 0 => {
            view::button(&*(l as *const DRAWITEMSTRUCT));
            1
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
            view::button_brush(w as HDC, view::WHITE)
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
        WM_DESTROY => {
            mode_key::stop(h);
            setup::detach(h);
            KillTimer(h, TRAY_RETRY);
            KillTimer(h, TRAY_CLICK);
            portable::stop();
            options::flush(h);
            transfer::auto::detach(h);
            if HAS_TRAY.get() {
                tray(h, NIM_DELETE);
            }
            view::release_fonts();
            settings::clear_input_cache();
            DeleteObject(FONT.get());
            if !options::SMALL.get().is_null() {
                DeleteObject(options::SMALL.replace(null_mut()));
            }
            PostQuitMessage(0);
            0
        }
        TRAY if IsWindowEnabled(h) != 0 => {
            if l as u32 == NIN_BALLOONUSERCLICK && INSTALLED.get() {
                show(h);
                panels::command(h, panels::DATA);
                setup::usage::request(h, true, false);
            } else if l as u32 == WM_RBUTTONUP {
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
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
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
    let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut r = view::area(0, 0, 600, 594);
    AdjustWindowRectExForDpi(&mut r, style, 0, 0, GetDpiForSystem());
    let width = r.right - r.left;
    let height = r.bottom - r.top;
    CreateWindowExW(
        0,
        CLASS,
        TITLE,
        style,
        (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
        (GetSystemMetrics(SM_CYSCREEN) - height).max(0) / 2,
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
        if argument == setup::followup::ARG {
            assist::FLAGS.set(settings::read());
            setup::followup::run();
            return;
        }
        if matches!(
            argument.as_str(),
            setup::keyboard::ARG | setup::keyboard::FINISH
        ) {
            assist::FLAGS.set(settings::read());
            setup::keyboard::desktop_setup(
                argument == setup::keyboard::FINISH,
                std::env::args().nth(2),
            );
            return;
        }
        let start_in_tray = tray_launch(&argument);
        if matches!(
            argument.as_str(),
            "--install" | "--uninstall" | setup::CLEAN | setup::upgrade::ARG
        ) {
            std::process::exit(setup::helper(&argument) as i32);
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
        if startup::request_admin(&argument) {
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
        let mut after_update = argument == handoff::ARG;
        if let Some(change) = change {
            after_update = change.after_update;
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
        startup::migrate();
        // Wait until both the update handoff and any admin handoff are
        // acknowledged. Only the final owner may request a DLL update.
        if !(after_update && setup::upgrade::start(h, return_admin)) && INSTALLED.get() {
            setup::usage::request(h, false, after_update || start_in_tray);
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
