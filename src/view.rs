use super::assist::{ACCENTS, SPELL};
use super::*;
thread_local! {
    static WINDOWS_DARK: Cell<bool> = const {Cell::new(false)};
}
pub fn dark() -> bool {
    settings::use_dark(assist::FLAGS.get(), || WINDOWS_DARK.get())
}
pub unsafe fn system_changed(h: HWND) {
    if assist::FLAGS.get() & telex::smart::SYSTEM_THEME == 0 {
        return;
    }
    let now = settings::windows_dark();
    if WINDOWS_DARK.replace(now) == now {
        return;
    }
    apply_theme(h);
    mode_icons(h);
    panels::tips(h);
    let popup = GetLastActivePopup(h);
    if popup != h && !popup.is_null() {
        window_frame(popup);
        RedrawWindow(
            popup,
            null(),
            null_mut(),
            RDW_ALLCHILDREN | RDW_INVALIDATE | RDW_ERASE,
        );
    }
}

// Win32 uses COLORREF (BGR). Keep the drawing palette in sRGB.
const fn bgr(rgb: u32) -> u32 {
    rgb.swap_bytes() >> 8
}
const EDITOR_RADIUS: i32 = 15;
pub(crate) mod buffer;
pub(crate) mod hover;
pub(crate) mod icons;
mod scenery;
mod seasonal;
pub(crate) use scenery::discard as discard_draft;
pub(crate) use scenery::fade;
#[cfg(test)]
pub use scenery::illustrated;
pub use scenery::paint_edit;
pub(crate) use scenery::{badge_mark, banner, language_flag, menu_header, season_icon};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub text: u32,
    pub muted: u32,
    pub line: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub tint: u32,
    soft: u32,
    pressed: u32,
}
impl Palette {
    const fn new(rgb: [u32; 10]) -> Self {
        Self {
            bg: bgr(rgb[0]),
            panel: bgr(rgb[1]),
            text: bgr(rgb[2]),
            muted: bgr(rgb[3]),
            line: bgr(rgb[4]),
            accent: bgr(rgb[5]),
            on_accent: bgr(rgb[6]),
            tint: bgr(rgb[7]),
            soft: bgr(rgb[8]),
            pressed: bgr(rgb[9]),
        }
    }
}
pub fn colors(flags: u32, night: bool) -> Option<&'static Palette> {
    seasonal::colors(season::effective(flags), night)
}
pub fn palette() -> Option<&'static Palette> {
    colors(assist::FLAGS.get(), dark())
}
pub fn surface(c: u32) -> u32 {
    if let Some(p) = palette() {
        match c {
            BG => return p.bg,
            SOFT => return p.soft,
            WHITE => return p.panel,
            LINE | 0xc9c6b6 => return p.line,
            TEAL => return p.accent,
            MUTED => return p.muted,
            0x474c00 | 0x885e04 => return p.pressed,
            0xeeefe0 | 0xe0e0d6 | 0xf8e4c7 => return p.tint,
            0xaaa665 | 0xbebd94 => return p.accent,
            0xfefefe => return p.on_accent,
            _ => {}
        }
    }
    if !dark() {
        return c;
    }
    bgr(match c {
        BG => 0x000000,
        WHITE => 0x141414,
        LINE => 0x343434,
        TEAL => 0x07766d,
        MUTED => 0x999999,
        0x474c00 => 0x075751,
        0xe0e0d6 => 0x303030,
        0x885e04 => 0x098078,
        0xf8e4c7 => 0x232323,
        0xeeefe0 => 0x082824,
        0xaaa665 | 0xbebd94 => 0x326b63,
        0xc9c6b6 => 0x484848,
        _ => return c,
    })
}
pub fn ink(c: u32) -> u32 {
    if let Some(p) = palette() {
        match c {
            INK => return p.text,
            MUTED => return p.muted,
            TEAL => return p.accent,
            WHITE => return p.on_accent,
            _ => {}
        }
    }
    if !dark() {
        return c;
    }
    bgr(match c {
        INK => 0xf2f2f2,
        MUTED => 0xb7b7b7,
        TEAL => 0x6be2cf,
        0x3d3d99 => 0xff999d,
        _ => return c,
    })
}
pub fn sync_color_mode() {
    if assist::FLAGS.get() & telex::smart::SYSTEM_THEME != 0 {
        WINDOWS_DARK.set(settings::windows_dark());
    }
}
pub unsafe fn window_frame(h: HWND) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
    };

    // Dialogs keep the native frame. The main popup supplies its own corners.
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    if GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == 0 {
        rim::custom_frame(h);
    } else {
        DwmSetWindowAttribute(
            h,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&DWMWCP_ROUND as *const i32).cast(),
            size_of::<i32>() as u32,
        );
    }
    let enabled = dark() as i32;
    DwmSetWindowAttribute(
        h,
        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
        (&enabled as *const i32).cast(),
        size_of::<i32>() as u32,
    );
    let caption = if dark() || palette().is_some() {
        surface(BG)
    } else {
        DWMWA_COLOR_DEFAULT
    };
    DwmSetWindowAttribute(
        h,
        DWMWA_CAPTION_COLOR as u32,
        (&caption as *const u32).cast(),
        size_of::<u32>() as u32,
    );
    use windows_sys::Win32::Graphics::Dwm::DWMWA_BORDER_COLOR;
    let border = windows_sys::Win32::Graphics::Dwm::DWMWA_COLOR_NONE;
    DwmSetWindowAttribute(
        h,
        DWMWA_BORDER_COLOR as u32,
        (&border as *const u32).cast(),
        size_of::<u32>() as u32,
    );
}
pub unsafe fn apply_theme(h: HWND) {
    buffer::discard();
    discard_draft();
    season::sync(h);
    sync_color_mode();
    window_frame(h);
    rim::sync(h, true);
    SetWindowTheme(
        GetDlgItem(h, EDIT),
        if dark() {
            w!("DarkMode_Explorer")
        } else {
            null()
        },
        null(),
    );
    RedrawWindow(
        h,
        null(),
        null_mut(),
        RDW_ALLCHILDREN | RDW_INVALIDATE | RDW_ERASE,
    );
}
const SOFT: u32 = 0xeeeeee;
pub const INK: u32 = 0x31261b;
pub const MUTED: u32 = 0x6c6052;
pub const TEAL: u32 = 0x636700;
pub const WHITE: u32 = 0xffffff;
pub const BG: u32 = 0xfbfbf9;
pub const LINE: u32 = 0xe1dfd8;
const SWITCH_PAD: i32 = 8;

fn is_switch(id: i32) -> bool {
    matches!(
        id,
        PORTABLE | SPELL
            ..=assist::JOINED
                | options::LOGIN
                | options::AUTO
                | options::AUTO_BACKUP
                | options::ADMIN
    )
}

// Layout coordinates describe the content. Extend the hit area equally on both sides.
pub(super) fn switch_bounds(x: i32, width: i32) -> (i32, i32) {
    (x - SWITCH_PAD, width + 2 * SWITCH_PAD)
}

pub fn px(n: i32) -> i32 {
    (n * window_layout::dpi() + 48) / 96
}
pub fn search_frame(page: i32) -> Option<RECT> {
    match page {
        GUIDE => Some(area(22, 116, 201, 35)),
        EXPANSIONS => Some(area(22, 115, 274, 35)),
        _ => None,
    }
}
pub fn area(x: i32, y: i32, w: i32, h: i32) -> RECT {
    RECT {
        left: px(x),
        top: px(y),
        right: px(x + w),
        bottom: px(y + h),
    }
}
pub fn caption(id: i32) -> &'static str {
    match id {
        EXPANSIONS => ui("Gõ tắt", "Expansions"),
        panels::APPEARANCE => ui("Giao diện", "Appearance"),
        panels::INPUT => ui("Nhập liệu", "Typing"),
        panels::SYSTEM | OPEN_SYSTEM => ui("Hệ thống", "System"),
        panels::DATA => ui("Dữ liệu và phiên bản", "Data and updates"),
        panels::INPUT_HELP => ui("Hỗ trợ gõ", "Typing options"),
        panels::TO_TABLE => ui("Mở bảng gõ tắt", "Open expansions"),
        panels::TRY => ui("Gõ thử ngay   →", "Try it   →"),
        options::LIGHT..=options::SYSTEM_THEME => {
            options::theme_names()[(id - options::LIGHT) as usize]
        }
        options::SORT_CODE => ui("Mã gõ tắt", "Shortcut"),
        options::SORT_VALUE => ui("Nội dung thay thế", "Replacement text"),
        options::LANGUAGE => ui("Tiếng Việt", "English"),
        options::STYLE => options::style_names()[options::style_index()],
        options::THEME => options::theme_names()[options::theme_index()],
        options::LOGIN => ui("Khởi động cùng Windows", "Start at sign-in"),
        options::ADMIN => ui("Quyền quản trị", "Administrator"),
        options::AUTO_BACKUP => ui("Sao lưu tự động", "Automatic backup"),
        options::AUTO => ui("Tự động cập nhật", "Automatic updates"),
        options::UPDATE if updater::waiting() => ui("Cập nhật ngay", "Update now"),
        options::UPDATE if updater::busy() => ui("Đang kiểm tra…", "Working…"),
        OPTIONS => ui("Cài đặt", "Settings"),
        options::IMPORT => ui("Nhập", "Import"),
        options::EXPORT => ui("Xuất", "Export"),
        options::CLEAR_SEARCH => "×",
        options::ADD => ui("+ Thêm", "+ Add"),
        options::DROP..=options::END => ui("Xóa", "Delete"),
        options::BACKUP => ui("Sao lưu tất cả", "Back up all"),
        options::RESTORE => ui("Khôi phục", "Restore"),
        options::GITHUB => ui("Mở GitHub", "GitHub"),
        options::UPDATE => ui("Cập nhật", "Update"),
        options::WIPE => ui("Xóa thiết lập", "Reset settings"),
        assist::CAPS => ui("Tự viết hoa đầu câu", "Auto-capitalize sentences"),
        assist::ABBR => ui("Gõ tắt", "Text expansion"),
        assist::JOINED => ui("Gõ liền có dấu", "Joined words"),
        assist::ESC => ui("Khôi phục từ đã chọn", "Restore selected word"),
        HIDE => ui("Ẩn Gõ Việt xuống khay", "Hide Gõ Việt to tray"),
        HOME => ui("Gõ thử", "Type"),
        GUIDE => ui("Hướng dẫn", "Guide"),
        KEYS => ui("Phím tắt", "Shortcuts"),
        panels::TOPIC..=panels::TOPIC_END => guide::topics()[(id - panels::TOPIC) as usize].title,
        panels::RESET => ui("Đặt lại tất cả", "Reset all"),
        panels::CANCEL => ui("Hủy", "Cancel"),
        COPY if COPIED.get() => ui("Đã sao chép", "Copied"),
        COPY => ui("Sao chép", "Copy"),
        CLEAR => ui("Xóa hết", "Clear"),
        TELEX => "Telex",
        VNI => "VNI",
        VI => ui("Tiếng Việt", "Vietnamese"),
        EN => ui("Tiếng Anh", "English"),
        PORTABLE if portable::enabled() => ui("Tắt bộ gõ", "Pause typing"),
        PORTABLE => ui("Bật bộ gõ", "Enable typing"),
        SPELL => ui("Sửa chính tả", "Spell check"),
        ACCENTS => ui("Tự thêm dấu", "Add accents"),
        _ => "",
    }
}
pub unsafe fn font(size: i32, bold: bool) -> HFONT {
    let family = if bold {
        w!("Segoe UI Semibold")
    } else {
        w!("Segoe UI")
    };
    face(size, bold, family)
}
unsafe fn face(size: i32, bold: bool, family: *const u16) -> HFONT {
    CreateFontW(
        -px(size),
        0,
        0,
        0,
        if bold { 600 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        CLEARTYPE_QUALITY as _,
        0,
        family,
    )
}
pub unsafe fn controls(h: HWND) {
    let inst = GetModuleHandleW(null());
    let editor = CreateWindowExW(
        0,
        w!("EDIT"),
        w!(""),
        WS_TABSTOP | WS_VISIBLE | WS_CHILD | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
        px(40),
        px(185),
        px(504),
        px(162),
        h,
        EDIT as HMENU,
        inst,
        null(),
    );
    FONT.set(font(21, false));
    SendMessageW(editor, WM_SETFONT, FONT.get() as usize, 1);
    SendMessageW(editor, EM_SETLIMITTEXT, 1000000, 0);
    scrollbar::editor_setup(h, editor);
    // The test field already runs the Telex engine itself.
    ImmAssociateContextEx(editor, null_mut(), 0);
    SetWindowSubclass(editor, Some(edit_proc), 1, 0);
    SetWindowSubclass(editor, Some(popup::context), 7, 0);
    make_button(h, HIDE, 562, 1, 36, 32, true);
    SetWindowSubclass(GetDlgItem(h, HIDE), Some(hide_proc), 10, 0);
    for (id, x, y, w, hgt) in [
        (TELEX, 155, 116, 75, 34),
        (VNI, 236, 116, 60, 34),
        (VI, 348, 116, 111, 34),
        (EN, 465, 116, 113, 34),
        (CLEAR, 364, 376, 98, 34),
        (COPY, 470, 376, 108, 34),
        (PORTABLE, 22, 502, 128, 34),
        (panels::INPUT_HELP, 254, 502, 157, 34),
        (OPEN_SYSTEM, 421, 502, 157, 34),
        (HOME, 22, 76, 93, 32),
        (EXPANSIONS, 116, 76, 110, 32),
        (KEYS, 227, 76, 100, 32),
        (OPTIONS, 332, 76, 108, 32),
        (GUIDE, 446, 76, 132, 32),
    ] {
        make_button(h, id, x, y, w, hgt, true);
    }
}
pub unsafe fn make_button(h: HWND, id: i32, x: i32, y: i32, w: i32, hgt: i32, visible: bool) {
    let (x, w) = if is_switch(id) {
        switch_bounds(x, w)
    } else {
        (x, w)
    };
    let button = CreateWindowExW(
        0,
        w!("BUTTON"),
        wide(caption(id)).as_ptr(),
        (if visible { WS_VISIBLE } else { 0 }) | WS_TABSTOP | WS_CHILD | BS_OWNERDRAW as u32,
        px(x),
        px(y),
        px(w),
        px(hgt),
        h,
        id as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    if id != HIDE {
        hover::attach(button);
    }
}
pub unsafe fn fill(dc: HDC, rect: RECT, color: u32) {
    let old = SetDCBrushColor(dc, surface(color));
    FillRect(dc, &rect, GetStockObject(DC_BRUSH));
    SetDCBrushColor(dc, old);
}
pub unsafe fn rounded(dc: HDC, r: RECT, bg: u32, edge: u32, radius: i32) {
    rounded_on(dc, r, bg, edge, radius, BG)
}

// Only calculate coverage in one corner and mirror it. The straight sides
// stay pixel aligned, even on the larger text fields and lists.
pub(super) unsafe fn rounded_on(dc: HDC, r: RECT, bg: u32, edge: u32, radius: i32, surface: u32) {
    let w = r.right - r.left;
    let h = r.bottom - r.top;
    if w <= 0 || h <= 0 || RectVisible(dc, &r) == 0 {
        return;
    }
    if bg == surface && edge == surface {
        fill(dc, r, surface);
        return;
    }
    let rad = px(radius).min(w / 2).min(h / 2).max(0);
    let stroke = if edge == bg { 0 } else { px(1).min(rad) };
    let rgb = |c: u32| bgr(self::surface(c));
    let (face, border, outside) = (rgb(bg), rgb(edge), rgb(surface));
    // Solid areas go straight to the DC. Only the four antialiased corners
    // need a pixel buffer, independent of the size of a list or text field.
    let stripe = |x: i32, y: i32, right: i32, bottom: i32, color: u32| {
        if x < right && y < bottom {
            fill(
                dc,
                RECT {
                    left: r.left + x,
                    top: r.top + y,
                    right: r.left + right,
                    bottom: r.top + bottom,
                },
                color,
            );
        }
    };
    stripe(stroke, rad, w - stroke, h - rad, bg);
    stripe(rad, stroke, w - rad, rad, bg);
    stripe(rad, h - rad, w - rad, h - stroke, bg);
    if stroke > 0 {
        stripe(0, rad, stroke, h - rad, edge);
        stripe(w - stroke, rad, w, h - rad, edge);
        stripe(rad, 0, w - rad, stroke, edge);
        stripe(rad, h - stroke, w - rad, h, edge);
    }
    if rad == 0 {
        return;
    }
    let size = (rad * rad) as usize;
    // Take ownership while painting so a synchronous nested draw has its own memory.
    let mut pixels = CORNERS.take();
    pixels.resize(size * 4, 0);
    for y in 0..rad {
        let dy = (rad - y) as f32 - 0.5;
        for x in 0..rad {
            let dx = (rad - x) as f32 - 0.5;
            let coverage = rad as f32 + 0.5 - (dx * dx + dy * dy).sqrt();
            let outer = blend(outside, border, coverage);
            let c = if stroke == 0 {
                outer
            } else {
                blend(outer, face, coverage - stroke as f32)
            };
            let i = (y * rad + x) as usize;
            let j = (y * rad + rad - 1 - x) as usize;
            pixels[i] = c;
            pixels[size + j] = c;
            pixels[3 * size - 1 - j] = c;
            pixels[4 * size - 1 - i] = c;
        }
    }
    for ((x, y), corner) in [
        (r.left, r.top),
        (r.right - rad, r.top),
        (r.left, r.bottom - rad),
        (r.right - rad, r.bottom - rad),
    ]
    .into_iter()
    .zip(pixels.chunks_exact(size))
    {
        blit(dc, x, y, rad, rad, corner);
    }
    CORNERS.set(pixels);
}

thread_local! {
    static CORNERS: Cell<Vec<u32>> = const { Cell::new(Vec::new()) };
}
pub(crate) fn discard_scratch() {
    CORNERS.set(Vec::new());
    icons::discard();
    scenery::discard_strips();
}

pub(crate) unsafe fn suspend(h: HWND) {
    hover::discard();
    HIDE_HOT.set(false);
    fade::suspend(h);
    buffer::discard();
    discard_scratch();
    release_fonts();
    options::clear_hover();
}

// Cache only the small, fixed set of type sizes used by owner-drawn labels.
// EDIT fonts stay owned by their controls and the cache is freed on hide.
thread_local! {
    static LABEL_FONTS: RefCell<Vec<(i32,bool,HFONT)>>=const{RefCell::new(Vec::new())};
}
unsafe fn label_font(size: i32, bold: bool) -> HFONT {
    LABEL_FONTS.with_borrow_mut(|fonts| {
        if let Some((_, _, f)) = fonts.iter().find(|(s, b, _)| *s == size && *b == bold) {
            return *f;
        }
        let f = font(size, bold);
        if !f.is_null() {
            fonts.push((size, bold, f));
        }
        f
    })
}
pub unsafe fn release_fonts() {
    for (_, _, f) in LABEL_FONTS.take() {
        DeleteObject(f);
    }
}
pub unsafe fn text(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, color: u32, align: u32) {
    let f = label_font(size, bold);
    let old = SelectObject(dc, f);
    SetTextColor(dc, ink(color));
    SetBkMode(dc, TRANSPARENT as i32);
    DrawTextW(
        dc,
        wide(s).as_ptr(),
        -1,
        &mut r,
        align | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, old);
}
// Keyboard navigation changes the fill of the existing shape only.
pub fn button_fill(b: &DRAWITEMSTRUCT, normal: u32, primary: bool) -> u32 {
    match (
        primary,
        b.itemState & ODS_SELECTED != 0,
        KEY_NAV.get() && b.itemState & ODS_FOCUS != 0,
    ) {
        (true, true, _) => 0x474c00,
        (false, true, _) => 0xe0e0d6,
        (true, false, true) => 0x885e04,
        (false, false, true) => 0xf8e4c7,
        _ => hover::fill(b, normal, primary),
    }
}
// Render small controls in one pass. DIB pixels use RGB, unlike COLORREF.
pub(super) fn blend(background: u32, foreground: u32, coverage: f32) -> u32 {
    let alpha = (coverage.clamp(0., 1.) * 256.).round() as u32;
    let mix = |mask: u32| {
        (((foreground & mask) * alpha + (background & mask) * (256 - alpha)) >> 8) & mask
    };
    mix(0xff00ff) | mix(0x00ff00)
}
pub(super) unsafe fn blit(dc: HDC, x: i32, y: i32, width: i32, height: i32, pixels: &[u32]) {
    assert_eq!(pixels.len(), (width * height) as usize);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    SetDIBitsToDevice(
        dc,
        x,
        y,
        width as u32,
        height as u32,
        0,
        0,
        0,
        height as u32,
        pixels.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
    );
}

pub(super) unsafe fn glyph(dc: HDC, ch: u16, mut rect: RECT, size: i32, color: u32) {
    let f = face(size, false, w!("Segoe MDL2 Assets"));
    let old = SelectObject(dc, f);
    SetTextColor(dc, ink(color));
    SetBkMode(dc, TRANSPARENT as _);
    DrawTextW(
        dc,
        &ch,
        1,
        &mut rect,
        DT_SINGLELINE | DT_CENTER | DT_VCENTER | DT_NOPREFIX,
    );
    SelectObject(dc, old);
    DeleteObject(f);
}

unsafe fn control_icon(dc: HDC, id: i32, rect: RECT, fg: u32, bg: u32) {
    if RectVisible(dc, &rect) == 0 {
        return;
    }
    let side = px(16)
        .min(rect.right - rect.left)
        .min(rect.bottom - rect.top);
    icons::draw(
        dc,
        id,
        (rect.left + rect.right - side) / 2,
        (rect.top + rect.bottom - side) / 2,
        side,
        ink(fg),
        surface(bg),
    );
}

unsafe fn switch(b: &DRAWITEMSTRUCT, checked: bool) {
    let dc = b.hDC;
    let mut r = b.rcItem;
    let id = b.CtlID as i32;
    let bg = button_fill(b, BG, false);
    rounded(dc, r, bg, bg, 9);
    r.left += px(SWITCH_PAD);
    r.right -= px(SWITCH_PAD);
    let label = if id == PORTABLE {
        ui("Bộ gõ", "Typing")
    } else if id == assist::ABBR && panels::PAGE.get() == EXPANSIONS {
        ui("Gõ tắt", "Enable")
    } else {
        caption(id)
    };
    let track = if checked { TEAL } else { MUTED };
    let left = r.right - px(36);
    let top = (r.bottom - px(20)) / 2;
    rounded_on(
        dc,
        RECT {
            left,
            top,
            right: r.right,
            bottom: top + px(20),
        },
        track,
        track,
        10,
        bg,
    );
    let x = left + px(if checked { 19 } else { 3 });
    let y = top + px(3);
    rounded_on(
        dc,
        RECT {
            left: x,
            top: y,
            right: x + px(14),
            bottom: y + px(14),
        },
        0xfefefe,
        0xfefefe,
        7,
        track,
    );
    text(
        dc,
        label,
        RECT {
            right: left - px(5),
            ..r
        },
        15,
        true,
        INK,
        DT_END_ELLIPSIS,
    );
}

pub fn button_surface(id: i32) -> u32 {
    if matches!(
        id,
        options::DROP
            ..=options::END | options::CLEAR_SEARCH | options::SORT_CODE | options::SORT_VALUE
    ) {
        WHITE
    } else {
        BG
    }
}
pub unsafe fn button_brush(dc: HDC, surface: u32) -> isize {
    let surface = self::surface(surface);
    SetBkColor(dc, surface);
    SetDCBrushColor(dc, surface);
    GetStockObject(DC_BRUSH) as _
}
unsafe fn selector(dc: HDC, id: i32, r: RECT, bg: u32) {
    let symbol = if id == options::THEME {
        options::LIGHT + options::theme_index() as i32
    } else {
        id
    };
    if id == options::LANGUAGE {
        language_flag(
            dc,
            px(20),
            (r.bottom + r.top) / 2,
            window_layout::dpi(),
            english_ui(),
            surface(bg),
        );
    } else if id == options::STYLE {
        let cx = px(20);
        let cy = (r.bottom + r.top) / 2;
        let half = px(11);
        season_icon(
            dc,
            RECT {
                left: cx - half,
                top: cy - half,
                right: cx + half,
                bottom: cy + half,
            },
            settings::STYLES[options::style_index()],
            surface(bg),
        );
    } else {
        control_icon(
            dc,
            symbol,
            RECT {
                left: px(10),
                right: px(30),
                ..r
            },
            TEAL,
            bg,
        );
    }
    control_icon(
        dc,
        icons::DOWN,
        RECT {
            left: r.right - px(28),
            right: r.right - px(8),
            ..r
        },
        MUTED,
        bg,
    );
    text(
        dc,
        caption(id),
        RECT {
            left: px(37),
            right: r.right - px(28),
            ..r
        },
        14,
        true,
        INK,
        DT_END_ELLIPSIS,
    );
}
pub unsafe fn button(b: &DRAWITEMSTRUCT) {
    buffer::item(b, |item| draw_button(item));
}
unsafe fn draw_button(b: &DRAWITEMSTRUCT) {
    let dc = b.hDC;
    let r = b.rcItem;
    let id = b.CtlID as i32;
    if id == HIDE {
        let saved = SaveDC(dc);
        if saved == 0 {
            return;
        }
        IntersectClipRect(dc, 0, 0, r.right, r.bottom);
        OffsetViewportOrgEx(dc, -px(562), -px(1), null_mut());
        fill(dc, area(562, 1, 36, 32), BG);
        if let Some(p) = palette() {
            banner(dc, area(140, 0, 460, 76), p.bg);
        }
        let pressed = b.itemState & ODS_SELECTED != 0;
        let active = pressed || HIDE_HOT.get() || (b.itemState & ODS_FOCUS != 0 && KEY_NAV.get());
        text(
            dc,
            "×",
            area(562, if pressed { 1 } else { 0 }, 36, 28),
            if active { 23 } else { 20 },
            active,
            if active { 0x3d3d99 } else { INK },
            DT_CENTER,
        );
        RestoreDC(dc, saved);
        return;
    }
    if TABS.contains(&id) {
        let active = id == panels::PAGE.get();
        let bg = button_fill(b, BG, false);
        rounded(dc, r, bg, bg, 8);
        text(
            dc,
            caption(id),
            r,
            15,
            true,
            if active { TEAL } else { MUTED },
            DT_CENTER,
        );
        fill(
            dc,
            RECT {
                top: r.bottom - px(1),
                ..r
            },
            LINE,
        );
        if active {
            fill(
                dc,
                RECT {
                    top: r.bottom - px(3),
                    left: px(10),
                    right: r.right - px(10),
                    ..r
                },
                ink(TEAL),
            );
        }
        return;
    }
    if (options::LIGHT..=options::SYSTEM_THEME).contains(&id) {
        let i = (id - options::LIGHT) as usize;
        let active = options::theme_index() == i;
        let bg = button_fill(b, if active { TEAL } else { SOFT }, active);
        rounded_on(dc, r, bg, bg, 7, SOFT);
        let color = if active { WHITE } else { INK };
        let old = SelectObject(dc, label_font(14, true));
        let label = wide(caption(id));
        let mut extent = SIZE::default();
        GetTextExtentPoint32W(dc, label.as_ptr(), label.len() as i32 - 1, &mut extent);
        SelectObject(dc, old);
        let x = ((r.right - px(22) - extent.cx) / 2).max(px(3));
        control_icon(
            dc,
            id,
            RECT {
                left: x,
                right: x + px(17),
                ..r
            },
            color,
            bg,
        );
        text(
            dc,
            caption(id),
            RECT {
                left: x + px(22),
                ..r
            },
            14,
            true,
            color,
            DT_END_ELLIPSIS,
        );
        return;
    }
    if (panels::APPEARANCE..=panels::DATA).contains(&id) {
        let active = panels::SECTION.get() == id;
        let bg = button_fill(b, if active { 0xeeefe0 } else { BG }, false);
        rounded(dc, r, bg, bg, 12);
        let color = if active { TEAL } else { INK };
        control_icon(
            dc,
            id,
            RECT {
                left: px(10),
                right: px(32),
                ..r
            },
            color,
            bg,
        );
        text(
            dc,
            caption(id),
            RECT {
                left: px(39),
                right: r.right - px(4),
                ..r
            },
            15,
            true,
            color,
            DT_END_ELLIPSIS,
        );
        return;
    }
    if matches!(id, options::SORT_CODE | options::SORT_VALUE) {
        let (sort, desc) = options::SORT.get();
        let bg = button_fill(b, WHITE, false);
        rounded_on(dc, r, bg, bg, 9, WHITE);
        let arrow = if sort != id {
            ""
        } else if desc {
            "   ↓"
        } else {
            "   ↑"
        };
        text(
            dc,
            &format!("{}{arrow}", caption(id)),
            RECT { left: px(9), ..r },
            14,
            true,
            if sort == id { TEAL } else { MUTED },
            0,
        );
        return;
    }
    if (options::DROP..=options::END).contains(&id) {
        let hot = options::hot(id - options::DROP);
        let base = if hot { 0xeeefe0 } else { WHITE };
        fill(dc, r, base);
        if hot || b.itemState & (ODS_FOCUS | ODS_SELECTED) != 0 {
            let bg = blend(surface(base), ink(TEAL), 0.10 + 0.15 * hover::amount(b));
            rounded_on(dc, r, bg, bg, 7, base);
            control_icon(dc, CLEAR, r, TEAL, bg);
        }
        return;
    }
    if is_switch(id) {
        let checked = match id {
            PORTABLE => portable::enabled(),
            options::ADMIN => startup::admin_requested(),
            options::AUTO => updater::enabled(),
            options::AUTO_BACKUP => transfer::auto::enabled(),
            options::LOGIN => startup::CURRENT.get() != startup::Mode::Off,
            _ => assist::toggle(id),
        };
        switch(b, checked);
        return;
    }
    if (panels::BIND..=panels::END).contains(&id) {
        let i = (id - panels::BIND) as usize;
        let active = panels::RECORD.get() == Some(i);
        let value = panels::label(i);
        fill(dc, r, BG);
        text(dc, action_label(i), area(0, 0, 149, 34), 14, true, INK, 0);
        rounded(
            dc,
            area(150, 3, 118, 28),
            button_fill(b, if active { TEAL } else { WHITE }, active),
            if active { TEAL } else { hover::edge(b, LINE) },
            9,
        );
        text(
            dc,
            &value,
            area(151, 3, 116, 28),
            if value.len() > 13 { 12 } else { 14 },
            true,
            if active { WHITE } else { TEAL },
            DT_CENTER,
        );
        return;
    }
    let selected = id == panels::PAGE.get()
        || id == panels::SELECTED.get()
        || (id == VNI && vni())
        || (id == TELEX && !vni())
        || (id == VI && VIET.get())
        || (id == EN && !VIET.get());
    let (bg, edge, fg) = match id {
        panels::TRY => (TEAL, TEAL, WHITE),
        panels::INPUT_HELP | OPEN_SYSTEM | CLEAR => (WHITE, LINE, TEAL),
        panels::TO_TABLE => (WHITE, LINE, TEAL),
        VI | EN | VNI | TELEX if selected => (TEAL, TEAL, WHITE),
        VI | EN | VNI | TELEX => (WHITE, LINE, TEAL),
        _ if selected => (0xeeefe0, 0xaaa665, TEAL),
        options::ADD => (TEAL, TEAL, WHITE),
        options::LANGUAGE | options::THEME | options::STYLE | options::IMPORT | options::EXPORT => {
            (WHITE, LINE, TEAL)
        }
        options::CLEAR_SEARCH => (WHITE, WHITE, TEAL),
        options::BACKUP..=options::UPDATE | options::WIPE | options::GITHUB => (WHITE, LINE, TEAL),
        COPY => (TEAL, TEAL, WHITE),
        panels::RESET | panels::CANCEL => (WHITE, 0xc9c6b6, TEAL),
        _ => (BG, BG, MUTED),
    };
    let bg = if matches!(id, VI | EN | TELEX | VNI) && !selected {
        SOFT
    } else {
        bg
    };
    let color = button_fill(b, bg, fg == WHITE);
    let surface = button_surface(id);
    rounded_on(
        dc,
        r,
        color,
        if edge == bg {
            color
        } else {
            hover::edge(b, edge)
        },
        10,
        surface,
    );
    if matches!(id, options::LANGUAGE | options::THEME | options::STYLE) {
        selector(dc, id, r, color);
    } else if (panels::TOPIC..=panels::TOPIC_END).contains(&id) {
        text(
            dc,
            caption(id),
            area(10, 0, 173, 34),
            15,
            true,
            if selected { TEAL } else { INK },
            0,
        );
    } else if matches!(id, CLEAR | COPY | OPEN_SYSTEM | panels::INPUT_HELP) {
        match id {
            CLEAR | COPY => control_icon(dc, id, area(10, 0, 16, 34), fg, color),
            _ => {
                let section = if id == OPEN_SYSTEM {
                    panels::SYSTEM
                } else {
                    panels::INPUT
                };
                control_icon(dc, section, area(18, 0, 16, 34), fg, color);
            }
        }
        text(
            dc,
            caption(id),
            RECT { left: px(22), ..r },
            14,
            true,
            fg,
            DT_CENTER,
        );
    } else {
        text(dc, caption(id), r, 14, true, fg, DT_CENTER);
    }
}
pub(super) unsafe fn wrap(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, color: u32) -> i32 {
    let f = label_font(size, bold);
    let old = SelectObject(dc, f);
    SetTextColor(dc, ink(color));
    SetBkMode(dc, TRANSPARENT as i32);
    let content = wide(&guide::expand(s));
    let flags = DT_WORDBREAK | DT_NOPREFIX | DT_EDITCONTROL;
    let mut measured = r;
    DrawTextW(dc, content.as_ptr(), -1, &mut measured, flags | DT_CALCRECT);
    DrawTextW(dc, content.as_ptr(), -1, &mut r, flags);
    SelectObject(dc, old);
    measured.bottom
}

thread_local! {static HIDE_HOT:Cell<bool>=const {Cell::new(false)};}
unsafe extern "system" fn hide_proc(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    match msg {
        WM_MOUSEMOVE if !HIDE_HOT.get() => {
            let mut t = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            if TrackMouseEvent(&mut t) != 0 {
                HIDE_HOT.set(true);
                InvalidateRect(h, null(), 0);
            }
        }
        WM_MOUSELEAVE | WM_NCDESTROY | WM_CANCELMODE
            if HIDE_HOT.replace(false) && msg != WM_NCDESTROY =>
        {
            InvalidateRect(h, null(), 0);
        }
        _ => {}
    }
    DefSubclassProc(h, msg, w, l)
}
pub unsafe fn hide_button_contains(pt: POINT) -> bool {
    PtInRect(&area(562, 1, 36, 32), pt) != 0
}
pub unsafe fn paint(dc: HDC) {
    // Never clear the illustrated frame before its composed image is ready.
    if panels::PAGE.get() == HOME && fade::draft_visible() {
        let mut clip = RECT::default();
        let frame = area(22, 166, 556, 200);
        if GetClipBox(dc, &mut clip) > NULLREGION
            && clip.left >= frame.left
            && clip.top >= frame.top
            && clip.right <= frame.right
            && clip.bottom <= frame.bottom
        {
            scenery::paint_frame(dc);
            return;
        }
        for rect in [
            area(0, 0, 600, 166),
            area(0, 166, 22, 200),
            area(578, 166, 22, 200),
            area(0, 366, 600, 228),
        ] {
            fill(dc, rect, BG);
        }
    } else {
        fill(dc, area(0, 0, 600, 594), BG);
    }
    if RectVisible(dc, &area(0, 0, 600, 76)) != 0 {
        if let Some(p) = palette() {
            banner(dc, area(140, 0, 460, 76), p.bg);
            badge::paint(dc, px(22), px(18), px(40), surface(BG), palette());
        } else {
            DrawIconEx(
                dc,
                px(22),
                px(18),
                LoadImageW(
                    GetModuleHandleW(null()),
                    icon_id() as _,
                    IMAGE_ICON,
                    px(40),
                    px(40),
                    LR_SHARED,
                ),
                px(40),
                px(40),
                0,
                null_mut(),
                DI_NORMAL,
            );
        }
        text(dc, "Gõ Việt", area(72, 10, 95, 32), 22, true, INK, 0);
        text(
            dc,
            env!("CARGO_PKG_VERSION"),
            area(165, 13, 48, 30),
            12,
            false,
            MUTED,
            0,
        );
        let active = season::effective(assist::FLAGS.get());
        if let Some(i) = settings::STYLES.iter().position(|&s| s == active) {
            text(
                dc,
                options::style_names()[i],
                area(73, 40, 138, 20),
                12,
                false,
                MUTED,
                0,
            );
        }
    }
    fill(dc, area(22, 107, 556, 1), LINE);
    fill(dc, area(22, 551, 556, 1), LINE);
    control_icon(dc, icons::INFO, area(22, 552, 14, 40), MUTED, BG);
    let hint = match panels::PAGE.get() {
        EXPANSIONS => {
            expansions(dc);
            options::STATUS.with_borrow(|s| {
                if s.is_empty() {
                    ui(
                        "Bấm một dòng để sửa. Cuộn để xem thêm.",
                        "Click a row to edit. Scroll for more.",
                    )
                    .into()
                } else {
                    s.clone()
                }
            })
        }
        OPTIONS => {
            preferences(dc);
            ui(
                "Các thay đổi được lưu tự động.",
                "Changes are saved automatically.",
            )
            .to_owned()
        }
        GUIDE => {
            reader(dc);
            ui(
                "Tìm theo từ khóa, có dấu hoặc không dấu.",
                "Search with or without accents.",
            )
            .to_owned()
        }
        KEYS => {
            keyboard(dc);
            panels::STATUS.with_borrow(|s| {
                if s.is_empty() {
                    ui(
                        "Chọn một thao tác để đổi phím tắt.",
                        "Choose an action to change its shortcut.",
                    )
                    .to_owned()
                } else {
                    s.clone()
                }
            })
        }
        _ => {
            home(dc);
            if portable::enabled() {
                ui(
                    "Đang bật bộ gõ  ·  Dùng ENG (US)",
                    "Typing enabled  ·  Use ENG (US)",
                )
            } else {
                ui("Chỉ gõ trong cửa sổ này", "Typing in this window only")
            }
            .to_owned()
        }
    };
    if RectVisible(dc, &area(47, 553, 532, 38)) == 0 {
        return;
    }
    let mut rect = area(47, 553, 531, 38);
    rect.top += px(if hint.chars().count() > 74 { 1 } else { 9 });
    wrap(dc, &hint, rect, 13, false, MUTED);
    if hint.chars().count() < 44 {
        scenery::ornament(dc, area(479, 560, 100, 24), false);
    }
}
unsafe fn home(dc: HDC) {
    text(dc, caption(HOME), area(22, 115, 130, 36), 20, true, INK, 0);
    if fade::draft_visible() {
        scenery::paint_frame(dc);
    } else {
        rounded(dc, area(22, 166, 556, 200), WHITE, ink(TEAL), EDITOR_RADIUS);
    }
    if RectVisible(dc, &area(22, 376, 556, 112)) == 0 {
        return;
    }
    let hint = if !VIET.get() {
        ui(
            "Giữ nguyên các phím đã gõ.",
            "Original keystrokes are kept.",
        )
    } else if vni() {
        ui(
            "Thử gõ Tieng61 Viet65 → Tiếng Việt",
            "Try Tieng61 Viet65 → Tiếng Việt",
        )
    } else {
        ui(
            "Thử gõ Tieengs Vieetj → Tiếng Việt",
            "Try Tieengs Vieetj → Tiếng Việt",
        )
    };
    text(
        dc,
        hint,
        area(23, 376, 338, 34),
        14,
        false,
        MUTED,
        DT_END_ELLIPSIS,
    );
    fill(dc, area(22, 426, 556, 1), LINE);
    if RectVisible(dc, &area(22, 436, 556, 51)) == 0 {
        return;
    }
    let tones = if vni() {
        ["1", "2", "3", "4", "5", "0"]
    } else {
        ["s", "f", "r", "x", "j", "z"]
    };
    let letters = if vni() {
        ["a6", "a8", "e6", "o6", "o7", "u7", "d9"]
    } else {
        ["aa", "aw", "ee", "oo", "ow", "uw", "dd"]
    };
    for (y, keys, output, xs) in [
        (
            436,
            &tones[..],
            &["sắc", "huyền", "hỏi", "ngã", "nặng", ui("bỏ dấu", "clear")][..],
            &[22, 100, 198, 274, 353, 447][..],
        ),
        (
            465,
            &letters[..],
            &["â", "ă", "ê", "ô", "ơ", "ư", "đ"][..],
            &[22, 100, 178, 256, 334, 412, 490][..],
        ),
    ] {
        for ((k, result), x) in keys.iter().zip(output).zip(xs) {
            let rect = area(*x, y, 28, 22);
            rounded(dc, rect, SOFT, SOFT, 5);
            text(dc, k, rect, 13, true, INK, DT_CENTER);
            text(dc, result, area(*x + 34, y, 72, 22), 14, false, INK, 0);
        }
    }
}
unsafe fn reader(dc: HDC) {
    rounded(dc, search_frame(GUIDE).unwrap(), WHITE, LINE, 11);
    control_icon(dc, icons::SEARCH, area(30, 116, 23, 35), MUTED, WHITE);
    if !panels::has_help() {
        text(
            dc,
            ui("Không tìm thấy chủ đề", "No matching topics"),
            area(247, 123, 330, 40),
            18,
            true,
            INK,
            0,
        );
        return;
    }
    let topic = &guide::topics()[(panels::SELECTED.get() - panels::TOPIC) as usize];
    text(
        dc,
        topic.title,
        area(247, 115, 340, 38),
        20,
        true,
        INK,
        DT_END_ELLIPSIS,
    );
    let bottom = wrap(dc, topic.summary, area(247, 155, 331, 135), 14, true, TEAL);
    let mut detail = area(247, 0, 331, 409);
    detail.top = bottom + px(7);
    let end = wrap(dc, topic.detail, detail, 14, false, INK);
    debug_assert!(end <= px(409), "{} ends at {}", topic.title, end);
    rounded(dc, area(247, 411, 331, 88), WHITE, LINE, 14);
    text(
        dc,
        ui("Ví dụ", "Example"),
        area(260, 413, 300, 22),
        14,
        true,
        TEAL,
        0,
    );
    let end = wrap(dc, topic.example, area(260, 436, 308, 62), 14, false, INK);
    debug_assert!(end <= px(499), "example {} ends at {}", topic.title, end);
}
unsafe fn keyboard(dc: HDC) {
    for (x, y, title) in [
        (22, 114, ui("Gõ tiếng Việt", "Vietnamese input")),
        (22, 274, ui("Chỉnh sửa", "Editing")),
        (310, 114, ui("Ứng dụng", "Application")),
    ] {
        text(dc, title, area(x, y, 268, 29), 16, true, TEAL, 0);
        fill(dc, area(x, y + 30, 268, 1), LINE);
    }
}
unsafe fn preferences(dc: HDC) {
    let section = panels::SECTION.get();
    scenery::ornament(dc, area(22, 361, 184, 168), true);
    fill(dc, area(222, 118, 1, 412), LINE);
    text(
        dc,
        caption(section),
        area(243, 117, 335, 38),
        20,
        true,
        INK,
        0,
    );
    let para = |y, s| {
        wrap(dc, s, area(243, y, 333, 95), 14, false, MUTED);
    };
    match section {
        panels::APPEARANCE => {
            text(
                dc,
                ui("Ngôn ngữ", "Language"),
                area(243, 166, 145, 34),
                15,
                true,
                INK,
                0,
            );
            text(
                dc,
                ui("Chủ đề", "Theme"),
                area(243, 211, 145, 34),
                15,
                true,
                INK,
                0,
            );
            fill(dc, area(243, 257, 333, 1), LINE);
            text(
                dc,
                ui("Màu giao diện", "Color mode"),
                area(243, 262, 333, 36),
                15,
                true,
                INK,
                0,
            );
            rounded(dc, area(243, 298, 333, 38), SOFT, SOFT, 10);
            scenery::preview(dc, area(243, 348, 333, 103));
            if assist::FLAGS.get() & settings::PALETTE == settings::AUTO_SEASON {
                para(463, &season::description());
            } else {
                para(
                    463,
                    ui(
                        "Theo hệ thống dùng màu ứng dụng bạn đã chọn trong Windows.",
                        "System follows the app color mode you chose in Windows.",
                    ),
                );
            }
        }
        panels::INPUT => {
            for i in 0..6 {
                fill(dc, area(243, 205 + 48 * i, 333, 1), LINE);
            }
        }
        panels::SYSTEM => {
            para(
                219,
                ui(
                    "Mở ở khay và bật gõ tiếng Việt trên ENG (US) khi đăng nhập.",
                    "Start in the tray with Vietnamese input on ENG (US).",
                ),
            );
            para(326,ui("Chỉ cần bật khi gõ trong ứng dụng chạy với quyền quản trị. Nếu từ chối, Gõ Việt vẫn chạy với quyền thường. Tắt mục này để Windows không hỏi lại.","Enable this only to type in elevated apps. If you decline, Gõ Việt runs with standard access. Turn this off to stop future prompts."));
            para(
                423,
                ui(
                    "Gõ Việt chạy ở khay. Thoát ứng dụng để dừng bộ gõ.",
                    "Gõ Việt runs in the tray. Exit the app to stop typing.",
                ),
            );
        }
        _ => {
            text(
                dc,
                &format!("Gõ Việt   {}", env!("CARGO_PKG_VERSION")),
                area(243, 158, 196, 28),
                15,
                true,
                TEAL,
                0,
            );
            text(
                dc,
                "btanh258/GoViet",
                area(243, 186, 196, 23),
                14,
                false,
                MUTED,
                0,
            );
            text(
                dc,
                &transfer::auto::label(),
                area(244, 312, 331, 23),
                14,
                false,
                MUTED,
                DT_PATH_ELLIPSIS | DT_END_ELLIPSIS,
            );
            fill(dc, area(243, 343, 333, 1), LINE);
        }
    }
}
unsafe fn expansion_rows(dc: HDC) {
    if let Some(row) = options::hot_row() {
        rounded_on(dc, options::row_rect(row), 0xeeefe0, 0xeeefe0, 7, WHITE);
    }
    for i in 1..options::VISIBLE as i32 {
        let divider = area(32, 229 + 28 * i, 521, 1);
        if RectVisible(dc, &divider) != 0 {
            fill(dc, divider, LINE);
        }
    }
}

unsafe fn expansions(dc: HDC) {
    let n = options::count();
    if RectVisible(dc, &area(0, 108, 600, 86)) != 0 {
        rounded(dc, search_frame(EXPANSIONS).unwrap(), WHITE, LINE, 11);
        control_icon(dc, icons::SEARCH, area(30, 115, 24, 35), MUTED, WHITE);
        let count = if options::filtering() {
            format!("{n} / {}", options::total())
        } else {
            ui_format!("{n} mã", "{n} entries")
        };
        text(
            dc,
            &count,
            area(138 + SWITCH_PAD, 155, 124 - SWITCH_PAD, 36),
            14,
            false,
            MUTED,
            0,
        );
        text(
            dc,
            &ui_format!(
                "{} / 8.192 ký tự",
                "{} / 8,192 characters",
                options::usage()
            ),
            area(274, 155, 303, 36),
            14,
            false,
            MUTED,
            DT_RIGHT,
        );
    }
    rounded(dc, area(22, 194, 556, 346), WHITE, LINE, 14);
    fill(dc, area(22, 229, 556, 1), LINE);
    expansion_rows(dc);
    if n == 0 {
        text(
            dc,
            if options::filtering() {
                ui("Không tìm thấy mã phù hợp", "No matches")
            } else {
                ui(
                    "Bấm + Thêm để tạo mã đầu tiên",
                    "Select + Add to create your first shortcut",
                )
            },
            area(35, 286, 526, 42),
            15,
            false,
            MUTED,
            DT_CENTER,
        );
    }
}
