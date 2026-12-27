use super::*;
pub(super) mod browser;
mod files;
use std::path::{Path, PathBuf};
use view::{area, fill, px, rounded, text, BG, INK, LINE, MUTED, TEAL, WHITE};
const PATH: i32 = 3;
const LIST: i32 = 4;
const BROWSE: i32 = 5;
const NAME: i32 = 6;
const NAV: i32 = 7;
const CHOOSE: i32 = 8;
const WIDTH: i32 = 492;
const BAR: i32 = 9;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Buttons {
    Close,
    Confirm,
    Delete,
}
#[cfg(test)]
thread_local! {pub(super) static CANCEL_NEXT:Cell<bool>=const{Cell::new(false)};}
#[cfg(test)]
thread_local! {pub(super) static TEST_ROW:RefCell<Option<(String,String)>>=const{RefCell::new(None)};}
struct Sheet<'a> {
    title: &'a str,
    body: &'a str,
    action: &'a str,
    buttons: Buttons,
    height: i32,
    picker: bool,
    expansion: bool,
    result: Cell<i32>,
    wheel: Cell<i32>,
}
impl Sheet<'_> {
    unsafe fn paragraph(&self, dc: HDC, measure: bool) -> i32 {
        let font = view::font(16, false);
        let old = SelectObject(dc, font);
        let mut r = area(26, 77, 440, 0);
        r.bottom = px(self.height - 78);
        let flags = DT_WORDBREAK
            | DT_NOPREFIX
            | if measure {
                DT_CALCRECT
            } else {
                DT_END_ELLIPSIS
            };
        let s = wide(self.body);
        SetTextColor(dc, view::ink(INK));
        SetBkMode(dc, TRANSPARENT as _);
        DrawTextW(dc, s.as_ptr(), -1, &mut r, flags);
        SelectObject(dc, old);
        DeleteObject(font);
        (r.bottom - r.top) * 96 / GetDpiForSystem() as i32 + 3
    }
    unsafe fn paint(&self, dc: HDC) {
        fill(dc, area(0, 0, WIDTH, self.height), LINE);
        fill(dc, area(1, 1, WIDTH - 2, self.height - 2), BG);
        crate::badge::paint(
            dc,
            px(25),
            px(21),
            px(36),
            view::surface(BG),
            view::palette(),
        );
        text(dc, self.title, area(74, 19, 400, 40), 21, true, INK, 0);
        if self.expansion {
            for (y, label) in [
                (74, ui("Mã gõ tắt", "Shortcut")),
                (148, ui("Nội dung thay thế", "Replacement text")),
            ] {
                text(dc, label, area(26, y, 440, 22), 14, true, MUTED, 0);
                rounded(dc, area(25, y + 25, 442, 36), WHITE, LINE, 11);
            }
        } else if self.picker {
            text(dc, self.body, area(26, 68, 440, 22), 14, true, MUTED, 0);
            for r in [
                area(25, 94, 351, 36),
                area(25, 141, 442, 209),
                area(25, 386, 442, 36),
            ] {
                rounded(dc, r, WHITE, LINE, 11);
            }
            text(
                dc,
                ui("Tên tệp", "File name"),
                area(26, 359, 440, 22),
                14,
                true,
                MUTED,
                0,
            );
        } else {
            self.paragraph(dc, false);
        }
        fill(dc, area(25, self.height - 75, 442, 1), LINE);
    }
    unsafe fn button(&self, b: &DRAWITEMSTRUCT) {
        let id = b.CtlID as i32;
        let label = match id {
            IDOK => self.action,
            BROWSE => ui("Duyệt", "Browse"),
            _ => ui("Hủy", "Cancel"),
        };
        let primary = id == IDOK;
        let bg = if primary && self.buttons == Buttons::Delete {
            if b.itemState & ODS_SELECTED != 0 {
                0x26257d
            } else if b.itemState & ODS_FOCUS != 0 {
                0x3736bc
            } else {
                0x36349e
            }
        } else {
            view::button_fill(b, if primary { TEAL } else { WHITE }, primary)
        };
        // The red destructive action keeps a light label even when the
        // theme uses dark lettering on a pale accent.
        let (edge, ink) = if primary && self.buttons == Buttons::Delete {
            (bg, 0xfefefe)
        } else if primary {
            (bg, WHITE)
        } else {
            (LINE, INK)
        };
        let r = b.rcItem;
        rounded(b.hDC, r, bg, edge, 10);
        text(b.hDC, label, r, 15, true, ink, DT_CENTER);
    }
}
unsafe extern "system" fn proc(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    data: usize,
) -> isize {
    let s = &*(data as *const Sheet<'_>);
    let has_list = s.picker;
    match msg {
        scrollbar::MOVE_TO if has_list && l as HWND == GetDlgItem(h, BAR) => {
            files::move_to(h, w);
            0
        }
        WM_MOUSEWHEEL if has_list => {
            let delta = s.wheel.get() + (w >> 16) as i16 as i32;
            s.wheel.set(delta % 120);
            let top = SendDlgItemMessageW(h, LIST, LB_GETTOPINDEX, 0, 0).max(0) as usize;
            files::move_to(h, top.saturating_add_signed(-(delta / 120) as isize));
            0
        }
        WM_VSCROLL if has_list && l as HWND == GetDlgItem(h, BAR) => {
            SendDlgItemMessageW(h, LIST, WM_VSCROLL, w, 0);
            0
        }
        WM_CLOSE => {
            s.result.set(IDCANCEL);
            // A synchronous close can be delivered inside GetMessage. Queue
            // a wakeup so the modal loop checks the result without a new click.
            PostMessageW(h, WM_NULL, 0, 0);
            0
        }
        WM_COMMAND => {
            let id = (w & 65535) as i32;
            match (id, (w >> 16) as u32) {
                (IDOK | IDCANCEL | BROWSE, 0) => s.result.set(id),
                (LIST, LBN_DBLCLK) => s.result.set(CHOOSE),
                (LIST, LBN_SELCHANGE) => s.result.set(LIST),
                _ => {}
            }
            if s.result.get() != 0 {
                PostMessageW(h, WM_NULL, 0, 0);
            }
            0
        }
        WM_NCHITTEST => {
            let mut p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            ScreenToClient(h, &mut p);
            if p.y < px(64) {
                HTCAPTION as _
            } else {
                HTCLIENT as _
            }
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            s.paint(dc);
            EndPaint(h, &ps);
            0
        }
        WM_PRINTCLIENT => {
            s.paint(w as HDC);
            0
        }
        WM_CTLCOLORBTN => view::button_brush(w as HDC, BG),
        WM_DRAWITEM if l != 0 => {
            let b = &*(l as *const DRAWITEMSTRUCT);
            s.button(b);
            1
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            SetTextColor(w as HDC, view::ink(INK));
            view::button_brush(w as HDC, WHITE)
        }
        WM_ERASEBKGND => 1,
        _ => DefSubclassProc(h, msg, w, l),
    }
}
// Store the folder path once, even for large directories. Variant order
// puts the parent first, then subfolders, then files.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Entry {
    Parent,
    Folder(std::ffi::OsString),
    File(std::ffi::OsString),
}
impl Entry {
    fn path(&self, base: &Path) -> Option<PathBuf> {
        match self {
            Self::Parent => base.parent().map(Path::to_owned),
            Self::Folder(name) | Self::File(name) => Some(base.join(name)),
        }
    }
}
struct Picker<'a> {
    dir: PathBuf,
    ext: &'a str,
    default: &'a str,
    entries: Vec<Entry>,
    chosen: Option<PathBuf>,
}
unsafe fn read(h: HWND, id: i32) -> String {
    let edit = GetDlgItem(h, id);
    let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
    let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..n as usize])
}
unsafe fn set(h: HWND, id: i32, value: &Path) {
    SetDlgItemTextW(h, id, wide(&value.to_string_lossy()).as_ptr());
}
impl Picker<'_> {
    fn folder_only(&self) -> bool {
        self.ext == "gvbackup" && !self.default.is_empty()
    }
    fn scan(&self, dir: &Path) -> std::io::Result<Vec<Entry>> {
        let mut rows = Vec::new();
        if dir.parent().is_some() {
            rows.push(Entry::Parent);
        }
        for entry in std::fs::read_dir(dir)?.flatten() {
            let name = entry.file_name();
            let folder = match entry.file_type() {
                Ok(kind) if !kind.is_symlink() => kind.is_dir(),
                _ => entry.path().is_dir(),
            };
            if folder {
                rows.push(Entry::Folder(name));
            } else if !self.folder_only()
                && Path::new(&name)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case(self.ext))
            {
                rows.push(Entry::File(name));
            }
        }
        rows.sort_unstable();
        Ok(rows)
    }
    unsafe fn dialog(
        &self,
        folder: &Path,
        name: &str,
    ) -> windows::core::Result<windows::Win32::UI::Shell::IFileDialog> {
        use windows::{
            core::HSTRING,
            Win32::{
                System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
                UI::Shell::{Common::COMDLG_FILTERSPEC, *},
            },
        };
        let save = !self.default.is_empty();
        let class = if save && !self.folder_only() {
            FileSaveDialog
        } else {
            FileOpenDialog
        };
        let dialog: IFileDialog = CoCreateInstance(&class, None, CLSCTX_INPROC_SERVER)?;
        // The application confirms replacement after the user picks the folder.
        let flags = FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR | FOS_DONTADDTORECENT | FOS_PATHMUSTEXIST;
        if self.folder_only() {
            dialog.SetOptions(flags | FOS_PICKFOLDERS | FOS_FILEMUSTEXIST)?;
        } else {
            dialog.SetOptions(
                flags
                    | FOS_STRICTFILETYPES
                    | if save {
                        FOS_NOTESTFILECREATE
                    } else {
                        FOS_FILEMUSTEXIST
                    },
            )?;
            let filter = wide(&format!("*.{}", self.ext));
            let label = wide(&format!(
                "{} (*.{})",
                self.ext.to_ascii_uppercase(),
                self.ext
            ));
            dialog.SetFileTypes(&[COMDLG_FILTERSPEC {
                pszName: windows::core::PCWSTR(label.as_ptr()),
                pszSpec: windows::core::PCWSTR(filter.as_ptr()),
            }])?;
            dialog.SetDefaultExtension(&HSTRING::from(self.ext))?;
        }
        dialog.SetOkButtonLabel(&HSTRING::from(ui("Chọn", "Select")))?;
        let folder = if folder.is_dir() { folder } else { &self.dir };
        if let Ok(item) =
            SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(folder), None)
        {
            dialog.SetFolder(&item)?;
        }
        if !self.folder_only() && !name.is_empty() {
            dialog.SetFileName(&HSTRING::from(name))?;
        }
        Ok(dialog)
    }
    unsafe fn browse(&self, h: HWND, folder: &Path) -> windows::core::Result<Option<PathBuf>> {
        let name = read(h, NAME);
        let entered = Path::new(name.trim().trim_matches('"'));
        let folder = entered
            .parent()
            .filter(|p| p.is_absolute())
            .unwrap_or(folder);
        let folder = if folder.is_dir() { folder } else { &self.dir };
        let name = entered.file_name().and_then(|s| s.to_str()).unwrap_or("");
        // Keep the original in-process dialog available on systems where
        // launching a second copy of the executable is blocked.
        if let Ok(selection) = browser::choose(self, h, folder, name) {
            return Ok(selection);
        }
        self.show_native(h, folder, name)
    }
    unsafe fn show_native(
        &self,
        h: HWND,
        folder: &Path,
        name: &str,
    ) -> windows::core::Result<Option<PathBuf>> {
        use std::os::windows::ffi::OsStringExt;
        use windows::Win32::{Foundation, System::Com::*, UI::Shell::SIGDN_FILESYSPATH};
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = (|| {
            let dialog = self.dialog(folder, name)?;
            match dialog.Show(Some(Foundation::HWND(h))) {
                Err(e) if e.code() == Foundation::ERROR_CANCELLED.to_hresult() => return Ok(None),
                Err(e) => return Err(e),
                Ok(()) => {}
            }
            let value = dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = std::ffi::OsString::from_wide(value.as_wide());
            CoTaskMemFree(Some(value.0.cast()));
            Ok(Some(PathBuf::from(path)))
        })();
        CoUninitialize();
        result
    }
    unsafe fn apply_browse(&mut self, h: HWND, path: Option<PathBuf>) {
        let Some(path) = path else {
            return;
        };
        if self.folder_only() {
            self.change(h, path);
            SetFocus(GetDlgItem(h, IDOK));
            return;
        }
        let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
            return;
        };
        self.change(h, folder.to_owned());
        if self.dir == folder {
            set(h, NAME, Path::new(name));
            if let Some(pos) = self
                .entries
                .iter()
                .position(|p| matches!(p,Entry::File(n) if n==name))
            {
                SendDlgItemMessageW(h, LIST, LB_SETCURSEL, pos, 0);
            }
            SetFocus(GetDlgItem(h, IDOK));
        }
    }
    unsafe fn change(&mut self, h: HWND, path: PathBuf) {
        let Ok(rows) = self.scan(&path) else {
            info(
                h,
                ui(
                    "Không mở được thư mục. Hãy kiểm tra đường dẫn và quyền truy cập.",
                    "Could not open the folder. Check its path and permissions.",
                ),
            );
            set(h, PATH, &self.dir);
            return;
        };
        self.dir = path;
        self.entries = rows;
        set(h, PATH, &self.dir);
        let list = GetDlgItem(h, LIST);
        SendMessageW(list, WM_SETREDRAW, 0, 0);
        SendMessageW(list, LB_RESETCONTENT, 0, 0);
        // LISTBOX copies each label. Reuse one UTF-16 buffer even for
        // directories containing thousands of files.
        use std::os::windows::ffi::OsStrExt;
        let mut label = Vec::new();
        for row in &self.entries {
            label.clear();
            match row {
                Entry::Parent => {
                    label.extend(ui("  ..   Thư mục cha", "  ..   Parent folder").encode_utf16())
                }
                Entry::Folder(name) | Entry::File(name) => {
                    let prefix = if matches!(row, Entry::Folder(_)) {
                        "  ›   "
                    } else {
                        "      "
                    };
                    label.extend(prefix.encode_utf16());
                    label.extend(name.encode_wide());
                }
            }
            label.push(0);
            SendMessageW(list, LB_ADDSTRING, 0, label.as_ptr() as isize);
        }
        files::layout(h);
        SendMessageW(list, WM_SETREDRAW, 1, 0);
        InvalidateRect(list, null(), 1);
    }
    unsafe fn event(&mut self, h: HWND, id: i32) -> bool {
        let dir = self.dir.join(read(h, PATH).trim().trim_matches('"'));
        let path = match id {
            BROWSE => {
                match self.browse(h, &dir) {
                    Ok(path) => self.apply_browse(h, path),
                    Err(_) => info(
                        h,
                        ui(
                            "Không mở được cửa sổ Duyệt. Hãy nhập đường dẫn thư mục.",
                            "Could not open the browser. Enter the folder path.",
                        ),
                    ),
                }
                return false;
            }
            NAV if self.folder_only() || dir.is_dir() => {
                self.change(h, dir);
                return false;
            }
            NAV => dir,
            LIST | CHOOSE => {
                let pos = SendDlgItemMessageW(h, LIST, LB_GETCURSEL, 0, 0) as usize;
                let Some(path) = self.entries.get(pos).and_then(|e| e.path(&self.dir)) else {
                    return false;
                };
                if !path.is_dir() {
                    if self.folder_only() {
                        self.change(h, self.dir.clone());
                        return false;
                    }
                    set(h, NAME, Path::new(path.file_name().unwrap_or_default()));
                }
                if id == LIST {
                    return false;
                }
                path
            }
            _ if self.folder_only() => dir.join(transfer::BACKUP_NAME),
            _ => {
                let name = read(h, NAME);
                let name = name.trim().trim_matches('"');
                if name.is_empty() {
                    info(
                        h,
                        ui(
                            "Hãy chọn tệp hoặc nhập tên tệp.",
                            "Choose a file or enter its name.",
                        ),
                    );
                    return false;
                }
                dir.join(name)
            }
        };
        if path.is_dir() {
            self.change(h, path);
            return false;
        }
        let save = !self.default.is_empty();
        let path = if save && path.extension().is_none() {
            path.with_extension(self.ext)
        } else {
            path
        };
        if !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(self.ext))
        {
            info(
                h,
                &ui_format!(
                    "Hãy chọn tệp có đuôi .{}.",
                    "Choose a file ending in .{}.",
                    self.ext
                ),
            );
            return false;
        }
        if !path.parent().is_some_and(|d| d.is_dir()) || (!save && !path.is_file()) {
            info(
                h,
                ui(
                    "Không tìm thấy tệp hoặc thư mục. Hãy kiểm tra đường dẫn.",
                    "File or folder not found. Check the path.",
                ),
            );
            return false;
        }
        if save
            && path.exists()
            && !confirm(
                h,
                ui("Ghi đè tệp", "Replace file"),
                &ui_format!(
                    "Thay nội dung tệp hiện có?\n\n{}",
                    "Replace the contents of this file?\n\n{}",
                    path.display()
                ),
                ui("Ghi đè", "Replace"),
            )
        {
            return false;
        }
        self.chosen = Some(path);
        true
    }
}
unsafe fn modal(
    owner: HWND,
    title: &str,
    body: &str,
    action: &str,
    buttons: Buttons,
    file: Option<&mut Picker<'_>>,
) -> bool {
    dialog(owner, title, body, action, buttons, Content::Standard(file))
}
pub(super) unsafe fn expansion(h: HWND, pair: &mut (String, String), add: bool) -> bool {
    let title = if add {
        ui("Thêm mã gõ tắt", "Add expansion")
    } else {
        ui("Sửa mã gõ tắt", "Edit expansion")
    };
    dialog(
        h,
        title,
        "",
        ui("Áp dụng", "Apply"),
        Buttons::Confirm,
        Content::Expansion(pair),
    )
}
enum Content<'a, 'b> {
    Standard(Option<&'a mut Picker<'b>>),
    Expansion(&'a mut (String, String)),
}
unsafe fn dialog(
    owner: HWND,
    title: &str,
    body: &str,
    action: &str,
    buttons: Buttons,
    content: Content<'_, '_>,
) -> bool {
    let (mut file, mut pair) = match content {
        Content::Standard(f) => (f, None),
        Content::Expansion(pair) => (None, Some(pair)),
    };
    let mut sheet = Sheet {
        title,
        body,
        action,
        buttons,
        height: 516,
        picker: file.is_some(),
        expansion: pair.is_some(),
        result: Cell::new(0),
        wheel: Cell::new(0),
    };
    let mut bounds = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as _,
        ..Default::default()
    };
    GetMonitorInfoW(
        MonitorFromWindow(owner, MONITOR_DEFAULTTOPRIMARY),
        &mut bounds,
    );
    let work = bounds.rcWork;
    if sheet.expansion {
        sheet.height = 302;
    } else if !sheet.picker {
        let dc = GetDC(owner);
        sheet.height = (sheet.paragraph(dc, true) + 175)
            .min(96 * (work.bottom - work.top) / GetDpiForSystem() as i32);
        ReleaseDC(owner, dc);
    }
    let mut center = work;
    if IsWindowVisible(owner) != 0 && IsIconic(owner) == 0 {
        GetWindowRect(owner, &mut center);
    }
    let (width, height) = (px(WIDTH), px(sheet.height));
    let x = ((center.left + center.right - width) / 2)
        .min(work.right - width)
        .max(work.left);
    let y = ((center.top + center.bottom - height) / 2)
        .min(work.bottom - height)
        .max(work.top);
    let old = GetFocus();
    let inst = GetModuleHandleW(null());
    // A STATIC control can repaint its own system background independently
    // of our child controls. Use a plain window and own the whole surface.
    let class = w!("GoViet.Popup");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(DefWindowProcW),
        lpszClassName: class,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        hInstance: inst,
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
        return false;
    }
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW,
        class,
        wide(title).as_ptr(),
        WS_POPUP | WS_CLIPCHILDREN,
        x,
        y,
        width,
        height,
        owner,
        null_mut(),
        inst,
        null(),
    );
    if h.is_null() {
        return false;
    }
    view::window_frame(h);
    if SetWindowSubclass(h, Some(proc), 1, &sheet as *const _ as usize) == 0 {
        DestroyWindow(h);
        return false;
    }
    let font = view::font(15, false);
    let create = |class, label: &str, id, style: u32, x, y, w, hgt| {
        let c = CreateWindowExW(
            0,
            class,
            wide(label).as_ptr(),
            WS_CHILD | WS_TABSTOP | WS_VISIBLE | style,
            px(x),
            px(y),
            px(w),
            px(hgt),
            h,
            id as HMENU,
            inst,
            null(),
        );
        if matches!(id, NAME | PATH) {
            SetWindowSubclass(c, Some(context), 7, 0);
        }
        SendMessageW(c, WM_SETFONT, font as _, 1);
        c
    };
    let button = BS_OWNERDRAW as u32;
    let mut focus = if buttons == Buttons::Delete {
        IDCANCEL
    } else {
        IDOK
    };
    if let Some(row) = pair.as_ref() {
        for (id, s, y, n) in [(10, &row.0, 106, 16), (11, &row.1, 180, 60)] {
            let field = create(
                w!("EDIT"),
                s,
                id,
                (ES_AUTOHSCROLL | ES_MULTILINE) as _,
                36,
                y,
                418,
                22,
            );
            options::attach_edit(field, n);
        }
        focus = 10;
        reset();
    }
    if let Some(p) = file.as_mut() {
        create(w!("EDIT"), "", PATH, ES_AUTOHSCROLL as _, 34, 101, 332, 23);
        create(
            w!("BUTTON"),
            ui("Duyệt", "Browse"),
            BROWSE,
            button,
            383,
            94,
            84,
            36,
        );
        let list = create(
            w!("LISTBOX"),
            "",
            LIST,
            LBS_NOTIFY as u32 | LBS_NOINTEGRALHEIGHT as u32,
            30,
            146,
            432,
            199,
        );
        files::attach(h, list);
        create(
            w!("EDIT"),
            p.default,
            NAME,
            ES_AUTOHSCROLL as _,
            34,
            393,
            422,
            23,
        );
        p.change(h, p.dir.clone());
        focus = if p.folder_only() {
            SendDlgItemMessageW(h, NAME, EM_SETREADONLY, 1, 0);
            PATH
        } else {
            NAME
        };
    }
    if sheet.buttons != Buttons::Close {
        create(
            w!("BUTTON"),
            ui("Hủy", "Cancel"),
            IDCANCEL,
            button,
            217,
            sheet.height - 57,
            102,
            36,
        );
    }
    create(
        w!("BUTTON"),
        action,
        IDOK,
        button,
        329,
        sheet.height - 57,
        138,
        36,
    );
    let disable = IsWindowEnabled(owner) != 0;
    if disable {
        EnableWindow(owner, 0);
    }
    #[cfg(test)]
    {
        if sheet.expansion {
            if let Some((code, value)) = TEST_ROW.take() {
                SetDlgItemTextW(h, 10, wide(&code).as_ptr());
                SetDlgItemTextW(h, 11, wide(&value).as_ptr());
            }
        }
        let cancel = CANCEL_NEXT.replace(false);
        let preview = if cancel && buttons == Buttons::Delete {
            assert_eq!(focus, IDCANCEL);
            Some(if view::dark() {
                "target/dark-popup.bmp"
            } else {
                "target/delete-preview.bmp"
            })
        } else if sheet.picker && file.as_ref().is_some_and(|p| p.ext == "toml") {
            // Keep the rendering fixture independent of local files and usernames.
            SetDlgItemTextW(h, PATH, w!("C:\\Gõ Việt"));
            SendDlgItemMessageW(h, LIST, LB_RESETCONTENT, 0, 0);
            for label in ["  ..   Thư mục cha", "  ›   Bản sao lưu", "  Go-tat.txt"] {
                SendDlgItemMessageW(h, LIST, LB_ADDSTRING, 0, wide(label).as_ptr() as _);
            }
            files::test_scroll(h);
            Some(if view::dark() {
                "target/dark-picker.bmp"
            } else {
                "target/picker-preview.bmp"
            })
        } else {
            None
        };
        if let Some(path) = preview {
            super::tests::bitmap(width, height, path, |dc| {
                SendMessageW(h, WM_PRINTCLIENT, dc as usize, PRF_CLIENT as _);
                for id in [PATH, LIST, BAR, NAME, BROWSE, IDCANCEL, IDOK] {
                    let child = GetDlgItem(h, id);
                    if child.is_null() || GetWindowLongW(child, GWL_STYLE) as u32 & WS_VISIBLE == 0
                    {
                        continue;
                    }
                    let mut pos = POINT::default();
                    MapWindowPoints(child, h, &mut pos, 1);
                    let save = SaveDC(dc);
                    SetViewportOrgEx(dc, pos.x, pos.y, null_mut());
                    let mut rect = RECT::default();
                    GetClientRect(child, &mut rect);
                    IntersectClipRect(dc, 0, 0, rect.right, rect.bottom);
                    SendMessageW(
                        child,
                        WM_PRINTCLIENT,
                        dc as usize,
                        (PRF_CLIENT | PRF_ERASEBKGND) as _,
                    );
                    if matches!(id, BROWSE | IDCANCEL | IDOK) {
                        for x in [0, rect.right - 1] {
                            for y in [0, rect.bottom - 1] {
                                assert_eq!(
                                    GetPixel(dc, x, y),
                                    view::surface(BG),
                                    "square corner on {id}"
                                );
                            }
                        }
                        let aa = (0..px(9)).any(|x| {
                            let color = GetPixel(dc, x, 0);
                            ![BG, WHITE, LINE, TEAL, 0x36349e]
                                .map(view::surface)
                                .contains(&color)
                        });
                        assert!(aa, "button {id} lacks antialiasing");
                    }
                    RestoreDC(dc, save);
                }
            });
        }
        let button = GetDlgItem(h, if cancel { IDCANCEL } else { IDOK });
        debug_assert!(!button.is_null());
        if sheet.picker {
            debug_assert!(!GetDlgItem(h, LIST).is_null());
            PostMessageW(h, WM_CLOSE, 0, 0);
        } else {
            PostMessageW(button, BM_CLICK, 0, 0);
        }
    }
    #[cfg(not(test))]
    {
        ShowWindow(h, SW_SHOWNORMAL);
        SetForegroundWindow(h);
        SetFocus(GetDlgItem(h, focus));
    }
    let mut m = MSG::default();
    let mut ok = false;
    while IsWindow(h) != 0 {
        let r = GetMessageW(&mut m, null_mut(), 0, 0);
        if r <= 0 {
            if r == 0 {
                PostQuitMessage(m.wParam as i32);
            }
            break;
        }
        navigation(&m);
        let mut dispatch = true;
        if m.message == WM_KEYDOWN && (m.hwnd == h || IsChild(h, m.hwnd) != 0) {
            let ctrl = GetDlgCtrlID(m.hwnd);
            match m.wParam as u16 {
                VK_ESCAPE => {
                    sheet.result.set(IDCANCEL);
                    dispatch = false;
                }
                VK_RETURN => {
                    sheet.result.set(match ctrl {
                        PATH => NAV,
                        LIST if sheet.picker => CHOOSE,
                        BROWSE | IDCANCEL => ctrl,
                        _ => IDOK,
                    });
                    dispatch = false;
                }
                VK_TAB => {
                    SetFocus(GetNextDlgTabItem(
                        h,
                        GetFocus(),
                        (GetKeyState(VK_SHIFT as i32) < 0) as i32,
                    ));
                    dispatch = false;
                }
                65 if matches!(ctrl, NAME | PATH | 10 | 11)
                    && GetKeyState(VK_CONTROL as i32) < 0 =>
                {
                    SendMessageW(m.hwnd, EM_SETSEL, 0, -1);
                    dispatch = false;
                }
                _ => {}
            }
        }
        if dispatch {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        let id = sheet.result.replace(0);
        if id == IDCANCEL {
            break;
        }
        if id != 0 && file.as_mut().map_or(id == IDOK, |p| p.event(h, id)) {
            if let Some(row) = pair.as_mut() {
                **row = (read(h, 10).trim().into(), read(h, 11).trim().into());
            }
            ok = true;
            break;
        }
    }
    if disable {
        EnableWindow(owner, 1);
    }
    DestroyWindow(h);
    DeleteObject(font);
    if disable && IsWindowVisible(owner) != 0 {
        SetActiveWindow(owner);
        if IsWindow(old) != 0 {
            SetFocus(old);
        }
    }
    ok
}
pub unsafe fn info(h: HWND, body: &str) {
    modal(
        h,
        "Gõ Việt",
        body,
        ui("Đóng", "Close"),
        Buttons::Close,
        None,
    );
}
pub unsafe fn confirm(h: HWND, title: &str, body: &str, action: &str) -> bool {
    modal(h, title, body, action, Buttons::Confirm, None)
}
pub(super) unsafe fn confirm_delete(h: HWND, body: &str) -> bool {
    modal(
        h,
        ui("Xóa mã gõ tắt?", "Delete shortcut?"),
        body,
        ui("Xóa mã", "Delete"),
        Buttons::Delete,
        None,
    )
}
pub unsafe fn file(
    h: HWND,
    title: &str,
    ext: &str,
    default: &str,
    initial: Option<PathBuf>,
) -> Option<PathBuf> {
    let dir = initial
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .map(|p| p.join("Downloads"))
                .filter(|p| p.is_dir())
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let mut picker = Picker {
        dir,
        ext,
        default,
        entries: vec![],
        chosen: None,
    };
    let hint = if picker.folder_only() {
        ui(
            "Chọn thư mục lưu GoViet.gvbackup",
            "Choose a folder for GoViet.gvbackup",
        )
        .to_owned()
    } else {
        ui_format!(
            "Thư mục   •   Duyệt để chọn tệp .{ext}",
            "Folder   •   Browse to choose a .{ext} file"
        )
    };
    modal(
        h,
        title,
        &hint,
        if default.is_empty() {
            ui("Mở tệp", "Open")
        } else {
            ui("Lưu tệp", "Save")
        },
        Buttons::Confirm,
        Some(&mut picker),
    );
    picker.chosen
}

pub unsafe extern "system" fn context(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    if msg != WM_CONTEXTMENU {
        return DefSubclassProc(h, msg, w, l);
    }
    let mut p = POINT {
        x: l as i16 as i32,
        y: (l >> 16) as i16 as i32,
    };
    if l == -1 {
        GetCaretPos(&mut p);
        ClientToScreen(h, &mut p);
    }
    let items = [
        (ui("Hoàn tác", "Undo"), 0),
        (ui("Cắt", "Cut"), 0),
        (ui("Sao chép", "Copy"), 0),
        (ui("Dán", "Paste"), 0),
        (ui("Chọn tất cả", "Select all"), 0),
    ];
    if let Some(i) = flyout::choose(h, p.x, p.y, &items) {
        if i == 4 {
            SendMessageW(h, EM_SETSEL, 0, -1);
        } else {
            SendMessageW(h, [WM_UNDO, WM_CUT, WM_COPY, WM_PASTE][i], 0, 0);
        }
    }
    0
}
#[test]
fn browse_filters_and_paths() {
    use windows::Win32::{
        System::Com::*,
        UI::Shell::{FOS_DONTADDTORECENT, FOS_FILEMUSTEXIST, FOS_NOCHANGEDIR, FOS_OVERWRITEPROMPT},
    };
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let root = std::env::temp_dir().join(format!("Gõ Việt kiểm thử {}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let make = |class, owner: HWND, id: i32| {
            CreateWindowExW(
                0,
                class,
                w!(""),
                if owner.is_null() { WS_POPUP } else { WS_CHILD },
                0,
                0,
                100,
                30,
                owner,
                id as HMENU,
                GetModuleHandleW(null()),
                null(),
            )
        };
        let h = make(w!("STATIC"), null_mut(), 0);
        assert!(!h.is_null());
        for (class, id) in [
            (w!("EDIT"), PATH),
            (w!("EDIT"), NAME),
            (w!("BUTTON"), IDOK),
            (w!("LISTBOX"), LIST),
        ] {
            assert!(!make(class, h, id).is_null());
        }
        for (ext, default) in [
            ("txt", ""),
            ("gvbackup", ""),
            ("txt", "Go-tat.txt"),
            ("gvbackup", "GoViet.gvbackup"),
        ] {
            let mut picker = Picker {
                dir: root.clone(),
                ext,
                default,
                entries: vec![],
                chosen: None,
            };
            let dialog = picker.dialog(&root, default).unwrap();
            let flags = dialog.GetOptions().unwrap();
            assert!(flags.contains(FOS_NOCHANGEDIR | FOS_DONTADDTORECENT));
            assert_eq!(
                flags.contains(FOS_FILEMUSTEXIST),
                default.is_empty() || picker.folder_only()
            );
            assert!(!flags.contains(FOS_OVERWRITEPROMPT));
            drop(dialog);
            assert_eq!(
                flags.contains(windows::Win32::UI::Shell::FOS_PICKFOLDERS),
                picker.folder_only()
            );
            if picker.folder_only() {
                let folder = root.join("Dữ liệu");
                std::fs::create_dir(&folder).unwrap();
                picker.apply_browse(h, Some(folder.clone()));
                set(h, NAME, Path::new("old.gvbackup"));
                assert!(picker.event(h, IDOK));
                assert_eq!(picker.chosen, Some(folder.join("GoViet.gvbackup")));
                std::fs::remove_dir(folder).unwrap();
                continue;
            }
            let name = format!("Tên có dấu.{ext}");
            let path = root.join(&name);
            if default.is_empty() {
                std::fs::write(&path, b"demo").unwrap();
            }
            picker.apply_browse(h, Some(path.clone()));
            assert_eq!(PathBuf::from(read(h, PATH)), root);
            assert_eq!(read(h, NAME), name);
            assert!(picker.chosen.is_none());
            picker.apply_browse(h, None);
            assert_eq!(read(h, NAME), name);
            assert!(picker.event(h, IDOK));
            assert_eq!(picker.chosen.as_ref(), Some(&path));
            assert_eq!(picker.entries[0].path(&root).as_deref(), root.parent());
            if default.is_empty() {
                std::fs::remove_file(path).unwrap();
            } else {
                assert!(!path.exists());
            }
        }
        DestroyWindow(h);
        std::fs::remove_dir(root).unwrap();
        CoUninitialize();
    }
}
#[test]
fn dialogs() {
    unsafe {
        assert!(confirm(
            null_mut(),
            ui("Xác nhận", "Confirm"),
            "Bạn muốn bật Portable?",
            ui("Bật Portable", "Start Portable")
        ));
        let path = std::env::current_dir().unwrap();
        let mut picker = Picker {
            dir: path.clone(),
            ext: "toml",
            default: "",
            entries: Vec::new(),
            chosen: None,
        };
        assert!(picker
            .scan(&path)
            .unwrap()
            .contains(&Entry::File("Cargo.toml".into())));
        assert!(!modal(
            null_mut(),
            ui("Nhập bảng gõ tắt", "Import text expansions"),
            "Thư mục   •   Duyệt để chọn tệp .txt",
            "Mở tệp",
            Buttons::Confirm,
            Some(&mut picker)
        ));
        assert!(picker.chosen.is_none());
        let before = assist::FLAGS.get();
        assist::FLAGS.set(before | telex::smart::DARK);
        assert!(!modal(
            null_mut(),
            "Nhập bảng gõ tắt",
            "Thư mục   •   Duyệt để chọn tệp .txt",
            "Mở tệp",
            Buttons::Confirm,
            Some(&mut picker)
        ));
        assist::FLAGS.set(before);
    }
}

#[test]
fn focused_close_button_has_uniform_fill() {
    unsafe {
        let sheet = Sheet {
            title: "Gõ Việt",
            body: "",
            action: "Đóng",
            buttons: Buttons::Close,
            height: 220,
            picker: false,
            expansion: false,
            result: Cell::new(0),
            wheel: Cell::new(0),
        };
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, px(138), px(36));
        let old = SelectObject(dc, bitmap);
        for keyboard in [false, true] {
            KEY_NAV.set(keyboard);
            let b = DRAWITEMSTRUCT {
                hDC: dc,
                CtlID: IDOK as _,
                itemState: ODS_FOCUS,
                rcItem: area(0, 0, 138, 36),
                ..Default::default()
            };
            sheet.button(&b);
            let expected = view::surface(view::button_fill(&b, TEAL, true));
            for x in px(2)..px(136) {
                for y in px(2)..px(34) {
                    if (px(13)..px(125)).contains(&x) && (y < px(8) || y >= px(28))
                        || (px(11)..px(25)).contains(&y) && (x < px(30) || x >= px(108))
                    {
                        assert_eq!(
                            GetPixel(dc, x, y),
                            expected,
                            "unexpected outline at {x},{y}"
                        );
                    }
                }
            }
        }
        KEY_NAV.set(false);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
    }
}
