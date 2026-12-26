use super::assist::{ACCENTS, FIRST, LAST, PREDICT, SPELL};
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
    panels::tips(h);
    let popup = GetLastActivePopup(h);
    if popup != h && !popup.is_null() {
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
pub fn surface(c: u32) -> u32 {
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
        0x36349e => 0xb13b45,
        0x3736bc => 0xc23d49,
        _ => return c,
    })
}
pub fn ink(c: u32) -> u32 {
    if !dark() {
        return c;
    }
    bgr(match c {
        INK => 0xf2f2f2,
        MUTED => 0xb7b7b7,
        TEAL => 0x6be2cf,
        0x3d3d99 | 0x36368b => 0xff999d,
        _ => return c,
    })
}
pub unsafe fn apply_theme(h: HWND) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_COLOR_DEFAULT,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
    };
    if assist::FLAGS.get() & telex::smart::SYSTEM_THEME != 0 {
        WINDOWS_DARK.set(settings::windows_dark());
    }
    let enabled = dark() as i32;
    DwmSetWindowAttribute(
        h,
        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
        (&enabled as *const i32).cast(),
        size_of::<i32>() as u32,
    );
    let caption = if dark() {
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
pub const INK: u32 = 0x31261b;
pub const MUTED: u32 = 0x6c6052;
pub const TEAL: u32 = 0x636700;
pub const WHITE: u32 = 0xffffff;
pub const BG: u32 = 0xfbfbf9;
pub const LINE: u32 = 0xe1dfd8;
pub fn px(n: i32) -> i32 {
    (n * unsafe { GetDpiForSystem() } as i32 + 48) / 96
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
        options::LANGUAGE => ui("Tiếng Việt", "English"),
        options::THEME => options::theme_names()[options::theme_index()],
        options::LOGIN => ui("Portable cùng Windows", "Start Portable at sign-in"),
        options::TRAY_LOGIN => ui("Mở ở khay khi đăng nhập", "Start in tray at sign-in"),
        options::ADMIN => ui("Quyền quản trị", "Administrator"),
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
        options::UPDATE => ui("Cập nhật", "Update"),
        options::REMOVE if INSTALLED.get() => ui("Gỡ nhanh", "Uninstall"),
        options::REMOVE => ui("Cách gỡ", "Removal"),
        options::WIPE => ui("Xóa thiết lập", "Reset settings"),
        options::FORGET => ui("Xóa dữ liệu đã học", "Clear learned data"),
        assist::CAPS => ui("Tự viết hoa đầu câu", "Auto-capitalize sentences"),
        assist::ABBR => ui("Gõ tắt", "Text expansion"),
        assist::JOINED => ui("Gõ liền có dấu", "Joined words"),
        assist::ESC => ui("Khôi phục từ đã chọn", "Restore selected word"),
        assist::PERSONAL => ui("Học từ gợi ý đã chọn", "Learn from my choices"),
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
        PORTABLE if portable::enabled() => ui("Tắt Portable", "Stop Portable"),
        PORTABLE => ui("Bật Portable", "Start Portable"),
        REENABLE => ui("Bật lại", "Enable again"),
        INSTALL if setup::busy() => ui("Đang xử lý…", "Working…"),
        INSTALL if INSTALLED.get() => ui("Gỡ bộ gõ", "Uninstall IME"),
        INSTALL => ui("Cài vào Windows", "Install on Windows"),
        SPELL => ui("Sửa chính tả", "Spell check"),
        ACCENTS => ui("Tự thêm dấu", "Add accents"),
        PREDICT => ui("Gợi ý theo ngữ cảnh", "Contextual suggestions"),
        _ => "",
    }
}
pub unsafe fn font(size: i32, bold: bool) -> HFONT {
    face(size, bold, w!("Segoe UI"))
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
        WS_TABSTOP
            | WS_VISIBLE
            | WS_CHILD
            | WS_VSCROLL
            | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
        px(44),
        px(160),
        px(514),
        px(95),
        h,
        EDIT as HMENU,
        inst,
        null(),
    );
    FONT.set(font(21, false));
    SendMessageW(editor, WM_SETFONT, FONT.get() as usize, 1);
    SendMessageW(editor, EM_SETLIMITTEXT, 1000000, 0);
    // The test field already runs the Telex engine itself.
    ImmAssociateContextEx(editor, null_mut(), 0);
    SetWindowSubclass(editor, Some(edit_proc), 1, 0);
    SetWindowSubclass(editor, Some(popup::context), 7, 0);
    for (id, x, y, w, hgt) in [
        (TELEX, 159, 88, 80, 34),
        (VNI, 242, 88, 69, 34),
        (VI, 351, 88, 109, 34),
        (EN, 463, 88, 109, 34),
        (FIRST, 28, 278, 176, 38),
        (FIRST + 1, 212, 278, 176, 38),
        (LAST, 396, 278, 176, 38),
        (CLEAR, 374, 322, 80, 36),
        (COPY, 462, 322, 110, 36),
        (SPELL, 28, 370, 255, 32),
        (ACCENTS, 308, 370, 264, 32),
        (PREDICT, 28, 405, 255, 32),
        (assist::CAPS, 308, 405, 264, 32),
        (PORTABLE, 288, 525, 131, 40),
        (REENABLE, 288, 525, 131, 40),
        (INSTALL, 428, 525, 144, 40),
        (HOME, 226, 23, 78, 37),
        (GUIDE, 308, 23, 94, 37),
        (KEYS, 406, 23, 86, 37),
        (OPTIONS, 496, 23, 82, 37),
    ] {
        make_button(h, id, x, y, w, hgt, true);
    }
}
pub unsafe fn make_button(h: HWND, id: i32, x: i32, y: i32, w: i32, hgt: i32, visible: bool) {
    CreateWindowExW(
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
}
pub unsafe fn fill(dc: HDC, rect: RECT, color: u32) {
    let brush = CreateSolidBrush(surface(color));
    FillRect(dc, &rect, brush);
    DeleteObject(brush);
}
pub unsafe fn rounded(dc: HDC, r: RECT, bg: u32, edge: u32, radius: i32) {
    rounded_on(dc, r, bg, edge, radius, BG)
}

// Only calculate coverage in one corner and mirror it. The straight sides
// stay pixel aligned, even on the larger text fields and lists.
unsafe fn rounded_on(dc: HDC, r: RECT, bg: u32, edge: u32, radius: i32, surface: u32) {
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
    let mut pixels = vec![0; size * 4];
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
}

pub unsafe fn text(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, color: u32, align: u32) {
    let f = font(size, bold);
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
    DeleteObject(f);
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
        _ => normal,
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

// Signed distance to a rounded square and two round-ended strokes.
// Work in an 18-unit square so the tick remains centered at fractional DPI.
fn checkbox_pixels(side: i32, checked: bool, background: u32) -> Vec<u32> {
    let scale = side as f32 / 18.;
    let edge = if checked { TEAL } else { MUTED };
    let background = bgr(surface(background));
    let edge = bgr(surface(edge));
    let inner = if checked { WHITE } else { bgr(surface(WHITE)) };
    let mut pixels = Vec::with_capacity((side * side) as usize);
    for y in 0..side {
        for x in 0..side {
            let x = (x as f32 + 0.5) / scale;
            let y = (y as f32 + 0.5) / scale;
            let dx = (x - 9.).abs() - 4.;
            let dy = (y - 9.).abs() - 4.;
            let d = (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() + dx.max(dy).min(0.) - 5.;
            let base = blend(background, edge, 0.5 - d * scale);
            let inside = if checked {
                let segment = |ax: f32, ay: f32, bx: f32, by: f32| {
                    let (u, v) = (bx - ax, by - ay);
                    let t = (((x - ax) * u + (y - ay) * v) / (u * u + v * v)).clamp(0., 1.);
                    ((x - ax - t * u).powi(2) + (y - ay - t * v).powi(2)).sqrt()
                };
                segment(4.4, 9.1, 7.7, 12.4).min(segment(7.7, 12.4, 13.7, 5.7)) - 1.05
            } else {
                d + 1.05
            };
            pixels.push(blend(base, inner, 0.5 - inside * scale));
        }
    }
    pixels
}
pub fn button_surface(id: i32) -> u32 {
    if matches!(id, options::DROP..=options::END | options::CLEAR_SEARCH) {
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
unsafe fn selector(dc: HDC, id: i32, r: RECT) {
    // The glyphs use the native Windows icon font and scale with the UI.
    let glyph = if id == options::LANGUAGE {
        0xe774
    } else {
        [0xe706, 0xe708, 0xe977][options::theme_index()]
    };
    let icon = |ch: u16, x: i32, size: i32, color: u32| {
        let f = face(size, false, w!("Segoe MDL2 Assets"));
        let old = SelectObject(dc, f);
        SetTextColor(dc, ink(color));
        SetBkMode(dc, TRANSPARENT as _);
        let mut rect = RECT {
            left: x,
            right: x + px(20),
            ..r
        };
        DrawTextW(
            dc,
            &ch,
            1,
            &mut rect,
            DT_CENTER | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX,
        );
        SelectObject(dc, old);
        DeleteObject(f);
    };
    icon(glyph, px(10), 16, TEAL);
    icon(0xe70d, r.right - px(28), 11, MUTED);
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
    let dc = b.hDC;
    let r = b.rcItem;
    let id = b.CtlID as i32;
    if (SPELL..=assist::JOINED).contains(&id)
        || matches!(
            id,
            options::LOGIN | options::TRAY_LOGIN | options::AUTO | options::ADMIN
        )
    {
        let checked = match id {
            options::ADMIN => startup::admin_requested(),
            options::AUTO => updater::enabled(),
            options::LOGIN => startup::CURRENT.get() == startup::Mode::Portable,
            options::TRAY_LOGIN => startup::CURRENT.get() == startup::Mode::Tray,
            _ => assist::toggle(id),
        };
        let bg = button_fill(b, BG, false);
        rounded(dc, r, bg, bg, 6);
        let side = px(18);
        let pixels = checkbox_pixels(side, checked, bg);
        blit(dc, px(1), (r.bottom - side) / 2, side, side, &pixels);
        text(dc, caption(id), area(29, 0, 222, 32), 15, false, INK, 0);
        return;
    }
    if (panels::BIND..=panels::END).contains(&id) {
        let i = (id - panels::BIND) as usize;
        let active = panels::RECORD.get() == Some(i);
        let value = panels::label(i);
        fill(dc, r, BG);
        text(dc, action_label(i), area(3, 0, 148, 36), 14, false, INK, 0);
        rounded(
            dc,
            area(151, 2, 119, 32),
            button_fill(b, if active { TEAL } else { WHITE }, active),
            if active { TEAL } else { LINE },
            6,
        );
        text(
            dc,
            &value,
            area(152, 2, 117, 32),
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
        PORTABLE | REENABLE => (TEAL, TEAL, WHITE),
        _ if selected => (0xeeefe0, 0xaaa665, TEAL),
        options::ADD => (TEAL, TEAL, WHITE),
        options::LANGUAGE | options::THEME | options::IMPORT | options::EXPORT => {
            (WHITE, LINE, TEAL)
        }
        options::DROP..=options::END => (WHITE, WHITE, 0x3d3d99),
        options::CLEAR_SEARCH => (WHITE, WHITE, TEAL),
        options::REMOVE | options::WIPE => (WHITE, LINE, 0x3d3d99),
        options::BACKUP..=options::UPDATE => (WHITE, LINE, TEAL),
        COPY | panels::RESET | panels::CANCEL => (WHITE, 0xc9c6b6, TEAL),
        FIRST if !assist::label(id).is_empty() => (0xeeefe0, 0xbebd94, TEAL),
        FIRST..=LAST => (WHITE, LINE, INK),
        INSTALL => (WHITE, LINE, INK),
        _ => (BG, BG, MUTED),
    };
    let color = button_fill(b, bg, fg == WHITE);
    let surface = button_surface(id);
    rounded_on(
        dc,
        r,
        color,
        if edge == bg { color } else { edge },
        7,
        surface,
    );
    if matches!(id, options::LANGUAGE | options::THEME) {
        selector(dc, id, r);
    } else if (FIRST..=LAST).contains(&id) {
        let s = assist::label(id);
        text(
            dc,
            if s.is_empty() { "—" } else { &s },
            r,
            16,
            true,
            fg,
            DT_CENTER,
        );
    } else if (panels::TOPIC..=panels::TOPIC_END).contains(&id) {
        text(
            dc,
            caption(id),
            area(10, 0, 179, 25),
            14,
            selected,
            if selected { TEAL } else { INK },
            0,
        );
    } else {
        text(dc, caption(id), r, 14, true, fg, DT_CENTER);
    }
}
pub unsafe fn paint(dc: HDC) {
    fill(dc, area(0, 0, 600, 594), BG);
    DrawIconEx(
        dc,
        px(28),
        px(21),
        LoadImageW(
            GetModuleHandleW(null()),
            icon_id() as _,
            IMAGE_ICON,
            px(42),
            px(42),
            LR_SHARED,
        ),
        px(42),
        px(42),
        0,
        null_mut(),
        DI_NORMAL,
    );
    text(dc, "Gõ Việt", area(80, 15, 94, 49), 24, true, INK, 0);
    text(
        dc,
        env!("CARGO_PKG_VERSION"),
        area(173, 26, 47, 33),
        13,
        false,
        MUTED,
        0,
    );
    fill(dc, area(28, 78, 544, 1), LINE);
    if panels::PAGE.get() == OPTIONS {
        preferences(dc);
        return;
    }
    if panels::PAGE.get() == GUIDE {
        reader(dc);
        return;
    }
    if panels::PAGE.get() == KEYS {
        keyboard(dc);
        return;
    }
    text(
        dc,
        ui("Gõ thử", "Type"),
        area(28, 86, 146, 38),
        19,
        true,
        INK,
        0,
    );
    rounded(dc, area(28, 132, 544, 136), WHITE, 0xaaa665, 10);
    let hotkey = guide::expand(ui(
        "{0} chọn gợi ý đầu tiên",
        "{0} accepts the first suggestion",
    ));
    text(
        dc,
        if VIET.get() && assist::toggle(PREDICT) {
            &hotkey
        } else if VIET.get() {
            if vni() {
                ui(
                    "Thử gõ  Tieng61 Viet65  →  Tiếng Việt",
                    "Try  Tieng61 Viet65  →  Tiếng Việt",
                )
            } else {
                ui(
                    "Thử gõ  Tieengs Vieetj  →  Tiếng Việt",
                    "Try  Tieengs Vieetj  →  Tiếng Việt",
                )
            }
        } else {
            ui("Giữ nguyên các phím đã gõ.", "Keys are entered as typed.")
        },
        area(28, 321, 340, 37),
        15,
        false,
        MUTED,
        0,
    );
    fill(dc, area(28, 364, 544, 1), LINE);
    text(
        dc,
        ui("Dấu", "Tones"),
        area(28, 447, 75, 26),
        15,
        true,
        INK,
        0,
    );
    text(
        dc,
        if vni() {
            ui(
                "1  sắc      2  huyền      3  hỏi      4  ngã      5  nặng      0  bỏ dấu",
                "1 sắc      2 huyền      3 hỏi      4 ngã      5 nặng      0 clear",
            )
        } else {
            ui(
                "s  sắc       f  huyền       r  hỏi       x  ngã       j  nặng       z  bỏ dấu",
                "s sắc      f huyền      r hỏi      x ngã      j nặng      z clear",
            )
        },
        area(110, 447, 474, 26),
        15,
        false,
        MUTED,
        0,
    );
    text(
        dc,
        ui("Chữ", "Letters"),
        area(28, 474, 75, 26),
        15,
        true,
        INK,
        0,
    );
    text(
        dc,
        if vni() {
            "a6  â      a8  ă      e6  ê      o6  ô      o7  ơ      u7  ư      d9  đ"
        } else {
            "aa  â       aw  ă       ee  ê       oo  ô       ow  ơ       uw  ư       dd  đ"
        },
        area(110, 474, 470, 26),
        15,
        false,
        MUTED,
        0,
    );
    fill(dc, area(28, 509, 544, 1), LINE);
    let (title, hint) = if INSTALLED.get() {
        (
            ui("Đã cài bộ gõ Windows", "Windows input installed"),
            ui("Win + Space → Gõ Việt", "Win + Space → Gõ Việt"),
        )
    } else if portable::enabled() {
        (
            ui("Portable đang bật", "Portable is on"),
            ui(
                "Dùng ENG (US) • Tắt khi thoát",
                "Use ENG (US) • Stops on exit",
            ),
        )
    } else {
        (
            ui("Gõ trong ứng dụng khác", "Type in other apps"),
            ui(
                "Portable không cần cài đặt",
                "Portable needs no installation",
            ),
        )
    };
    text(dc, title, area(28, 518, 254, 27), 17, true, INK, 0);
    text(dc, hint, area(28, 545, 254, 28), 14, false, MUTED, 0);
}
unsafe fn wrap(dc: HDC, s: &str, mut r: RECT, size: i32, bold: bool, color: u32) -> i32 {
    let f = font(size, bold);
    let old = SelectObject(dc, f);
    SetTextColor(dc, ink(color));
    SetBkMode(dc, TRANSPARENT as i32);
    let content = wide(&guide::expand(s));
    let flags = DT_WORDBREAK | DT_NOPREFIX | DT_EDITCONTROL;
    let mut measured = r;
    DrawTextW(dc, content.as_ptr(), -1, &mut measured, flags | DT_CALCRECT);
    DrawTextW(dc, content.as_ptr(), -1, &mut r, flags);
    SelectObject(dc, old);
    DeleteObject(f);
    measured.bottom
}
unsafe fn reader(dc: HDC) {
    let topic = &guide::topics()[(panels::SELECTED.get() - panels::TOPIC) as usize];
    fill(dc, area(222, 101, 1, 452), LINE);
    text(dc, topic.title, area(244, 96, 334, 35), 22, true, INK, 0);
    let bottom = wrap(dc, topic.summary, area(244, 142, 332, 116), 16, true, TEAL);
    let mut r = area(244, 0, 332, 457);
    r.top = bottom + px(18);
    let end = wrap(dc, topic.detail, r, 15, false, INK);
    debug_assert!(end <= px(463), "topic {} ends at {}", topic.title, end);
    fill(dc, area(244, 467, 328, 1), LINE);
    text(
        dc,
        ui("Thử ngay", "Try it"),
        area(244, 474, 325, 26),
        14,
        true,
        MUTED,
        0,
    );
    let example = wrap(dc, topic.example, area(244, 506, 332, 80), 15, false, INK);
    debug_assert!(example <= px(585));
}
unsafe fn keyboard(dc: HDC) {
    text(
        dc,
        ui("Phím tắt", "Shortcuts"),
        area(27, 88, 160, 30),
        20,
        true,
        INK,
        0,
    );
    text(
        dc,
        ui(
            "Bấm vào thao tác, rồi nhấn tổ hợp mới. Mỗi thay đổi được lưu ngay.",
            "Select an action and press the new shortcut. Changes are saved immediately.",
        ),
        area(27, 116, 549, 25),
        15,
        false,
        MUTED,
        0,
    );
    fill(dc, area(300, 151, 1, 337), LINE);
    fill(dc, area(26, 499, 548, 1), LINE);
    panels::STATUS.with(|s| {
        let status = s.borrow();
        if status.is_empty() {
            text(
                dc,
                ui(
                    "Dùng Ctrl hoặc Alt kèm chữ, số hoặc chọn F1–F12.",
                    "Use Ctrl or Alt with a letter or number, or F1–F12.",
                ),
                area(27, 505, 553, 24),
                14,
                false,
                MUTED,
                0,
            );
            text(
                dc,
                ui(
                    "Win + Space do Windows quản lý.",
                    "Windows manages Win + Space.",
                ),
                area(27, 536, 390, 33),
                14,
                false,
                MUTED,
                0,
            );
        } else {
            wrap(dc, &status, area(27, 506, 544, 28), 14, true, TEAL);
        }
    });
}
unsafe fn preferences(dc: HDC) {
    text(
        dc,
        ui("Tùy chọn nhập liệu", "Typing preferences"),
        area(28, 84, 211, 32),
        19,
        true,
        INK,
        0,
    );
    fill(dc, area(28, 181, 544, 1), LINE);
    text(
        dc,
        ui("Bảng gõ tắt", "Expansions"),
        area(28, 183, 108, 30),
        17,
        true,
        INK,
        0,
    );
    let count = options::count();
    let total = options::total();
    let label = if options::filtering() {
        format!("{count} / {total}")
    } else {
        if english_ui() && total == 1 {
            "1 code".to_string()
        } else {
            ui_format!("{total} mã", "{total} codes")
        }
    };
    text(dc, &label, area(140, 183, 96, 30), 14, false, MUTED, 0);
    options::STATUS.with(|s| {
        let msg = s.borrow();
        let (value, color) = if msg.is_empty() {
            (
                ui(
                    "Tự lưu khi điền đủ hai cột",
                    "Complete both fields to autosave",
                ),
                MUTED,
            )
        } else if msg.starts_with("Đã tự") || msg.ends_with("saved") {
            (msg.as_str(), TEAL)
        } else {
            (msg.as_str(), 0x36368b)
        };
        text(
            dc,
            value,
            area(224, 183, 348, 30),
            13,
            false,
            color,
            DT_RIGHT | DT_END_ELLIPSIS,
        );
    });
    rounded(dc, area(28, 216, 303, 32), WHITE, LINE, 7);
    text(
        dc,
        ui("Tìm", "Search"),
        area(31, 217, 61, 30),
        14,
        true,
        TEAL,
        DT_CENTER,
    );
    fill(dc, area(93, 223, 1, 18), LINE);
    text(
        dc,
        ui("Mã gõ tắt", "Shortcut"),
        area(40, 251, 130, 22),
        14,
        true,
        MUTED,
        0,
    );
    text(
        dc,
        ui("Nội dung thay thế", "Replacement text"),
        area(188, 251, 322, 22),
        14,
        true,
        MUTED,
        0,
    );
    rounded(dc, area(28, 275, 544, 135), WHITE, LINE, 7);
    if count == 0 {
        text(
            dc,
            if options::filtering() {
                ui("Không tìm thấy mã phù hợp", "No matching shortcuts")
            } else {
                ui(
                    "Bấm + Thêm để tạo mã đầu tiên",
                    "Click + Add to create a shortcut",
                )
            },
            area(31, 276, 538, 132),
            15,
            false,
            MUTED,
            DT_CENTER,
        );
    } else {
        fill(dc, area(174, 276, 1, 133), LINE);
        for i in 1..count.min(options::VISIBLE) as i32 {
            fill(
                dc,
                area(
                    29,
                    275 + 27 * i,
                    if count > options::VISIBLE { 524 } else { 542 },
                    1,
                ),
                LINE,
            );
        }
    }
    text(
        dc,
        ui("Dữ liệu và phiên bản", "Data and updates"),
        area(28, 414, 264, 30),
        17,
        true,
        INK,
        0,
    );
    fill(dc, area(28, 486, 544, 1), LINE);
}
