use super::*;
unsafe fn read_tip(h: HWND, id: i32) -> String {
    let mut buffer = [0u16; 1024];
    let mut item = TTTOOLINFOW {
        cbSize: std::mem::offset_of!(TTTOOLINFOW, lpReserved) as u32,
        hwnd: h,
        uId: GetDlgItem(h, id) as usize,
        uFlags: TTF_IDISHWND,
        lpszText: buffer.as_mut_ptr(),
        ..Default::default()
    };
    SendMessageW(
        panels::TOOLS.get(),
        TTM_GETTEXTW,
        buffer.len(),
        &mut item as *mut _ as isize,
    );
    String::from_utf16_lossy(&buffer[..buffer.iter().position(|&n| n == 0).unwrap()])
}
pub(super) unsafe fn bitmap(width: i32, height: i32, path: &str, draw: impl FnOnce(HDC)) {
    let dc = CreateCompatibleDC(null_mut());
    let header = BITMAPINFOHEADER {
        biSize: 40,
        biWidth: width,
        biHeight: height,
        biPlanes: 1,
        biBitCount: 32,
        ..Default::default()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(
        dc,
        &BITMAPINFO {
            bmiHeader: header,
            ..Default::default()
        },
        DIB_RGB_COLORS,
        &mut bits,
        null_mut(),
        0,
    );
    assert!(!bmp.is_null());
    let prev = SelectObject(dc, bmp);
    draw(dc);
    GdiFlush();
    let n = (width * height * 4) as u32;
    let mut file = b"BM".to_vec();
    for v in [n + 54, 0, 54] {
        file.extend(v.to_le_bytes());
    }
    file.extend(std::slice::from_raw_parts(
        (&header as *const BITMAPINFOHEADER).cast::<u8>(),
        40,
    ));
    file.extend(std::slice::from_raw_parts(bits.cast::<u8>(), n as usize));
    std::fs::write(path, file).unwrap();
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
}
unsafe fn render(h: HWND) {
    render_to(h, None);
}
pub(super) unsafe fn render_to(h: HWND, override_name: Option<&str>) {
    let mut rect = RECT::default();
    GetClientRect(h, &mut rect);
    let (width, height) = (rect.right, rect.bottom);
    let page = panels::PAGE.get();
    let path = match page {
        HOME if scrollbar::editor_overflows() && view::dark() => "target/editor-scroll-dark.bmp",
        HOME if scrollbar::editor_overflows() => "target/editor-scroll.bmp",
        OPTIONS if panels::SECTION.get() == panels::DATA && english_ui() => "target/data-en.bmp",
        HOME if view::dark() => "target/dark-home.bmp",
        OPTIONS if options::theme_index() == 2 && view::dark() => "target/system-dark.bmp",
        OPTIONS if options::theme_index() == 2 => "target/system-light.bmp",
        OPTIONS if view::dark() && english_ui() => "target/dark-en.bmp",
        EXPANSIONS if view::dark() => "target/dark-table.bmp",
        OPTIONS if panels::SECTION.get() == panels::INPUT => "target/typing.bmp",
        OPTIONS if panels::SECTION.get() == panels::SYSTEM => "target/system.bmp",
        OPTIONS if panels::SECTION.get() == panels::DATA => "target/data.bmp",
        OPTIONS if view::dark() => "target/dark-options.bmp",
        GUIDE if view::dark() => "target/dark-guide.bmp",
        KEYS if view::dark() => "target/dark-keys.bmp",
        EXPANSIONS if options::filtering() => "target/search.bmp",
        EXPANSIONS if options::total() == 12 => "target/macros.bmp",
        OPTIONS if english_ui() => "target/settings-en.bmp",
        HOME if english_ui() => "target/home-en.bmp",
        GUIDE if english_ui() => "target/help-en.bmp",
        KEYS if english_ui() => "target/keys-en.bmp",
        HOME if vni() => "target/vni.bmp",
        HOME if !VIET.get() => "target/english.bmp",
        OPTIONS => "target/options.bmp",
        GUIDE => "target/help.bmp",
        KEYS => "target/keys.bmp",
        _ => "target/preview.bmp",
    };
    bitmap(width, height, override_name.unwrap_or(path), |dc| {
        view::paint(dc);
        for id in panels::ids(page).into_iter().chain(TABS).chain([HIDE]) {
            if !panels::shown(id) {
                continue;
            }
            if id == panels::CANCEL && panels::RECORD.get().is_none() {
                continue;
            }
            assert!(!guide::hint(id).is_empty(), "tooltip {id}");
            assert_eq!(read_tip(h, id), guide::hint(id), "tooltip {id}");
            let save = SaveDC(dc);
            let child = GetDlgItem(h, id);
            assert!(!child.is_null());
            let mut r = RECT::default();
            GetWindowRect(child, &mut r);
            let mut pos = POINT {
                x: r.left,
                y: r.top,
            };
            ScreenToClient(h, &mut pos);
            SetViewportOrgEx(dc, pos.x, pos.y, null_mut());
            GetClientRect(child, &mut r);
            if id == EDIT
                || options::field(id)
                || matches!(id, EDIT_BAR | options::SCROLL | panels::HELP_SEARCH)
            {
                SendMessageW(child, WM_PRINTCLIENT, dc as usize, PRF_CLIENT as isize);
            } else {
                view::button(&DRAWITEMSTRUCT {
                    CtlID: id as u32,
                    hwndItem: child,
                    hDC: dc,
                    rcItem: r,
                    ..Default::default()
                });
            }
            RestoreDC(dc, save);
        }
    });
}
// Synthetic WM_CHAR events must be paired with this test's modifiers.
// The interactive user's Ctrl/Alt changes can otherwise interrupt a syllable.
thread_local! {pub(super) static MODIFIERS:RefCell<[u8;256]>=const{RefCell::new([0;256])};}
fn modifiers(keys: [u8; 256]) {
    MODIFIERS.with(|m| m.replace(keys));
}
#[test]
fn restoring_a_tray_launch_creates_the_editor_once() {
    unsafe {
        TRAY_ONLY.set(true);
        let h = create();
        assert!(!h.is_null());
        assert!(GetDlgItem(h, EDIT).is_null());
        SendMessageW(h, WM_SHOWWINDOW, 1, 0);
        let edit = GetDlgItem(h, EDIT);
        assert!(!edit.is_null());
        assert!(!panels::TOOLS.get().is_null());
        SendMessageW(h, WM_SHOWWINDOW, 1, 0);
        assert_eq!(GetDlgItem(h, EDIT), edit);
        DestroyWindow(h);
    }
}

#[test]
fn hidden_login_defers_editor_without_losing_mode_or_draft_transfer() {
    unsafe {
        TRAY_ONLY.set(true);
        let h = create();
        assert!(!h.is_null());
        assert!(GetDlgItem(h, EDIT).is_null());
        assert!(panels::TOOLS.get().is_null());
        command(h, EN);
        assert!(!VIET.get());
        assert!(GetDlgItem(h, EDIT).is_null());
        command(h, VI);
        assert!(handoff::snapshot(h).is_ok());
        let edit = GetDlgItem(h, EDIT);
        assert!(!edit.is_null());
        assert!(IsWindowVisible(h) == 0);
        prepare_editor(h);
        assert_eq!(GetDlgItem(h, EDIT), edit);
        DestroyWindow(h);
    }
}

#[test]
fn system_button_opens_settings_and_keeps_draft_and_guide_search() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        SetWindowTextW(edit, w!("Bản nháp"));
        SendMessageW(edit, EM_SETSEL, 1, 4);
        for (lang, caption, term) in [
            (0, "Hệ thống", "sua tu da go"),
            (1, "System", "edit earlier words"),
        ] {
            command(h, OPTIONS);
            choose_preference(h, options::LANGUAGE, lang);
            command(h, panels::DATA);
            command(h, GUIDE);
            SetDlgItemTextW(h, panels::HELP_SEARCH, wide(term).as_ptr());
            assert_eq!(panels::SELECTED.get(), panels::TOPIC + 2);
            command(h, HOME);
            let mut buf = [0u16; 80];
            let n = GetDlgItemTextW(h, OPEN_SYSTEM, buf.as_mut_ptr(), 80);
            assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), caption);
            assert_eq!(read_tip(h, OPEN_SYSTEM), guide::hint(panels::SYSTEM));
            let before = startup::admin_requested();
            SendDlgItemMessageW(h, OPEN_SYSTEM, BM_CLICK, 0, 0);
            assert_eq!(panels::PAGE.get(), OPTIONS);
            assert_eq!(panels::SECTION.get(), panels::SYSTEM);
            assert_eq!(GetFocus(), GetDlgItem(h, panels::SYSTEM));
            for id in [options::LOGIN, options::ADMIN] {
                assert_ne!(
                    GetWindowLongW(GetDlgItem(h, id), GWL_STYLE) as u32 & WS_VISIBLE,
                    0
                );
            }
            assert_eq!(startup::admin_requested(), before);
            assert_eq!(selection(edit), (1, 4));
            let n = GetWindowTextW(edit, buf.as_mut_ptr(), 80);
            assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), "Bản nháp");
            command(h, GUIDE);
            let n = GetDlgItemTextW(h, panels::HELP_SEARCH, buf.as_mut_ptr(), 80);
            assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), term);
        }
        DestroyWindow(h);
    }
}
#[test]
fn compact_tray_keeps_settings_and_typing_aids() {
    assert_eq!(
        TRAY_COMMANDS,
        [
            OPEN,
            assist::ABBR,
            assist::SPELL,
            assist::ACCENTS,
            assist::CAPS,
            assist::JOINED,
            OPTIONS,
            options::UPDATE,
            EXIT,
        ]
    );
}

#[test]
fn tray_switches_match_settings_without_opening_window() {
    use telex::smart;
    unsafe {
        let h = create();
        for (i, flag) in [
            smart::ABBR,
            smart::SPELL,
            smart::ACCENTS,
            smart::CAPS,
            smart::JOINED,
        ]
        .into_iter()
        .enumerate()
        {
            let index = i + 1;
            let before = assist::FLAGS.get();
            for expected in [before ^ flag, before] {
                flyout::NEXT_CHOICE.set(Some(index));
                SendMessageW(h, TRAY, 1, WM_RBUTTONUP as isize);
                assert_eq!(assist::FLAGS.get(), expected);
                assert_eq!(settings::read(), expected);
                assert_eq!(tray_items()[index].1 != 0, expected & flag != 0);
                assert_eq!(IsWindowVisible(h), 0);
            }
        }
        DestroyWindow(h);
    }
}

#[test]
fn switch_padding_and_tray_order_match_input_settings() {
    unsafe {
        let h = create();
        let check = |id, x, y, width| {
            let child = GetDlgItem(h, id);
            assert!(!child.is_null());
            let mut r = RECT::default();
            GetWindowRect(child, &mut r);
            let mut p = POINT {
                x: r.left,
                y: r.top,
            };
            ScreenToClient(h, &mut p);
            assert_eq!(
                (p.x, p.y, r.right - r.left),
                (view::px(x - 8), view::px(y), view::px(width + 16)),
                "switch {id}"
            );
        };
        check(PORTABLE, 22, 502, 128);
        for _ in 0..2 {
            command(h, EXPANSIONS);
            check(assist::ABBR, 23, 155, 104);
            command(h, OPTIONS);
            command(h, panels::INPUT);
            for (i, &id) in TRAY_COMMANDS[1..=5].iter().enumerate() {
                check(id, 243, 159 + 48 * i as i32, 333);
            }
            check(assist::ESC, 243, 399, 333);
            command(h, panels::SYSTEM);
            check(options::LOGIN, 243, 169, 333);
            check(options::ADMIN, 243, 274, 333);
            command(h, panels::DATA);
            check(options::AUTO_BACKUP, 243, 271, 333);
            check(options::AUTO, 243, 353, 333);
        }
        DestroyWindow(h);
    }
}
#[test]
fn tray_click_switches_once_and_double_click_only_opens() {
    unsafe {
        let h = create();
        assert!(!h.is_null());
        command(h, VI);
        for expected in [false, true] {
            SendMessageW(h, TRAY, 1, WM_LBUTTONDOWN as isize);
            SendMessageW(h, TRAY, 1, WM_LBUTTONUP as isize);
            assert_ne!(VIET.get(), expected);
            SendMessageW(h, WM_TIMER, TRAY_CLICK, 0);
            SendMessageW(h, WM_TIMER, TRAY_CLICK, 0);
            assert_eq!(VIET.get(), expected);
            assert_eq!(settings::read() & telex::smart::ENGLISH == 0, expected);
            assert_eq!(IsWindowVisible(h), 0);
        }
        for second in [WM_LBUTTONDBLCLK, WM_LBUTTONDOWN] {
            assert_eq!(tray_event(h, WM_LBUTTONDOWN), None);
            assert_eq!(tray_event(h, WM_LBUTTONUP), None);
            assert_eq!(tray_event(h, second), Some(OPEN));
            assert_eq!(tray_event(h, WM_LBUTTONUP), None);
            assert_eq!(tray_event(h, WM_TIMER), None);
            assert!(VIET.get());
        }
        DestroyWindow(h);
    }
}
#[test]
fn sign_in_stays_hidden_while_explorer_starts() {
    unsafe {
        let h = create();
        assert!(!h.is_null());
        assert!(startup::save(startup::Mode::Portable));
        attach_tray(h);
        assert!(!HAS_TRAY.get());
        command(h, EN);
        open_session(h, "--startup-portable");
        assert!(portable::enabled() && VIET.get());
        assert_eq!(IsWindowVisible(h), 0);
        SendMessageW(h, WM_TIMER, TRAY_RETRY, 0);
        assert_eq!(TRAY_DELAY.get(), 4000);
        assert_eq!(IsWindowVisible(h), 0);
        portable::stop();
        assert!(startup::save(startup::Mode::Tray));
        command(h, EN);
        open_session(h, "--startup-tray");
        assert!(portable::enabled() && VIET.get());
        assert_eq!(IsWindowVisible(h), 0);
        portable::stop();
        command(h, options::LOGIN);
        assert_eq!(startup::load(), startup::Mode::Off);
        open_session(h, "--startup-tray");
        assert!(!portable::enabled());
        assert_eq!(IsWindowVisible(h), 0);
        DestroyWindow(h);
    }
}
unsafe fn choose_preference(h: HWND, id: i32, index: usize) {
    flyout::NEXT_CHOICE.set(Some(index));
    command(h, id);
    assert_eq!(flyout::NEXT_CHOICE.get(), None);
}
#[test]
fn themed_editor_preserves_draft_and_mode() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let original = settings::read();
        let draft = "Gõ Việt trên Windows";
        SetWindowTextW(edit, wide(draft).as_ptr());
        for index in [1, 2] {
            command(h, OPTIONS);
            choose_preference(h, options::STYLE, index);
            assert_eq!(options::style_index(), index);
            assert!(view::illustrated());
            render(h);
            command(h, HOME);
            for night in [false, true] {
                if view::dark() != night {
                    command(h, OPTIONS);
                    command(h, if night { options::DARK } else { options::LIGHT });
                    command(h, HOME);
                }
                assert_eq!(view::dark(), night);
                assert_eq!(
                    settings::read() & settings::PALETTE,
                    settings::STYLES[index]
                );
                assert!(view::illustrated() && view::fade::draft_visible());
                render(h);
                let mut buf = [0; 48];
                let n = GetWindowTextW(edit, buf.as_mut_ptr(), 48);
                assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), draft);
            }
            let single = scrollbar::draft_clearance();
            SetWindowTextW(
                edit,
                w!("Dòng thứ nhất\r\nDòng thứ hai vẫn gõ được tiếng Việt."),
            );
            assert!(view::fade::draft_visible());
            assert!(scrollbar::draft_clearance() > single);
            render_to(h, Some("target/two-line-draft.bmp"));
            SetWindowTextW(edit, w!("a\r\nb\r\nc"));
            assert!(view::fade::draft_visible());
            command(h, CLEAR);
            assert!(view::fade::draft_visible());
            SetWindowTextW(edit, wide(draft).as_ptr());
            assert!(view::fade::draft_visible());
            assert_eq!(scrollbar::draft_clearance(), single);
        }
        command(h, OPTIONS);
        choose_preference(h, options::STYLE, 0);
        assert!(view::illustrated());
        command(h, options::LIGHT);
        assert_eq!(settings::read(), original);
        DestroyWindow(h);
    }
}

#[test]
fn system_appearance() {
    use telex::smart::{SYSTEM_THEME, THEME_MASK};
    unsafe {
        let h = create();
        command(h, OPTIONS);
        let before = settings::read();
        assert_eq!(view::caption(options::LANGUAGE), "Tiếng Việt");
        assert_eq!(view::caption(options::THEME), "Sáng");
        settings::TEST_WINDOWS_DARK.set(true);
        SendMessageW(h, WM_SETTINGCHANGE, 0, 0);
        assert!(!view::dark());
        choose_preference(h, options::THEME, 2);
        assert_eq!(view::caption(options::THEME), "Theo hệ thống");
        assert!(view::dark());
        let saved = settings::read();
        assert_eq!(saved, before | SYSTEM_THEME);
        render(h);
        command(h, options::THEME); // dismiss menu without choosing
        assert_eq!(settings::read(), saved);
        settings::TEST_WINDOWS_DARK.set(false);
        SendMessageW(h, WM_SETTINGCHANGE, 0, 0);
        assert!(!view::dark());
        assert_eq!(settings::read(), saved);
        render(h);
        settings::TEST_WINDOWS_DARK.set(true);
        SendMessageW(h, WM_THEMECHANGED, 0, 0);
        assert!(view::dark());
        choose_preference(h, options::LANGUAGE, 1);
        assert_eq!(view::caption(options::THEME), "System");
        assert_eq!(view::caption(options::LANGUAGE), "English");
        assert_eq!(settings::read() & THEME_MASK, SYSTEM_THEME);
        choose_preference(h, options::THEME, 1);
        settings::TEST_WINDOWS_DARK.set(false);
        SendMessageW(h, WM_SETTINGCHANGE, 0, 0);
        assert!(view::dark() && english_ui());
        choose_preference(h, options::THEME, 0);
        assert!(!view::dark() && english_ui());
        assert_eq!(settings::read() & THEME_MASK, 0);
        DestroyWindow(h);
    }
}

#[test]
fn dark_preview() {
    unsafe {
        assert!(settings::save_macros("bn=bao nhiêu\r\nbth=bình thường\r\ncbi=chuẩn bị\r\ndc=được\r\nđc=địa chỉ\r\nct=công ty\r\nnt=nhắn tin\r\nhn=hôm nay"));
        let h = create();
        assert!(!view::dark());
        command(h, OPTIONS);
        command(h, assist::JOINED);
        choose_preference(h, options::THEME, 1);
        assert!(view::dark());
        let night = view::colors(settings::TET, true).unwrap();
        assert_eq!(view::surface(view::BG), night.bg);
        assert_eq!(view::surface(view::WHITE), night.panel);
        assert_eq!(view::surface(view::LINE), night.line);
        assert_ne!(settings::read() & telex::smart::DARK, 0);
        render(h);
        for section in panels::INPUT..=panels::DATA {
            command(h, section);
            render(h);
        }
        command(h, panels::APPEARANCE);
        command(h, EXPANSIONS);
        render(h);
        popup::CANCEL_NEXT.set(true);
        command(h, options::DROP);
        assert_eq!(options::count(), 8);
        command(h, HOME);
        modifiers([0; 256]);
        let editor = GetDlgItem(h, EDIT);
        for ch in "Anhs sao ddeem cho con. ".encode_utf16() {
            SendMessageW(editor, WM_CHAR, ch as usize, 0);
        }
        render(h);
        command(h, KEYS);
        render(h);
        command(h, GUIDE);
        render(h);
        command(h, OPTIONS);
        choose_preference(h, options::LANGUAGE, 1);
        assert!(view::dark());
        assert_eq!(view::caption(options::THEME), "Dark");
        render(h);
        choose_preference(h, options::THEME, 0);
        assert!(!view::dark());
        assert_eq!(
            view::surface(view::BG),
            view::colors(settings::TET, false).unwrap().bg
        );
        assert_eq!(settings::read() & telex::smart::DARK, 0);
        DestroyWindow(h);
    }
}
#[test]
fn editor_scroll_and_project_link() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let bar = GetDlgItem(h, EDIT_BAR);
        let shown = |hwnd| GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE != 0;
        assert!(!bar.is_null() && !shown(bar));
        assert_eq!(GetWindowLongW(edit, GWL_STYLE) as u32 & WS_VSCROLL, 0);
        let lines: Vec<_> = (1..=28)
            .map(|i| format!("Dòng {i}    Ánh sao đêm cho con"))
            .collect();
        SetWindowTextW(edit, wide(&lines.join("\r\n")).as_ptr());
        assert_eq!(SendMessageW(edit, EM_GETLINECOUNT, 0, 0), 28);
        assert!(shown(bar));
        let first = || SendMessageW(edit, EM_GETFIRSTVISIBLELINE, 0, 0) as i32;
        assert_eq!(first(), 0);
        let half = (-60i32 as u16 as usize) << 16;
        SendMessageW(edit, WM_MOUSEWHEEL, half, 0);
        assert_eq!(first(), 0);
        SendMessageW(bar, WM_MOUSEWHEEL, half, 0);
        assert!(first() > 0);
        assert_eq!(GetScrollPos(bar, SB_CTL), first());
        SendMessageW(h, scrollbar::MOVE_TO, 0, bar as isize);
        let y = |n| (view::px(n) as isize) << 16;
        SendMessageW(bar, WM_LBUTTONDOWN, 1, y(5));
        let mut track = RECT::default();
        assert_ne!(GetClientRect(bar, &mut track), 0);
        let bottom = ((track.bottom - 1) as isize) << 16;
        SendMessageW(bar, WM_MOUSEMOVE, 1, bottom);
        SendMessageW(bar, WM_LBUTTONUP, 0, bottom);
        let mut range = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as _,
            fMask: SIF_RANGE | SIF_PAGE,
            ..Default::default()
        };
        GetScrollInfo(bar, SB_CTL, &mut range);
        assert_eq!(range.nMax, 27);
        assert!(range.nPage > 0 && range.nPage < 28);
        assert_eq!(first(), 28 - range.nPage as i32);
        assert_eq!(GetScrollPos(bar, SB_CTL), first());
        let last = first();
        SendMessageW(bar, WM_LBUTTONDOWN, 1, y(10));
        SendMessageW(bar, WM_LBUTTONUP, 0, y(10));
        assert!(first() < last);
        let pos = first();
        render(h);
        command(h, OPTIONS);
        assert!(!shown(bar));
        let github = GetDlgItem(h, options::GITHUB);
        assert!(!github.is_null() && !shown(github));
        choose_preference(h, options::LANGUAGE, 1);
        command(h, panels::DATA);
        assert!(shown(github));
        let backup = GetDlgItem(h, options::AUTO_BACKUP);
        assert!(!backup.is_null() && shown(backup));
        assert!(guide::hint(options::AUTO_BACKUP).contains(".gvbackup"));
        assert!(guide::hint(options::GITHUB).contains("btanh258/GoViet"));
        render(h);
        command(h, panels::APPEARANCE);
        choose_preference(h, options::LANGUAGE, 0);
        choose_preference(h, options::THEME, 1);
        command(h, HOME);
        assert!(shown(bar) && !shown(github));
        assert_eq!(first(), pos);
        render(h);
        SendMessageW(edit, EM_SETSEL, 4, 4);
        SendMessageW(edit, EM_SCROLLCARET, 0, 0);
        assert_eq!(GetScrollPos(bar, SB_CTL), first());
        SendMessageW(edit, WM_VSCROLL, SB_TOP as usize, 0);
        assert_eq!(first(), 0);
        assert_eq!(GetScrollPos(bar, SB_CTL), 0);
        SetWindowTextW(edit, wide(&"Gõ Việt ".repeat(150)).as_ptr());
        assert!(shown(bar));
        SetWindowTextW(edit, w!("Gõ Việt"));
        assert!(!shown(bar));
        DestroyWindow(h);
    }
}
#[test]
fn delete_follows_each_palette_and_defaults_to_cancel() {
    unsafe {
        assert!(settings::save_macros("bn=bao nhiêu"));
        let h = create();
        for index in 1..settings::STYLES.len() {
            command(h, OPTIONS);
            choose_preference(h, options::STYLE, index);
            for night in [false, true] {
                command(h, OPTIONS);
                command(h, if night { options::DARK } else { options::LIGHT });
                command(h, EXPANSIONS);
                let palette = view::colors(settings::STYLES[index], night).unwrap();
                assert_eq!(view::surface(view::TEAL), palette.accent);
                let cell = GetDlgItem(h, options::TABLE);
                SendMessageW(cell, WM_MOUSEMOVE, 0, 0);
                assert!(options::hot(0));
                if settings::STYLES[index] == settings::BLOSSOM && night {
                    render_to(h, Some("target/blossom-delete.bmp"));
                }
                SendMessageW(cell, WM_MOUSELEAVE, 0, 0);
                popup::CANCEL_NEXT.set(true);
                command(h, options::DROP);
                assert!(!popup::CANCEL_NEXT.get());
                assert_eq!(options::count(), 1);
                if settings::STYLES[index] == settings::BLOSSOM && night {
                    std::fs::copy("target/dark-popup.bmp", "target/blossom-confirm.bmp").unwrap();
                }
            }
        }
        DestroyWindow(h);
    }
}
#[test]
fn filtered_shortcuts_and_scrolling() {
    use options::{
        count, filtering, flush, visible, ADD, CLEAR_SEARCH, DROP, SCROLL, SEARCH, TABLE,
    };
    unsafe {
        let sample="bn=bao nhiêu\r\nbth=bình thường\r\ncbi=chuẩn bị\r\ndc=được\r\nđc=địa chỉ\r\nct=công ty\r\nnt=nhắn tin\r\nhn=hôm nay\r\nvd=ví dụ\r\nko=không\r\nkq=kết quả\r\ntp=thành phố";
        assert!(settings::save_macros(sample));
        let h = create();
        command(h, EXPANSIONS);
        let first = || {
            let mut buf = [0u16; 24];
            let n = GetDlgItemTextW(h, TABLE, buf.as_mut_ptr(), 24);
            String::from_utf16_lossy(&buf[..n as usize])
        };
        let find = |query: &str| {
            SetDlgItemTextW(h, SEARCH, wide(query).as_ptr());
        };
        assert_eq!(count(), 12);
        render(h);
        assert!(visible(SCROLL));
        let cell = GetDlgItem(h, TABLE + 2);
        SendMessageW(cell, WM_MOUSEMOVE, 0, 0);
        assert!(options::hot(1));
        render_to(h, Some("target/delete-hover.bmp"));
        SendMessageW(cell, WM_MOUSELEAVE, 0, 0);
        assert!(!options::hot(1));
        let bar = GetDlgItem(h, SCROLL);
        let point = |y: i32| ((view::px(y) as isize) << 16) | view::px(8) as isize;
        let top = || {
            SendMessageW(h, WM_VSCROLL, SB_TOP as usize, bar as isize);
        };
        SendMessageW(bar, WM_LBUTTONDOWN, 1, point(295));
        SendMessageW(bar, WM_LBUTTONUP, 0, point(295));
        assert_eq!(first(), "bth");
        top();
        SendMessageW(bar, WM_MOUSEMOVE, 0, point(15));
        render(h);
        std::fs::copy("target/macros.bmp", "target/scroll-hover.bmp").unwrap();
        SendMessageW(bar, WM_LBUTTONDOWN, 1, point(15));
        SendMessageW(bar, WM_MOUSEMOVE, 1, point(305));
        SendMessageW(bar, WM_LBUTTONUP, 0, point(305));
        assert_eq!(first(), "bth");
        assert_ne!(GetCapture(), bar);
        SendMessageW(bar, WM_MOUSELEAVE, 0, 0);
        top();
        render(h);
        assert_eq!(first(), "bn");
        SendMessageW(
            GetDlgItem(h, TABLE),
            WM_MOUSEWHEEL,
            (-120i32 as u16 as usize) << 16,
            0,
        );
        assert_eq!(first(), "bth");
        SendMessageW(
            h,
            WM_VSCROLL,
            SB_BOTTOM as usize,
            GetDlgItem(h, SCROLL) as isize,
        );
        assert_eq!(first(), "bth");
        for unit in "binh thuong".encode_utf16() {
            SendDlgItemMessageW(h, SEARCH, WM_CHAR, unit as usize, 0);
        }
        assert_eq!(count(), 1);
        assert_eq!(first(), "bth");
        assert_eq!(settings::macros(), sample);
        find("BINH thuong");
        assert_eq!(count(), 1);
        assert_eq!(first(), "bth");
        render(h);
        assert_eq!(options::checked(h).unwrap(), sample);
        assert!(!visible(SCROLL));
        assert!(!visible(TABLE + 2));
        find("BÌNH");
        assert_eq!(first(), "bth");
        find("dc");
        assert_eq!(count(), 2);
        SetDlgItemTextW(h, TABLE + 3, w!("địa chỉ mới"));
        flush(h);
        assert_eq!(settings::macros(), sample.replace("địa chỉ", "địa chỉ mới"));
        let before = settings::macros();
        popup::CANCEL_NEXT.set(true);
        command(h, DROP);
        assert_eq!(count(), 2);
        assert_eq!(first(), "dc");
        assert_eq!(settings::macros(), before);
        command(h, DROP);
        assert_eq!(first(), "đc");
        assert!(!settings::macros().contains("dc=được"));
        assert!(settings::macros().contains("đc=địa chỉ mới"));
        find("notfound");
        assert_eq!(count(), 0);
        assert!(!visible(TABLE));
        command(h, CLEAR_SEARCH);
        assert_eq!(count(), 11);
        assert_eq!(first(), "bn");
        command(h, options::SORT_CODE);
        assert_eq!(first(), "bn");
        command(h, options::SORT_CODE);
        assert_eq!(first(), "vd");
        command(h, options::SORT_CODE);
        find("ct");
        popup::TEST_ROW.set(Some(("tt".into(), "tiếp tục".into())));
        command(h, ADD);
        assert_eq!(count(), 12);
        assert!(!filtering());
        find("tt");
        assert_eq!(first(), "tt");
        flush(h);
        assert!(settings::macros().ends_with("tt=tiếp tục"));
        let saved = settings::macros();
        SetDlgItemTextW(h, TABLE, w!(""));
        SetDlgItemTextW(h, TABLE + 1, w!(""));
        flush(h);
        assert!(options::checked(h).is_err());
        assert_eq!(settings::macros(), saved);
        DestroyWindow(h);
    }
}
#[test]
fn vietnamese_shortcut_fields() {
    unsafe {
        modifiers([0; 256]);
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let type_into = |field: HWND, keys: &str| {
            for c in keys.encode_utf16() {
                SendMessageW(field, WM_CHAR, c as usize, 0);
            }
        };
        let content = |field: HWND| {
            let mut buf = [0u16; 128];
            let n = GetWindowTextW(field, buf.as_mut_ptr(), 128);
            String::from_utf16_lossy(&buf[..n as usize])
        };
        for (mode, keys, upper) in [(TELEX, "ddc", "Ddc"), (VNI, "d9c", "D9c")] {
            command(h, mode);
            command(h, EXPANSIONS);
            let search = GetDlgItem(h, options::SEARCH);
            let saved = settings::macros();
            type_into(search, keys);
            assert_eq!(content(search), "đc");
            command(h, options::CLEAR_SEARCH);
            type_into(
                search,
                if mode == TELEX {
                    "tieengs Vieetj"
                } else {
                    "tieng61 Viet65"
                },
            );
            assert_eq!(content(search), "tiếng Việt");
            assert!(!options::pending());
            assert_eq!(settings::macros(), saved);
            command(h, options::CLEAR_SEARCH);
            let code = GetDlgItem(h, options::TABLE);
            let value = GetDlgItem(h, options::TABLE + 1);
            SetWindowTextW(code, w!(""));
            type_into(code, keys);
            assert_eq!(content(code), "đc");
            SetWindowTextW(value, w!("được"));
            options::flush(h);
            assert!(!options::pending());
            assert!(settings::macros().starts_with("đc=được"));
            command(h, HOME);
            for (s, expected, undo) in [(keys, "được ", "đc"), (upper, "Được ", "Đc")] {
                command(h, CLEAR);
                type_into(edit, &format!("{s} "));
                assert_eq!(content(edit), expected);
                type_into(edit, "\u{8}");
                assert_eq!(content(edit), undo);
                command(h, CLEAR);
                type_into(edit, &format!("{s}\r"));
                assert_eq!(content(edit), format!("{}\r\n", expected.trim_end()));
            }
        }
        DestroyWindow(h);
    }
}
#[test]
fn escaped_telex_tones_in_draft_and_filenames() {
    unsafe {
        modifiers([0; 256]);
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let input = |keys: &str| {
            for c in keys.encode_utf16() {
                SendMessageW(edit, WM_CHAR, c as usize, 0);
            }
            let mut buf = [0u16; 128];
            let n = GetWindowTextW(edit, buf.as_mut_ptr(), 128);
            String::from_utf16_lossy(&buf[..n as usize])
        };
        for flags in [0, telex::smart::JOINED] {
            assist::FLAGS.set((telex::smart::DEFAULTS & !telex::smart::CAPS) | flags);
            for (keys, expected) in [
                ("e", "e"),
                ("x", "ẽ"),
                ("x", "ex"),
                ("e", "exe"),
                ("\u{1b}", "exxe"),
                ("\u{8}", "exe"),
            ] {
                assert_eq!(input(keys), expected);
                let end = expected.encode_utf16().count();
                assert_eq!(selection(edit), (end, end));
            }
            for (keys, expected) in [
                ("file exxe ", "file exe "),
                ("tool.exxe", "tool.exe"),
                ("test.exxe\r", "test.exe\r\n"),
                ("test.exe ", "test.exe "),
                ("test.EXXE, ", "test.EXE, "),
                ("exx\u{8}", "ẽ"),
                ("exxe\u{8}e", "exe"),
                ("tieengs Vieetj exxe", "tiếng Việt exe"),
            ] {
                command(h, CLEAR);
                assert_eq!(input(keys), expected, "{keys:?}, flags={flags}");
            }
            command(h, CLEAR);
        }
        command(h, VNI);
        assert_eq!(input("exxe"), "exxe");
        DestroyWindow(h);
    }
}

#[test]
fn restore_selected_word_preserves_spaces_and_undo() {
    unsafe {
        modifiers([0; 256]);
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let content = || {
            let mut buf = [0u16; 128];
            let n = GetWindowTextW(edit, buf.as_mut_ptr(), 128);
            String::from_utf16_lossy(&buf[..n as usize])
        };
        for (mode, keys) in [(TELEX, "esc"), (VNI, "e1c")] {
            command(h, mode);
            for space in [" ", "  ", "\u{a0}", "\u{202f}"] {
                let text = format!("Gõ éc{space}rồi");
                SetWindowTextW(edit, wide(&text).as_ptr());
                let end = 5 + space.encode_utf16().count();
                SendMessageW(edit, EM_SETSEL, 3, end as isize);
                SendMessageW(edit, WM_CHAR, 27, 0);
                assert_eq!(content(), format!("Gõ {keys}{space}rồi"));
                assert_eq!(selection(edit), (end + 1, end + 1));
                SendMessageW(edit, WM_CHAR, 8, 0);
                assert_eq!(content(), text);
                assert_eq!(selection(edit), (end, end));
            }
        }
        DestroyWindow(h);
    }
}

#[test]
fn editor() {
    unsafe {
        modifiers([0u8; 256]);
        let h = create();
        assert!(!h.is_null());
        let edit = GetDlgItem(h, EDIT);
        assert!(!edit.is_null());
        let input = |s: &str| {
            modifiers([0u8; 256]);
            for ch in s.encode_utf16() {
                SendMessageW(edit, WM_CHAR, ch as usize, 0);
            }
        };
        let text = || {
            let mut s = [0; 256];
            let n = GetWindowTextW(edit, s.as_mut_ptr(), 256);
            String::from_utf16_lossy(&s[..n as usize])
        };
        command(h, VNI);
        assert!(vni());
        assert!(!assist::toggle(assist::JOINED));
        input("O6 A1 ");
        assert_eq!(text(), "Ô A1 ");
        input("\u{8}");
        assert_eq!(text(), "Ô Á");
        command(h, CLEAR);
        input("D9inh5 ly1 Viete2 ");
        assert_eq!(text(), "Định lý Viète ");
        command(h, CLEAR);
        command(h, assist::JOINED);
        assert!(settings::read() & telex::smart::JOINED != 0);
        input("hai2iiiii haiiiiii2 hai2iinha2 mo2oooooooooo me1eeee ma2aaaaaa me2oooooooooooo be16 be1ee mo26 mo2oo windows release ");
        assert_eq!(
            text(),
            "hàiiiiii hàiiiiii hàiiinhà mòoooooooooo méeeee màaaaaaa mèoooooooooooo bế béee mồ mòoo windows release "
        );
        command(h, CLEAR);
        input("nma2 d9a6yne2 ");
        assert_eq!(text(), "nmà đâynè ");
        command(h, CLEAR);
        input(&"Ap1dung5choca3ca6udai2nhu7va6y5luo6nnha".repeat(3));
        assert_eq!(text(), "Ápdụngchocảcâudàinhưvậyluônnha".repeat(3));
        command(h, CLEAR);
        command(h, TELEX);
        input("haifiiiii haiiiiiif haifiinhaf mofoooooooooo meseeee mafaaaaaa mefoooooooooooo bese besee mofo mofoo windows release ");
        assert_eq!(
            text(),
            "hàiiiiii hàiiiiii hàiiinhà mòoooooooooo méeeee màaaaaaa mèoooooooooooo bế béee mồ mòoo windows release "
        );
        command(h, CLEAR);
        input("test Test testing Anh hay sao ");
        assert_eq!(text(), "tét Tét testing Anh hay sao ");
        command(h, CLEAR);
        input("treen ban coong hay sao? ");
        assert_eq!(text(), "trên ban công hay sao? ");
        command(h, CLEAR);
        input("tour inbox soong soongs https://example.org/hoso/");
        assert_eq!(text(), "tour inbox sông sống https://example.org/hoso/");
        command(h, CLEAR);
        input("www.example.org?lang=vi test@example.org ");
        assert_eq!(text(), "www.example.org?lang=vi test@example.org ");
        command(h, CLEAR);
        input("theem theme ");
        assert_eq!(text(), "thêm theme ");
        input("\u{8}");
        assert_eq!(text(), "thêm thêm");
        command(h, CLEAR);
        input("theem theem unit test, theme ");
        assert_eq!(text(), "thêm thêm unit test, thêm ");
        command(h, CLEAR);
        input("windowws release Released releasing PowerPoint Excel keyboard ");
        assert_eq!(
            text(),
            "windows release Released releasing PowerPoint Excel keyboard "
        );
        command(h, CLEAR);
        input("nmaf ddaaynef ");
        assert_eq!(text(), "nmà đâynè ");
        command(h, CLEAR);
        input(&"Apsdungjchocarcaaudaifnhuwvaayjluoonnha".repeat(3));
        assert_eq!(text(), "Ápdụngchocảcâudàinhưvậyluônnha".repeat(3));
        command(h, CLEAR);
        command(h, assist::JOINED);
        command(h, VNI);
        assert_ne!(settings::read() & telex::smart::VNI, 0);
        for (keys, expected) in [
            ("Tieng61 Viet65", "Tiếng Việt"),
            ("day \u{8}96", "đây"),
            ("tri3 \u{8}e6n", "triển"),
            ("vi5 \u{8}e6t", "việt"),
            ("nao2p\u{8}", "nào"),
            ("ko(", "không("),
            ("a11\u{8}", "á"),
            ("a66\u{8}", "â"),
            ("A1\u{1b}", "A1"),
            ("0123456789", "0123456789"),
            ("ww", "ww"),
            ("Toi6 di9 an8 com7.", "Tôi đi ăn cơm."),
            ("Toi6, chao2.", "Tôi, chào."),
            ("Anh3 sao d9e6m.", "Ảnh sao đêm."),
        ] {
            command(h, CLEAR);
            input(keys);
            assert_eq!(text(), expected, "{keys}");
        }
        SendMessageW(edit, EM_SETSEL, 2, 2);
        input("1");
        assert_eq!(text(), "Ánh sao đêm.");
        command(h, CLEAR);
        input("a");
        SendMessageW(edit, WM_KEYDOWN, VK_NUMPAD1 as _, 0);
        SendMessageW(edit, WM_CHAR, 49, 0x4f0001);
        assert_eq!(text(), "a1");
        command(h, CLEAR);
        input("e1c");
        SendMessageW(edit, EM_SETSEL, 0, 2);
        input("\u{1b}");
        assert_eq!(text(), "e1c");
        input("\u{8}");
        assert_eq!(text(), "éc");
        command(h, CLEAR);
        input("Tieng61 Viet65");
        render(h);
        command(h, TELEX);
        command(h, CLEAR);
        input("Xin chaof! Tooi ddang gox tieengs Vieetj.");
        assert_eq!(text(), "Xin chào! Tôi đang gõ tiếng Việt.");
        command(h, CLEAR);
        input("Anhr\u{8}");
        assert_eq!(text(), "Anh");
        input(" ");
        assert_eq!(text(), "Anh ");
        command(h, CLEAR);
        input("Xin chao ");
        assert_eq!(text(), "Xin chào ");
        input("\u{8}");
        assert_eq!(text(), "Xin chao");
        input(" ");
        assert_eq!(text(), "Xin chao ");
        command(h, CLEAR);
        input("toi di, cu toi! ban be? cai ban; ban hang: toi nay.");
        assert_eq!(
            text(),
            "tôi đi, củ tỏi! bạn bè? cái bàn; bán hàng: tối nay."
        );
        command(h, CLEAR);
        input("Toi dang lam viec.");
        assert_eq!(text(), "Tôi đang làm việc.");
        command(h, CLEAR);
        input("khogn ");
        assert_eq!(text(), "không ");
        command(h, CLEAR);
        input("Hom nay troi ");
        assert_eq!(text(), "Hôm nay trời ");
        render(h);
        command(h, CLEAR);
        for id in 123..=124 {
            command(h, id);
        }
        input("Anhr\u{8} khogn xin chao ");
        assert_eq!(text(), "Anh khogn xin chao ");
        for id in 123..=124 {
            command(h, id);
        }
        command(h, CLEAR);
        input("Anhr ");
        input("\u{8}\u{8}");
        assert_eq!(text(), "Anh");
        command(h, CLEAR);
        input("anhss");
        assert_eq!(text(), "anhs");
        input("\u{8}");
        assert_eq!(text(), "ánh");
        assert_eq!(selection(edit), (3, 3));
        input("\u{8}");
        assert_eq!(text(), "anh");
        command(h, CLEAR);
        command(h, EN);
        input("anhss\u{8}");
        assert_eq!(text(), "anhs");
        command(h, VI);
        command(h, CLEAR);
        input("abc\u{8} aas\u{1b}");
        assert_eq!(text(), "ab aas");
        command(h, EN);
        input(" Tieengs");
        assert_eq!(text(), "ab aas Tieengs");
        command(h, VI);
        SendMessageW(edit, EM_SETSEL, 3, 6);
        input("Vieetj");
        assert_eq!(text(), "ab Việt Tieengs");
        SendMessageW(edit, EM_SETSEL, 0, 0);
        input("DDuwcs ");
        assert_eq!(text(), "Đức ab Việt Tieengs");
        command(h, CLEAR);
        input("Anhr sao ddeem cho con.");
        assert_eq!(text(), "Ảnh sao đêm cho con.");
        SendMessageW(edit, EM_SETSEL, 3, 3);
        input("s");
        assert_eq!(text(), "Ánh sao đêm cho con.");
        assert_eq!(selection(edit), (3, 3));
        SendMessageW(edit, EM_SETSEL, 1, 1);
        input("r");
        assert_eq!(text(), "Ảnh sao đêm cho con.");
        assert_eq!(selection(edit), (1, 1));
        let mut keyboard = [0u8; 256];
        keyboard[VK_CONTROL as usize] = 0x80;
        modifiers(keyboard);
        SetFocus(edit);
        assert!(panels::dispatch(h, VK_A as usize, false));
        assert_eq!(selection(edit), (0, 20));
        assert!(panels::dispatch(h, VK_A as usize, false));
        assert_eq!(selection(edit), (0, 20));
        modifiers([0u8; 256]);
        input("goc \u{8}\u{8}");
        assert_eq!(text(), "go");
        input("x");
        assert_eq!(text(), "gõ");
        input(" backspace");
        assert_eq!(text(), "gõ backspace");
        command(h, EN);
        modifiers(keyboard);
        assert!(panels::dispatch(h, VK_A as usize, false));
        modifiers([0u8; 256]);
        assert_eq!(selection(edit), (0, 12));
        input("go \u{8}x");
        assert_eq!(text(), "gox");
        command(h, VI);
        command(h, CLEAR);
        input("🌙 go, sao");
        SendMessageW(edit, EM_SETSEL, 5, 5);
        input("x");
        assert_eq!(text(), "🌙 gõ, sao");
        assert_eq!(selection(edit), (5, 5));
        command(h, CLEAR);
        input("go ");
        input("x");
        assert_eq!(text(), "go x");
        input("\r");
        input("goc \u{8}\u{8}x");
        assert_eq!(text(), "go x\r\ngõ");
        modifiers(keyboard);
        assert!(panels::dispatch(h, VK_A as usize, false));
        modifiers([0u8; 256]);
        assert_eq!(selection(edit), (0, 8));
        input("backspace");
        assert_eq!(text(), "backspace");
        command(h, CLEAR);
        input("tooi ddi awn cowm dday ");
        assert_eq!(text(), "tôi đi ăn cơm đay ");
        assert!(panels::dispatch(h, 8, false));
        input("a");
        assert_eq!(text(), "tôi đi ăn cơm đây");
        for expected in ["đay", "day", "da"] {
            assert!(panels::dispatch(h, 8, false));
            assert_eq!(text(), format!("tôi đi ăn cơm {expected}"));
        }
        command(h, CLEAR);
        input("day \u{8}da");
        assert_eq!(text(), "đây");
        command(h, CLEAR);
        for (typed, expected) in [
            ("ddaay\u{8}\u{8}a", "dây"),
            ("ddaay \u{8}\u{8}\u{8}a", "dây"),
            ("DDaay\u{8}\u{8}a", "Dây"),
            ("goxc\u{8}", "gõ"),
            ("goxc \u{8}os", "gốc"),
            ("goxc \u{8}\u{8}", "gõ"),
            ("day \u{8}da", "đây"),
            ("trir \u{8}een", "triển"),
            ("tis \u{8}eeng", "tiếng"),
            ("hof \u{8}an", "hoàn"),
            ("duong \u{8}dwf", "đường"),
            ("nuoc \u{8}ws", "nước"),
            ("mafp\u{8}", "mà"),
            ("bort\u{8}", "bỏ"),
            ("Goxc \u{8}so", "Gốc"),
            ("goxc \u{8}os\u{8}", "gôc"),
        ] {
            for c in typed.chars() {
                if c == '\u{8}' {
                    assert!(panels::dispatch(h, 8, false));
                } else {
                    input(&c.to_string());
                }
            }
            assert_eq!(text(), expected, "{typed}");
            command(h, CLEAR);
        }
        input("uuw theese");
        assert_eq!(text(), "ưu thée");
        assert!(panels::dispatch(h, 8, false));
        assert_eq!(text(), "ưu thế");
        assert!(panels::dispatch(h, 8, false));
        assert_eq!(text(), "ưu thê");
        command(h, GUIDE);
        for id in panels::TOPIC..=panels::TOPIC_END {
            command(h, id);
            render(h);
        }
        command(h, panels::TOPIC + 2);
        render(h);
        command(h, KEYS);
        render(h);
        command(h, panels::BIND + shortcuts::SELECT as i32);
        modifiers(keyboard);
        assert!(panels::dispatch(h, VK_C as usize, false));
        assert_eq!(panels::RECORD.get(), Some(shortcuts::SELECT));
        assert!(panels::dispatch(h, VK_Q as usize, false));
        assert!(panels::RECORD.get().is_none());
        assert_eq!(shortcuts::read()[shortcuts::SELECT], shortcuts::CTRL | 81);
        command(h, HOME);
        assert_eq!(text(), "ưu thê");
        assert!(panels::dispatch(h, VK_A as usize, false));
        assert_eq!(selection(edit), (6, 6));
        assert!(panels::dispatch(h, VK_Q as usize, false));
        assert_eq!(selection(edit), (0, 6));
        modifiers([0u8; 256]);
        input("theese");
        command(h, KEYS);
        command(h, panels::BIND + shortcuts::COPY_ALL as i32);
        assert!(panels::dispatch(h, 115, false));
        assert_eq!(guide::expand("{9}"), "F4");
        command(h, HOME);
        for (keys, expected) in [
            ("naofp\u{8}", "nào"),
            ("naofp \u{8}\u{8}", "nào"),
            ("ww", "w"),
            ("ww\u{8}", "ư"),
            ("toi ", "toi "),
            ("toi nay ", "tối nay "),
            ("ko ", "không "),
            ("vd \u{8}", "vd"),
        ] {
            command(h, CLEAR);
            input(keys);
            assert_eq!(text(), expected, "{keys}");
        }
        command(h, CLEAR);
        input("hai esc sau");
        assert_eq!(text(), "hai éc sau");
        SendMessageW(edit, EM_SETSEL, 4, 6);
        assert!(panels::dispatch(h, 27, false));
        assert_eq!(text(), "hai esc sau");
        assert!(panels::dispatch(h, 8, false));
        assert_eq!(text(), "hai éc sau");
        command(h, CLEAR);
        input("esc");
        assert!(panels::dispatch(h, 27, false));
        assert_eq!(text(), "esc");
        assert!(panels::dispatch(h, 8, false));
        assert_eq!(text(), "éc");
        command(h, CLEAR);
        command(h, assist::CAPS);
        command(h, OPTIONS);
        assert!(!GetDlgItem(h, assist::JOINED).is_null());
        assert!(assist::toggle(assist::CAPS));
        render(h);
        command(h, HOME);
        input("nam. mai, lan! hoa? ko ");
        assert_eq!(text(), "Nam. Mai, lan! Hoa? Không ");
        command(h, CLEAR);
        command(h, assist::CAPS);
        command(h, OPTIONS);
        command(h, assist::ABBR);
        command(h, HOME);
        let before = assist::FLAGS.replace(0);
        input("ko ww Anhr\u{8} ddaay\u{8}\u{8}a naofp\u{8}");
        assert_eq!(text(), "ko w Anh dây nào");
        assist::FLAGS.set(before);
        command(h, CLEAR);
        command(h, OPTIONS);
        command(h, assist::ABBR);
        command(h, EXPANSIONS);
        popup::TEST_ROW.set(Some(("ct".into(), "công ty".into())));
        command(h, options::ADD);
        assert_eq!(options::count(), 5);
        SetWindowTextW(GetDlgItem(h, options::TABLE + 9), w!(""));
        SetWindowTextW(GetDlgItem(h, options::TABLE + 8), w!("ct"));
        let field = GetDlgItem(h, options::TABLE + 9);
        for c in "coong ty".encode_utf16() {
            SendMessageW(field, WM_CHAR, c as usize, 0);
        }
        SendMessageW(h, WM_TIMER, options::TIMER, 0);
        assert!(settings::macros().ends_with("ct=công ty"));
        popup::TEST_ROW.set(Some(("dangdo".into(), "tạm".into())));
        command(h, options::ADD);
        popup::TEST_ROW.set(Some(("tp".into(), "thành phố".into())));
        command(h, options::ADD);
        SetWindowTextW(GetDlgItem(h, options::TABLE + 11), w!(""));
        options::flush(h);
        assert!(settings::macros().ends_with("tp=thành phố"));
        assert!(settings::macros().contains("dangdo=tạm"));
        assert!(options::pending());
        command(h, options::DROP + 6);
        assert!(settings::macros().ends_with("dangdo=tạm"));
        command(h, options::DROP + 5);
        for _ in 0..4 {
            command(h, options::DROP);
        }
        assert!(GetDlgItem(h, 301).is_null());
        assert_eq!(settings::macros(), "ct=công ty");
        command(h, HOME);
        input("ct ");
        assert_eq!(text(), "công ty ");
        for c in (33..=126u8)
            .map(char::from)
            .filter(char::is_ascii_punctuation)
        {
            command(h, CLEAR);
            input(&format!("{c}ct"));
            SendMessageW(edit, WM_KEYDOWN, 0xdb, 0);
            input(&c.to_string());
            assert_eq!(text(), format!("{c}công ty{c}"), "symbol {c}");
            input("\u{8}");
            assert_eq!(text(), format!("{c}ct"));
        }
        let mut alt = [0; 256];
        alt[VK_MENU as usize] = 128;
        modifiers(alt);
        assert!(panels::dispatch(h, VK_Z as usize, false));
        assert!(!VIET.get());
        assert_eq!(icon_id(), 2);
        assert_ne!(SendMessageW(h, WM_GETICON, ICON_SMALL as usize, 0), 0);
        render(h);
        assert!(panels::dispatch(h, VK_Z as usize, false));
        assert!(VIET.get());
        assert_eq!(icon_id(), 1);
        modifiers([0u8; 256]);
        command(h, OPTIONS);
        choose_preference(h, options::LANGUAGE, 1);
        assert!(english_ui() && VIET.get());
        assert_eq!(view::caption(OPTIONS), "Settings");
        let title = || {
            let mut text = [0u16; 128];
            let n = GetWindowTextW(h, text.as_mut_ptr(), 128);
            String::from_utf16_lossy(&text[..n as usize])
        };
        assert_eq!(title(), window_title(IsUserAnAdmin() != 0));
        assert!(window_title(true).ends_with(" · Administrator"));
        assert_eq!(
            window_title(false),
            concat!("Gõ Việt ", env!("CARGO_PKG_VERSION"))
        );
        render(h);
        assert!(updater::enabled());
        command(h, options::AUTO);
        assert!(!updater::enabled());
        assert_eq!(settings::local::read(settings::local::DISABLED), 1);
        command(h, options::AUTO);
        assert!(updater::enabled());
        assert_eq!(startup::load(), startup::Mode::Off);
        command(h, options::LOGIN);
        assert_eq!(startup::load(), startup::Mode::Portable);
        command(h, EN);
        startup::resume(h, "--startup-tray");
        assert!(!portable::enabled());
        startup::resume(h, "--startup-portable");
        assert!(portable::enabled() && VIET.get());
        portable::stop();
        command(h, options::LOGIN);
        assert_eq!(startup::load(), startup::Mode::Off);
        command(h, GUIDE);
        SetDlgItemTextW(h, panels::HELP_SEARCH, w!("GoViet.gvbackup"));
        assert_eq!(panels::SELECTED.get(), panels::TOPIC_END);
        SetDlgItemTextW(h, panels::HELP_SEARCH, w!(""));
        for id in panels::TOPIC..=panels::TOPIC_END {
            command(h, id);
            render(h);
        }
        command(h, KEYS);
        render(h);
        command(h, HOME);
        render(h);
        command(h, OPTIONS);
        choose_preference(h, options::LANGUAGE, 0);
        assert!(window_title(true).ends_with(" · Quản trị"));
        assert_eq!(title(), window_title(IsUserAnAdmin() != 0));
        assert!(!english_ui() && VIET.get());
        assert!(!GetDlgItem(h, HIDE).is_null());
        assert!(GetWindowTextLengthW(GetDlgItem(h, HIDE)) > 0);
        let draft = text();
        assert!(!draft.is_empty());
        HAS_TRAY.set(true);
        SendMessageW(h, WM_CLOSE, 0, 0);
        assert_ne!(IsWindow(h), 0);
        assert_eq!(IsWindowVisible(h), 0);
        assert_eq!(text(), draft);
        HAS_TRAY.set(false);
        assert_ne!(
            GetMenuState(GetSystemMenu(h, 0), SYSTEM_EXIT as u32, MF_BYCOMMAND),
            u32::MAX
        );
        SendMessageW(h, WM_SYSCOMMAND, SYSTEM_EXIT, 0);
        assert_eq!(IsWindow(h), 0);
    }
}

#[test]
fn navigation_and_alt_shift() {
    unsafe {
        modifiers([0; 256]);
        let h = create();
        let mut ids = std::collections::BTreeSet::new();
        for id in TABS
            .into_iter()
            .chain(TABS.into_iter().flat_map(panels::ids))
        {
            assert!(
                ids.insert(id) || id == assist::ABBR,
                "duplicate control {id}"
            );
        }
        command(h, panels::INPUT_HELP);
        assert_eq!(panels::SECTION.get(), panels::INPUT);
        command(h, panels::TO_TABLE);
        assert_eq!(panels::PAGE.get(), EXPANSIONS);
        let before = settings::macros();
        popup::CANCEL_NEXT.set(true);
        options::edit_row(h, Some(0));
        assert_eq!(settings::macros(), before);
        popup::TEST_ROW.set(Some(("abc".into(), "ví dụ".into())));
        options::edit_row(h, Some(0));
        assert!(settings::macros().starts_with("abc=ví dụ"));
        command(h, GUIDE);
        SetDlgItemTextW(h, panels::HELP_SEARCH, w!("xoa tung lop dau"));
        assert_eq!(panels::SELECTED.get(), panels::TOPIC + 3);
        SetDlgItemTextW(h, panels::HELP_SEARCH, w!(""));
        SendMessageW(h, WM_MOUSEWHEEL, (-120i32 as u16 as usize) << 16, 0);
        assert!(panels::shown(panels::TOPIC));
        command(h, panels::TRY);
        assert_eq!(panels::PAGE.get(), HOME);
        command(h, KEYS);
        command(h, panels::BIND + shortcuts::MODE as i32);
        let both = || {
            panels::modifier(h, 18, true);
            panels::modifier(h, 16, true);
        };
        let release = || {
            panels::modifier(h, 18, false);
            panels::modifier(h, 16, false)
        };
        both();
        assert_eq!(panels::RECORD.get(), Some(shortcuts::MODE));
        assert!(release());
        assert_eq!(shortcuts::read()[shortcuts::MODE], shortcuts::ALT_SHIFT);
        let initial = VIET.get();
        both();
        panels::modifier(h, 65, true);
        panels::modifier(h, 65, false);
        assert!(!release());
        assert_eq!(initial, VIET.get());
        both();
        assert!(release());
        assert_ne!(initial, VIET.get());
        command(h, panels::RESET);
        assert_eq!(shortcuts::read(), shortcuts::DEFAULT);
        DestroyWindow(h);
    }
}

#[test]
fn guide_fits_and_repaints_every_filtered_topic() {
    use panels::{HELP_SEARCH, TOPIC, TOPIC_END};
    thread_local! {static PAINTED:Cell<u32> = const {Cell::new(0)};}
    unsafe extern "system" fn watch(
        h: HWND,
        msg: u32,
        w: usize,
        l: isize,
        _: usize,
        _: usize,
    ) -> isize {
        if msg == WM_DRAWITEM && (TOPIC..=TOPIC_END).contains(&(w as i32)) {
            PAINTED.set(PAINTED.get() | (1 << (w as i32 - TOPIC)));
        }
        DefSubclassProc(h, msg, w, l)
    }
    unsafe {
        let h = create();
        command(h, GUIDE);
        assert_ne!(SetWindowSubclass(h, Some(watch), 99, 0), 0);
        SetWindowPos(
            h,
            HWND_BOTTOM,
            -16000,
            -16000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let search = GetDlgItem(h, HELP_SEARCH);
        let repaint = || {
            RedrawWindow(h, null(), null_mut(), RDW_UPDATENOW | RDW_ALLCHILDREN);
        };
        let check = |first: i32| {
            repaint();
            let mask = PAINTED.replace(0);
            for id in TOPIC..=TOPIC_END {
                let row = id - first;
                let item = GetDlgItem(h, id);
                assert_eq!(IsWindowVisible(item) != 0, (0..10).contains(&row), "{id}");
                if !(0..10).contains(&row) {
                    continue;
                }
                let mut r = RECT::default();
                GetWindowRect(item, &mut r);
                let mut at = POINT {
                    x: r.left,
                    y: r.top,
                };
                ScreenToClient(h, &mut at);
                assert_eq!(at.y, view::px(161 + 38 * row));
                assert_ne!(
                    mask & (1 << (id - TOPIC)),
                    0,
                    "stale topic {id}, painted {mask:b}"
                );
            }
        };
        repaint();
        PAINTED.set(0);
        assert_eq!(TOPIC_END - TOPIC + 1, 10);
        SendMessageW(search, WM_MOUSEWHEEL, (-120i32 as u16 as usize) << 16, 0);
        repaint();
        for (term, index) in [
            ("doi ten tep", 8),
            ("go tieng anh", 7),
            ("backspace", 0),
            ("go lien co dau", 4),
            ("sua chinh ta", 4),
            ("goviet.gvbackup", 9),
            ("xoa tung lop dau", 3),
        ] {
            SetDlgItemTextW(h, HELP_SEARCH, wide(term).as_ptr());
            assert_eq!(panels::SELECTED.get(), TOPIC + index, "{term}");
            repaint();
            let mut r = RECT::default();
            GetWindowRect(GetDlgItem(h, TOPIC + index), &mut r);
            let mut pos = POINT {
                x: r.left,
                y: r.top,
            };
            ScreenToClient(h, &mut pos);
            assert_eq!(pos.y, view::px(161));
            PAINTED.set(0);
            SetDlgItemTextW(h, HELP_SEARCH, w!(""));
            check(TOPIC);
        }
        command(h, TOPIC_END);
        render(h);
        std::fs::copy("target/help.bmp", "target/guide-bottom.bmp").unwrap();
        SetDlgItemTextW(h, HELP_SEARCH, w!("xoa tung lop dau"));
        assert_eq!(panels::SELECTED.get(), TOPIC + 3);
        assert_eq!(IsWindowVisible(GetDlgItem(h, TOPIC)), 0);
        SetDlgItemTextW(h, HELP_SEARCH, w!(""));
        check(TOPIC);
        RemoveWindowSubclass(h, Some(watch), 99);
        DestroyWindow(h);
    }
}

#[test]
fn typing_into_visible_search_boxes() {
    unsafe {
        modifiers([0; 256]);
        let h = create();
        SetWindowPos(
            h,
            HWND_BOTTOM,
            -16000,
            -16000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        command(h, OPTIONS);
        assert!(GetDlgItem(h, options::TABLE).is_null());
        for (page, id) in [(GUIDE, panels::HELP_SEARCH), (EXPANSIONS, options::SEARCH)] {
            SendDlgItemMessageW(h, page, BM_CLICK, 0, 0);
            let search = GetDlgItem(h, id);
            assert_ne!(IsWindowVisible(search), 0);
            assert_ne!(IsWindowEnabled(search), 0);
            assert_eq!(GetFocus(), search);
            for (x, y) in [(40, 130), (125, 119), (99, 147)] {
                SetFocus(GetDlgItem(h, page));
                let pt = ((view::px(y) as isize) << 16) | view::px(x) as isize;
                SendMessageW(h, WM_LBUTTONDOWN, 1, pt);
                SendMessageW(h, WM_LBUTTONUP, 0, pt);
                assert_eq!(GetFocus(), search, "page={page} at {x},{y}");
            }
            UpdateWindow(h);
            SendMessageW(search, WM_LBUTTONDOWN, 1, 0x00080011);
            SendMessageW(search, WM_LBUTTONUP, 0, 0x00080011);
            for (mode, keys, expected) in [
                (TELEX, "tieengs", "tiếng"),
                (VNI, "tieng61", "tiếng"),
                (EN, "hello", "hello"),
            ] {
                command(h, mode);
                SetWindowTextW(search, w!(""));
                for k in keys.bytes() {
                    assert_eq!(GetFocus(), search);
                    let vk = k.to_ascii_uppercase() as usize;
                    assert!(!panels::dispatch(h, vk, false));
                    let scan = MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC);
                    SendMessageW(search, WM_KEYDOWN, vk, ((scan << 16) | 1) as _);
                    SendMessageW(search, WM_CHAR, k as _, ((scan << 16) | 1) as _);
                    SendMessageW(search, WM_KEYUP, vk, ((scan << 16) | 0xc0000001) as _);
                    UpdateWindow(h);
                    UpdateWindow(search);
                }
                let mut buf = [0; 128];
                let n = GetWindowTextW(search, buf.as_mut_ptr(), 128);
                assert_eq!(
                    String::from_utf16_lossy(&buf[..n as usize]),
                    expected,
                    "page={page} mode={mode}"
                );
            }
            command(h, VI);
            HAS_TRAY.set(true);
            command(h, HIDE);
            HAS_TRAY.set(false);
            assert!(panels::TOOLS.get().is_null());
            panels::tips(h);
            assert!(panels::TOOLS.get().is_null());
            ShowWindow(h, SW_SHOWNOACTIVATE);
            assert!(!panels::TOOLS.get().is_null());
            assert!(!read_tip(h, id).is_empty());
            panels::focus(h);
            assert_eq!(GetFocus(), search);
            assert_eq!(GetWindowTextLengthW(search), 5);
            SendMessageW(search, WM_CHAR, 'a' as usize, 1);
            assert_eq!(GetWindowTextLengthW(search), 6);
        }
        DestroyWindow(h);
    }
}

#[test]
fn tray_reclaims_inactive_pages_and_rebuilds_them_on_demand() {
    private_desktop(|| unsafe {
        let sample = "bn=bao nhiêu\r\nbth=bình thường";
        assert!(settings::save_macros(sample));
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        SetWindowTextW(edit, w!("Việt Nam"));
        SendMessageW(edit, EM_SETSEL, 1, 4);
        let hide = || {
            HAS_TRAY.set(true);
            command(h, HIDE);
            HAS_TRAY.set(false);
            SendMessageW(h, WM_TIMER, TRAY_CLEANUP, 0);
        };
        let reopen = || {
            ShowWindow(h, SW_SHOWNOACTIVATE);
            SendMessageW(h, WM_TIMER, TRAY_CLEANUP, 0);
        };
        reopen();
        command(h, GUIDE);
        SetDlgItemTextW(h, panels::HELP_SEARCH, w!("Telex"));
        for _ in 0..3 {
            for page in [GUIDE, KEYS, EXPANSIONS, OPTIONS, HOME] {
                command(h, page);
            }
            assert_eq!(options::checked(h).unwrap(), sample);
            let inactive = [
                panels::TOPIC,
                panels::BIND + 1,
                options::TABLE,
                options::STYLE,
            ];
            assert!(inactive.iter().all(|&id| !GetDlgItem(h, id).is_null()));
            hide();
            assert!(inactive.iter().all(|&id| GetDlgItem(h, id).is_null()));
            assert_eq!(GetWindowTextLengthW(GetDlgItem(h, panels::HELP_SEARCH)), 5);
            assert_eq!(GetDlgItem(h, EDIT), edit);
            assert_eq!(GetWindowTextLengthW(edit), 8);
            assert_eq!(selection(edit), (1, 4));
            reopen();
        }
        command(h, EXPANSIONS);
        let cell = GetDlgItem(h, options::TABLE);
        hide();
        reopen();
        assert_eq!(GetDlgItem(h, options::TABLE), cell);
        SetDlgItemTextW(h, options::SEARCH, w!("bth"));
        command(h, HOME);
        hide();
        assert_eq!(GetDlgItem(h, options::TABLE), cell);
        reopen();
        command(h, EXPANSIONS);
        assert_eq!(options::count(), 1);
        SetDlgItemTextW(h, options::SEARCH, w!(""));
        SetDlgItemTextW(h, options::TABLE + 1, w!(""));
        command(h, OPTIONS);
        assert!(options::pending());
        hide();
        reopen();
        assert!(!GetDlgItem(h, options::STYLE).is_null());
        assert_eq!(GetDlgItem(h, options::TABLE), cell);
        command(h, EXPANSIONS);
        assert!(options::pending());
        assert_eq!(GetWindowTextLengthW(GetDlgItem(h, options::TABLE + 1)), 0);
        DestroyWindow(h);
    });
}

#[test]
fn lazy_table_keeps_tab_order_and_unfinished_rows() {
    unsafe {
        let h = create();
        assert!(GetDlgItem(h, panels::APPEARANCE).is_null());
        command(h, EXPANSIONS);
        assert!(GetDlgItem(h, panels::APPEARANCE).is_null());
        let saved = settings::macros();
        SetDlgItemTextW(h, options::TABLE + 1, w!(""));
        assert!(options::pending());
        SetDlgItemTextW(h, options::SEARCH, w!("nonexistent"));
        command(h, panels::INPUT_HELP);
        let toggle = GetDlgItem(h, assist::ABBR);
        assert_eq!(
            GetNextDlgTabItem(h, toggle, 0),
            GetDlgItem(h, assist::SPELL)
        );
        command(h, EXPANSIONS);
        assert_eq!(
            GetNextDlgTabItem(h, toggle, 0),
            GetDlgItem(h, options::CLEAR_SEARCH)
        );
        command(h, options::CLEAR_SEARCH);
        assert_eq!(GetWindowTextLengthW(GetDlgItem(h, options::TABLE + 1)), 0);
        assert!(options::pending());
        assert_eq!(settings::macros(), saved);
        DestroyWindow(h);
    }
}

#[test]
fn tray_follows_theme_mode_and_explorer_restart() {
    unsafe {
        let h = create();
        TEST_EXPLORER.set(true);
        attach_tray(h);
        let current = || {
            let (action, icon) = TEST_TRAY.take();
            assert_eq!(action, NIM_MODIFY);
            assert!(!icon.is_null());
            assert_eq!(icon, badge::tray_icon());
            assert_ne!(
                icon,
                SendMessageW(h, WM_GETICON, ICON_SMALL as usize, 0) as HICON
            );
            icon
        };
        let initial = TEST_TRAY.get();
        assert_eq!(initial.0, NIM_ADD);
        assert!(!initial.1.is_null());
        command(h, OPTIONS);
        let size = GetSystemMetrics(SM_CXSMICON);
        bitmap(8 * size, 12 * size, "target/tray-colors.bmp", |dc| {
            for index in 1..settings::STYLES.len() {
                choose_preference(h, options::STYLE, index);
                current();
                for night in [false, true] {
                    command(h, if night { options::DARK } else { options::LIGHT });
                    current();
                    let p = view::palette().unwrap();
                    let y = (2 * (index as i32 - 1) + night as i32) * size;
                    let base = if night { 0x202020 } else { 0xf3f3f3 };
                    let row = RECT {
                        left: 0,
                        top: y,
                        right: 8 * size,
                        bottom: y + size,
                    };
                    SetDCBrushColor(dc, base);
                    FillRect(dc, &row, GetStockObject(DC_BRUSH));
                    for mode in [VI, EN] {
                        command(h, mode);
                        let icon = current();
                        let x = if mode == VI { size } else { size * 5 };
                        assert_ne!(
                            DrawIconEx(dc, x, y, icon, size, size, 0, null_mut(), DI_NORMAL),
                            0
                        );
                        let sample = GetPixel(dc, x + size / 2, y + 1);
                        if mode == VI {
                            assert_eq!(sample, p.accent);
                        } else {
                            assert_ne!(sample, p.accent);
                        }
                        assert_eq!(GetPixel(dc, x, y), base);
                        SendMessageW(h, RESTART.get(), 0, 0);
                        assert_eq!(TEST_TRAY.get(), (NIM_ADD, icon));
                    }
                }
            }
        });
        assert!(!VIET.get());
        settings::TEST_WINDOWS_DARK.set(false);
        command(h, options::SYSTEM_THEME);
        let light = current();
        settings::TEST_WINDOWS_DARK.set(true);
        SendMessageW(h, WM_SETTINGCHANGE, 0, 0);
        assert!(view::dark());
        assert_ne!(current(), light);
        assert!(!VIET.get());
        choose_preference(h, options::STYLE, 0);
        current();
        command(h, VI);
        assert!(!current().is_null());
        assert_eq!(options::style_index(), 0);
        DestroyWindow(h);
        assert_eq!(TEST_TRAY.get().0, NIM_DELETE);
        TEST_EXPLORER.set(false);
    }
}

#[test]
fn seasons_and_calendar() {
    unsafe {
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        let lines = [
            [
                "Nắng xuân vừa ghé bên thềm nhà.",
                "Giao thừa, pháo hoa nở trên mái phố.",
            ],
            [
                "Hoa ban trắng dọc con đường lên bản.",
                "Trăng lên, sương phủ tím lưng đèo.",
            ],
            [
                "Cánh buồm đón gió đầu mùa hạ.",
                "Đèn biển dẫn con thuyền về bến.",
            ],
            [
                "Lá vàng rơi trên chiếc ghế ven hồ.",
                "Đèn vừa lên, thu đã đầy lối nhỏ.",
            ],
            [
                "Đèn ông sao theo em qua từng ngõ.",
                "Trăng rằm soi mái ngói quê nhà.",
            ],
            [
                "Tuyết đầu mùa trên những mái nhà.",
                "Đêm an lành, ô cửa sáng bên rừng.",
            ],
        ];
        for (index, pair) in lines.iter().enumerate() {
            command(h, OPTIONS);
            choose_preference(h, options::STYLE, index + 1);
            assert_eq!(options::style_index(), index + 1);
            for (i, draft) in pair.iter().enumerate() {
                command(h, OPTIONS);
                if view::dark() != (i == 1) {
                    command(
                        h,
                        if i == 1 {
                            options::DARK
                        } else {
                            options::LIGHT
                        },
                    );
                }
                render_to(h, Some(&format!("target/season-{index}-{i}-settings.bmp")));
                command(h, HOME);
                for mode in [VI, EN] {
                    command(h, mode);
                    SetWindowTextW(edit, wide(if mode == VI { "" } else { draft }).as_ptr());
                    assert!(view::illustrated());
                    assert!(view::fade::draft_visible());
                    render_to(
                        h,
                        Some(&format!(
                            "target/season-{index}-{i}-{}.bmp",
                            (mode == EN) as usize
                        )),
                    );
                }
            }
        }
        command(h, VI);
        command(h, OPTIONS);
        command(h, options::LIGHT);
        choose_preference(h, options::STYLE, 2);
        render_to(h, Some("target/blossom-settings.bmp"));
        command(h, panels::INPUT);
        render_to(h, Some("target/blossom-input.bmp"));
        command(h, panels::APPEARANCE);
        command(h, options::DARK);
        season::TEST_MONTH.set(7);
        choose_preference(h, options::STYLE, 0);
        assert_eq!(season::effective(assist::FLAGS.get()), settings::AUTUMN);
        render_to(h, Some("target/season-settings.bmp"));
        season::TEST_MONTH.set(12);
        SendMessageW(h, WM_TIMECHANGE, 0, 0);
        render_to(h, Some("target/noel-settings.bmp"));
        let flags = settings::read();
        let before = GetWindowTextLengthW(edit);
        for month in (1..=12).chain([1, 8, 9, 12, 2]) {
            season::TEST_MONTH.set(month);
            SendMessageW(h, WM_TIMECHANGE, 0, 0);
            let expected = settings::STYLES[1 + (month as usize - 1) / 2];
            assert_eq!(season::effective(assist::FLAGS.get()), expected);
            assert!(std::ptr::eq(
                view::palette().unwrap(),
                view::colors(expected, true).unwrap()
            ));
            assert_eq!(settings::read(), flags);
            assert_eq!(GetWindowTextLengthW(edit), before);
        }
        season::TEST_MONTH.set(3);
        SendMessageW(h, WM_TIMER, season::TIMER, 0);
        assert_eq!(season::effective(flags), settings::BLOSSOM);
        assert!(view::illustrated());
        choose_preference(h, options::STYLE, 2);
        season::TEST_MONTH.set(8);
        SendMessageW(h, WM_TIMER, season::TIMER, 0);
        assert_eq!(season::effective(assist::FLAGS.get()), settings::BLOSSOM);
        assert!(view::illustrated());
        DestroyWindow(h);
    }
}
#[test]
fn automatic_season_on_tray_start() {
    unsafe {
        TRAY_ONLY.set(true);
        assist::FLAGS.set(settings::AUTO_SEASON | telex::smart::ENGLISH);
        season::TEST_MONTH.set(12);
        let h = create();
        assert!(GetDlgItem(h, EDIT).is_null());
        assert_eq!(season::effective(assist::FLAGS.get()), settings::NOEL);
        season::TEST_MONTH.set(1);
        SendMessageW(h, WM_POWERBROADCAST, PBT_APMRESUMEAUTOMATIC as usize, 0);
        assert_eq!(season::effective(assist::FLAGS.get()), settings::TET);
        assert!(!VIET.get());
        assert!(GetDlgItem(h, EDIT).is_null());
        DestroyWindow(h);
    }
}

#[test]
fn native_window_rounding() {
    use windows_sys::Win32::Graphics::Dwm::*;
    unsafe {
        let h = create();
        let mut val = 0i32;
        let status = DwmGetWindowAttribute(
            h,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&mut val as *mut i32).cast(),
            size_of::<i32>() as u32,
        );
        eprintln!("Windows DWM corner request status {status} value {val}");
        if status == 0 {
            assert_eq!(val, DWMWCP_DONOTROUND);
        }
        let region = CreateRectRgn(0, 0, 0, 0);
        assert_eq!(GetWindowRgn(h, region), 0);
        DeleteObject(region);
        DestroyWindow(h);
    }
}

pub(super) fn private_desktop(test: impl FnOnce() + Send + 'static) {
    #[link(name = "user32")]
    extern "system" {
        fn CreateDesktopW(
            name: *const u16,
            device: *const u16,
            mode: *const u8,
            flags: u32,
            access: u32,
            sa: *const u8,
        ) -> HANDLE;
        fn SetThreadDesktop(desktop: HANDLE) -> i32;
        fn CloseDesktop(desktop: HANDLE) -> i32;
    }
    unsafe {
        let name = crate::wide(&format!(
            "GoViet-Test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let desktop = CreateDesktopW(name.as_ptr(), null(), null(), 0, 0x1ff, null());
        assert!(!desktop.is_null());
        let handle = desktop as usize;
        let result = std::thread::spawn(move || {
            assert_ne!(SetThreadDesktop(handle as HANDLE), 0);
            test();
        })
        .join();
        CloseDesktop(desktop);
        result.unwrap();
    }
}

#[test]
fn visible_window_rounding() {
    private_desktop(|| unsafe {
        #[link(name = "user32")]
        extern "system" {
            fn PrintWindow(h: HWND, dc: HDC, f: u32) -> i32;
        }
        let h = create();
        ShowWindow(h, SW_SHOWNOACTIVATE);
        let locate = || {
            let mut layer = GetWindow(h, GW_HWNDPREV);
            while !layer.is_null()
                && (GetWindow(layer, GW_OWNER) != h
                    || GetWindowLongW(layer, GWL_EXSTYLE) as u32 & WS_EX_LAYERED == 0)
            {
                layer = GetWindow(layer, GW_HWNDPREV);
            }
            assert!(!layer.is_null());
            let mut client = POINT::default();
            ClientToScreen(h, &mut client);
            let mut win = RECT::default();
            GetWindowRect(h, &mut win);
            assert_eq!(
                WindowFromPoint(POINT {
                    x: client.x + view::px(220),
                    y: win.top + view::px(14)
                }),
                h
            );
            win
        };
        locate();
        SetWindowPos(
            h,
            null_mut(),
            80,
            65,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        locate();
        for (flags, name) in [
            (settings::NOEL | telex::smart::DARK, "night"),
            (settings::NOEL, "day"),
        ] {
            assist::FLAGS.set(flags);
            view::apply_theme(h);
            mode_icons(h);
            SetWindowTextW(GetDlgItem(h, EDIT), w!(""));
            RedrawWindow(
                h,
                null(),
                null_mut(),
                RDW_INVALIDATE | RDW_UPDATENOW | RDW_FRAME | RDW_ALLCHILDREN,
            );
            let win = locate();
            let frame = win;
            let size = SIZE {
                cx: frame.right - frame.left,
                cy: frame.bottom - frame.top,
            };
            let pad = view::px(18);
            let (w, hgt) = (size.cx + 2 * pad, size.cy + 2 * pad);
            bitmap(w, hgt, &format!("target/window-{name}.bmp"), |dc| {
                SetDCBrushColor(dc, if name == "day" { 0x302720 } else { 0xf0efeb });
                FillRect(
                    dc,
                    &RECT {
                        left: 0,
                        top: 0,
                        right: w,
                        bottom: hgt,
                    },
                    GetStockObject(DC_BRUSH),
                );
                let capture = CreateCompatibleDC(dc);
                let surface =
                    CreateCompatibleBitmap(dc, win.right - win.left, win.bottom - win.top);
                let old = SelectObject(capture, surface);
                assert_ne!(PrintWindow(h, capture, 2), 0);
                let region = CreateRectRgn(0, 0, 0, 0);
                assert_eq!(GetWindowRgn(h, region), COMPLEXREGION);
                OffsetRgn(region, pad, pad);
                SelectClipRgn(dc, region);
                BitBlt(dc, pad, pad, size.cx, size.cy, capture, 0, 0, SRCCOPY);
                SelectClipRgn(dc, null_mut());
                DeleteObject(region);
                let paint = rim::Paint {
                    header: None,
                    bg: view::surface(view::BG),
                    banner: Some((view::px(140), view::px(76))),
                };
                rim::render_padded(size, pad, paint, pad, |src, blend| {
                    assert_ne!(GdiAlphaBlend(dc, 0, 0, w, hgt, src, 0, 0, w, hgt, blend), 0);
                });
                SelectObject(capture, old);
                DeleteObject(surface);
                DeleteDC(capture);
            });
        }
        let point = |x, y| ((x & 0xffff) | (y << 16)) as isize;
        let win = locate();
        assert_eq!(
            SendMessageW(
                h,
                WM_NCHITTEST,
                0,
                point(win.left + view::px(120), win.top + view::px(24))
            ),
            HTCAPTION as isize
        );
        let hide = GetDlgItem(h, HIDE);
        assert!(!hide.is_null());
        let center = point(view::px(18), view::px(16));
        let old_tray = HAS_TRAY.replace(false);
        SendMessageW(hide, WM_LBUTTONDOWN, 1, center);
        assert_eq!(IsIconic(h), 0);
        SendMessageW(hide, WM_MOUSEMOVE, 1, point(120, 120));
        SendMessageW(hide, WM_LBUTTONUP, 0, point(120, 120));
        assert_eq!(IsIconic(h), 0);
        SendMessageW(hide, BM_CLICK, 0, 0);
        assert_ne!(IsIconic(h), 0);
        ShowWindow(h, SW_RESTORE);
        locate();
        HAS_TRAY.set(true);
        SendMessageW(h, WM_LBUTTONDOWN, 0, point(view::px(538), view::px(22)));
        assert_ne!(IsWindowVisible(h), 0);
        assert_eq!(IsIconic(h), 0);
        SendMessageW(hide, BM_CLICK, 0, 0);
        assert_eq!(IsWindowVisible(h), 0);
        HAS_TRAY.set(old_tray);
        DestroyWindow(h);
    });
}

#[test]
fn incomplete_exit_can_be_cancelled() {
    unsafe {
        assert!(settings::save_macros("bn=bao nhiêu\r\nbth=bình thường"));
        let h = create();
        command(h, EXPANSIONS);
        SetDlgItemTextW(h, options::TABLE + 1, w!(""));
        options::flush(h);
        assert!(options::pending());
        popup::CANCEL_NEXT.set(true);
        command(h, EXIT);
        assert_ne!(IsWindow(h), 0);
        assert_eq!(panels::PAGE.get(), EXPANSIONS);
        assert!(options::pending());
        command(h, EXIT);
        assert_eq!(IsWindow(h), 0);
        assert_eq!(settings::macros(), "bn=bao nhiêu\r\nbth=bình thường");
    }
}

#[test]
fn repeated_navigation_keeps_selection_saves_edits_and_ends_recording() {
    unsafe {
        assert!(settings::save_macros("bn=bao nhiêu"));
        let h = create();
        let edit = GetDlgItem(h, EDIT);
        SetWindowTextW(edit, w!("Gõ thử tiếng Việt"));
        SendMessageW(edit, EM_SETSEL, 3, 6);
        for id in [HOME, EN, VNI, VI, TELEX, HOME] {
            command(h, id);
            assert_eq!(selection(edit), (3, 6));
        }
        command(h, EXPANSIONS);
        SetDlgItemTextW(h, options::TABLE + 1, w!("bao nhiêu tiền"));
        assert!(options::pending());
        command(h, EXPANSIONS);
        assert!(!options::pending());
        assert_eq!(settings::macros(), "bn=bao nhiêu tiền");
        command(h, KEYS);
        let before = panels::BINDINGS.get();
        command(h, panels::BIND + shortcuts::MODE as i32);
        assert_eq!(panels::RECORD.get(), Some(shortcuts::MODE));
        command(h, KEYS);
        assert!(panels::RECORD.get().is_none());
        assert_eq!(panels::BINDINGS.get(), before);
        command(h, HOME);
        assert_eq!(selection(edit), (3, 6));
        DestroyWindow(h);
    }
}

#[test]
fn mode_changes_leave_the_draft_out_of_the_update_region() {
    unsafe {
        let h = create();
        SetWindowPos(
            h,
            HWND_BOTTOM,
            -16000,
            -16000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let region = CreateRectRgn(0, 0, 0, 0);
        assert!(!region.is_null());
        for id in [HOME, VNI, EN, VI, TELEX] {
            RedrawWindow(h, null(), null_mut(), RDW_UPDATENOW | RDW_ALLCHILDREN);
            command(h, id);
            let kind = GetUpdateRgn(h, region, 0);
            if id == HOME {
                assert_eq!(kind, NULLREGION);
            } else {
                assert!(kind > NULLREGION);
                assert_eq!(
                    RectInRegion(region, &view::area(22, 166, 556, 200)),
                    0,
                    "mode {id}"
                );
            }
        }
        DeleteObject(region);
        DestroyWindow(h);
    }
}

pub(super) fn ui_memory() -> (u64, u32) {
    #[link(name = "kernel32")]
    extern "system" {
        fn K32GetProcessMemoryInfo(h: HANDLE, p: *mut usize, len: u32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetGuiResources(h: HANDLE, flags: u32) -> u32;
    }
    unsafe {
        GdiFlush();
        let h = -1isize as HANDLE;
        // PROCESS_MEMORY_COUNTERS_EX: two DWORDs then nine SIZE_T fields.
        let mut m = [0usize; 11];
        let size = (8 + 9 * size_of::<usize>()) as u32;
        m[0] = size as usize;
        assert_ne!(K32GetProcessMemoryInfo(h, m.as_mut_ptr(), size), 0);
        (
            m[8 / size_of::<usize>() + 8] as u64 / 1024,
            GetGuiResources(h, 0),
        )
    }
}

#[test]
#[ignore = "isolated page switching benchmark"]
fn bench_page_switches() {
    use std::time::Instant;
    unsafe {
        let h = create();
        assist::FLAGS.set(settings::BLOSSOM);
        SetWindowPos(
            h,
            HWND_BOTTOM,
            -16000,
            -16000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let flush = || {
            RedrawWindow(h, null(), null_mut(), RDW_UPDATENOW | RDW_ALLCHILDREN);
            GdiFlush();
        };
        flush();
        let first = ui_memory();
        let sequence = [
            EXPANSIONS,
            KEYS,
            OPTIONS,
            panels::INPUT,
            panels::APPEARANCE,
            GUIDE,
            HOME,
        ];
        let mut times = vec![Vec::with_capacity(30); sequence.len()];
        let mut warm = (0, 0);
        for pass in 0..33 {
            for (i, id) in sequence.into_iter().enumerate() {
                let start = Instant::now();
                command(h, id);
                flush();
                if pass >= 3 {
                    times[i].push(start.elapsed().as_micros());
                }
            }
            if pass == 2 {
                warm = ui_memory();
            }
        }
        let end = ui_memory();
        for (id, mut samples) in sequence.into_iter().zip(times) {
            samples.sort_unstable();
            eprintln!("page {id} median {} us p95 {} us", samples[15], samples[28]);
        }
        eprintln!("private KiB / GDI first {first:?} warm {warm:?} end {end:?}");
        assert!(end.1 <= warm.1 + 2);
        DestroyWindow(h);
    }
}

#[test]
#[ignore = "isolated benchmark for repeat clicks, mode switches and table hover"]
fn bench_ui_actions() {
    use std::time::Instant;
    unsafe {
        assert!(settings::save_macros("bn=bao nhiêu\r\nbth=bình thường\r\ncbi=chuẩn bị\r\ndc=được\r\nđc=địa chỉ\r\nct=công ty\r\nnt=nhắn tin\r\nhn=hôm nay\r\nvd=ví dụ\r\nko=không\r\nkq=kết quả\r\ntp=thành phố"));
        let h = create();
        assist::FLAGS.set(settings::BLOSSOM);
        let show_it = || {
            panels::resume_tips(h);
            SetWindowPos(
                h,
                HWND_BOTTOM,
                -16000,
                -16000,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        };
        let flush = || {
            RedrawWindow(h, null(), null_mut(), RDW_UPDATENOW | RDW_ALLCHILDREN);
            GdiFlush();
        };
        show_it();
        flush();
        let measure = |name: &str, task: &dyn Fn(usize)| {
            let mut samples = Vec::with_capacity(40);
            for i in 0..44 {
                let start = Instant::now();
                task(i);
                flush();
                if i >= 4 {
                    samples.push(start.elapsed().as_micros());
                }
            }
            samples.sort_unstable();
            eprintln!("{name} median {} us p95 {} us", samples[20], samples[37]);
        };
        for id in [HOME, EXPANSIONS, KEYS, OPTIONS, panels::INPUT, GUIDE] {
            command(h, id);
            flush();
            let button = GetDlgItem(h, id);
            measure(&format!("repeat {id}"), &|_| {
                SetFocus(button);
                command(h, id);
            });
            if id == EXPANSIONS {
                measure("rows", &|i| {
                    let row = (i % options::VISIBLE) as i32;
                    let cell = GetDlgItem(h, options::TABLE + row * 2);
                    SendMessageW(cell, WM_MOUSEMOVE, 0, 0x10001);
                    assert!(options::hot(row));
                });
            }
        }
        command(h, HOME);
        flush();
        measure("VI/EN", &|i| command(h, if i % 2 == 0 { EN } else { VI }));
        measure("Telex/VNI", &|i| {
            command(h, if i % 2 == 0 { VNI } else { TELEX })
        });
        let mut hidden = 0;
        for i in 1..=30 {
            HAS_TRAY.set(true);
            command(h, HIDE);
            HAS_TRAY.set(false);
            assert_eq!(IsWindowVisible(h), 0);
            let (kb, gdi) = ui_memory();
            if i == 3 {
                hidden = gdi;
            }
            if i == 30 {
                assert!(gdi <= hidden + 2);
            }
            show_it();
            flush();
            if [1, 10, 20, 30].contains(&i) {
                eprintln!(
                    "cycle {i}: hidden {kb} KiB {gdi} GDI, shown {:?} (KiB, GDI)",
                    ui_memory()
                );
            }
        }
        DestroyWindow(h);
    }
}
