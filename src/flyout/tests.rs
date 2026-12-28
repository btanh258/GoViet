use super::*;
use crate::{assist, settings, tests::bitmap, view};
use std::ptr::null_mut;
use telex::smart;
use windows_sys::core::w;

#[test]
fn themed_tray_preview() {
    unsafe {
        let saved = assist::FLAGS.get();
        let old_mode = crate::VIET.get();
        let mut cases = vec![
            (smart::UI_EN | smart::ENGLISH, "default-menu-en"),
            (smart::DARK, "default-menu"),
        ]
        .into_iter()
        .map(|(f, n)| (f, n.to_string()))
        .collect::<Vec<_>>();
        for (index, &style) in settings::STYLES[1..].iter().enumerate() {
            for (n, mode) in [0, smart::DARK].into_iter().enumerate() {
                for (e, language) in [0, smart::ENGLISH].into_iter().enumerate() {
                    cases.push((
                        style | mode | language,
                        format!("season-{index}-{n}-{e}-menu"),
                    ));
                }
            }
        }
        for (flags, file) in cases {
            assist::FLAGS.set(
                flags | smart::ABBR | smart::JOINED | smart::SPELL | smart::ACCENTS | smart::CAPS,
            );
            crate::VIET.set(flags & smart::ENGLISH == 0);
            let items = crate::tray_items();
            assert_eq!(items[0].0, "Gõ Việt");
            let state = Rows {
                dark: view::dark(),
                palette: view::palette(),
                tray: true,
                header: Cell::new(None),
                layer: Cell::new(None),
                shaped: Cell::new(true),
                selected: None,
                menu: CreatePopupMenu(),
                scale: crate::window_layout::dpi(),
                items: &items,
                font: view::font(15, true),
            };
            let ptr = &state as *const _ as usize;
            let width = view::px(tray_rows::width());
            let height = (1..=items.len() as u32)
                .map(|i| view::px(tray_rows::height(i)))
                .sum();
            bitmap(width, height, &format!("target/{file}.bmp"), |dc| {
                let mut y = 0;
                SelectObject(dc, state.font);
                for (index, (label, key)) in items.iter().enumerate() {
                    assert_eq!(*key != 0, (1..=5).contains(&index));
                    let mut extent = SIZE::default();
                    let text = crate::wide(label);
                    assert_ne!(
                        GetTextExtentPoint32W(
                            dc,
                            text.as_ptr(),
                            text.len() as i32 - 1,
                            &mut extent
                        ),
                        0
                    );
                    assert!(extent.cx <= width - view::px(95), "{label} too wide");
                    let item = index as u32 + 1;
                    let bottom = y + view::px(tray_rows::height(item));
                    let mut row = DRAWITEMSTRUCT {
                        CtlType: ODT_MENU,
                        itemID: item,
                        hwndItem: state.menu,
                        hDC: dc,
                        itemData: ptr,
                        itemState: if (index == 3 && crate::english_ui())
                            || (index == 0 && file.ends_with("-1-menu"))
                        {
                            ODS_SELECTED
                        } else {
                            0
                        },
                        rcItem: RECT {
                            left: 0,
                            top: y,
                            right: width,
                            bottom,
                        },
                        ..Default::default()
                    };
                    assert_eq!(
                        draw(
                            null_mut(),
                            WM_DRAWITEM,
                            0,
                            &mut row as *mut _ as isize,
                            ptr,
                            ptr
                        ),
                        1
                    );
                    if index != 0 || row.itemState & ODS_SELECTED == 0 {
                        assert_eq!(
                            GetPixel(dc, view::px(4), (y + bottom) / 2),
                            view::surface(view::BG),
                            "{file} row {index}"
                        );
                    }
                    if index == 0 && row.itemState & ODS_SELECTED != 0 {
                        // The straight edges and the solid interior of the arc must
                        // share the same tint. The rim owns fractional pixels only.
                        let color = |x, y| GetPixel(dc, view::px(x), view::px(y));
                        let flat = color(22, 5);
                        assert_ne!(flat, CLR_INVALID);
                        for (x, y) in [(6, 6), (14, 2), (2, 14), (15, 5), (16, 5)] {
                            assert_eq!(color(x, y), flat, "{file} at ({x},{y})");
                        }
                    }
                    y = bottom;
                }
            });
            let mut context = Rows {
                tray: false,
                ..state
            };
            assert_eq!(context.background(), view::surface(view::BG));
            context.selected = Some(0);
            assert_eq!(context.background(), view::surface(view::WHITE));
            DeleteObject(state.font);
            DestroyMenu(state.menu);
        }
        assist::FLAGS.set(saved);
        crate::VIET.set(old_mode);
    }
}

thread_local! {pub(super) static LAST_LAYER:Cell<Option<crate::rim::Paint>>=const{Cell::new(None)};}
#[test]
fn native_menu_corners() {
    thread_local! {static OK:Cell<bool>=const{Cell::new(false)};}
    unsafe extern "system" fn inspect(h: HWND, _: u32, id: usize, _: u32) {
        KillTimer(h, id);
        if id == 53 {
            EndMenu();
            return;
        }
        let popup = FindWindowW(w!("#32768"), null());
        if !popup.is_null() {
            if id == 52 {
                LAST_LAYER.set(None);
                PostMessageW(popup, WM_KEYDOWN, 0x28, 1);
                SetTimer(h, 56, 120, Some(inspect));
                return;
            }
            if id == 57 {
                let restored = LAST_LAYER.get().is_some_and(|p| p.header == Some(p.bg));
                OK.set(OK.get() && restored);
                PostMessageW(popup, WM_KEYDOWN, 0x1b, 1);
                return;
            }
            let layer = GetWindow(popup, GW_HWNDPREV);
            let mut outer = RECT::default();
            GetWindowRect(popup, &mut outer);
            let no_overlay = layer.is_null()
                || GetWindow(layer, GW_OWNER) != popup
                || GetWindowLongW(layer, GWL_EXSTYLE) as u32 & WS_EX_LAYERED == 0;
            let hit = WindowFromPoint(POINT {
                x: (outer.left + outer.right) / 2,
                y: outer.top + view::px(4),
            });
            let region = CreateRectRgn(0, 0, 0, 0);
            let mut bounds = RECT::default();
            let shaped = GetWindowRgn(popup, region) == COMPLEXREGION;
            GetRgnBox(region, &mut bounds);
            let RECT {
                left,
                top,
                right,
                bottom,
            } = bounds;
            if shaped && !no_overlay {
                let dc = GetWindowDC(popup);
                let pad = view::px(16);
                let (x, y) = (pad, pad);
                let (w, h) = (
                    outer.right - outer.left + 2 * pad,
                    outer.bottom - outer.top + 2 * pad,
                );
                bitmap(
                    w,
                    h,
                    match id {
                        51 => "target/native-menu.bmp",
                        54 => "target/native-season-list.bmp",
                        55 => "target/native-language-list.bmp",
                        _ => "target/native-menu-light.bmp",
                    },
                    |dest| {
                        SetDCBrushColor(dest, if id == 51 { 0xf2f4f5 } else { 0x24201e });
                        FillRect(
                            dest,
                            &RECT {
                                left: 0,
                                top: 0,
                                right: w,
                                bottom: h,
                            },
                            GetStockObject(DC_BRUSH),
                        );
                        OffsetRgn(region, x, y);
                        SelectClipRgn(dest, region);
                        BitBlt(
                            dest,
                            x,
                            y,
                            outer.right - outer.left,
                            outer.bottom - outer.top,
                            dc,
                            0,
                            0,
                            SRCCOPY,
                        );
                        SelectClipRgn(dest, null_mut());
                        OffsetRgn(region, -x, -y);
                        let (cw, ch) = (right - left, bottom - top);
                        let paint = crate::rim::Paint {
                            header: LAST_LAYER.get().filter(|_| id == 56).and_then(|p| p.header),
                            bg: view::surface(if matches!(id, 54 | 55) {
                                view::WHITE
                            } else {
                                view::BG
                            }),
                            banner: (id < 54 || id == 56)
                                .then(|| (view::px(84), view::px(tray_rows::height(1)))),
                        };
                        crate::rim::render_padded(
                            SIZE { cx: cw, cy: ch },
                            view::px(16),
                            paint,
                            pad,
                            |src, blend| {
                                assert_ne!(
                                    GdiAlphaBlend(
                                        dest,
                                        left,
                                        top,
                                        cw + 2 * pad,
                                        ch + 2 * pad,
                                        src,
                                        0,
                                        0,
                                        cw + 2 * pad,
                                        ch + 2 * pad,
                                        blend
                                    ),
                                    0
                                );
                            },
                        );
                    },
                );
                ReleaseDC(popup, dc);
            }
            OK.set(
                hit == popup
                    && (id != 56
                        || LAST_LAYER.get().is_some_and(|p| {
                            p.bg == view::surface(view::BG)
                                && p.header
                                    == Some(view::blend(
                                        p.bg,
                                        view::palette().unwrap().accent,
                                        0.15,
                                    ))
                        }))
                    && !no_overlay
                    && shaped
                    && right - left
                        >= view::px(if matches!(id, 54 | 55) {
                            172
                        } else {
                            tray_rows::width()
                        })
                    && bottom - top
                        >= view::px(match id {
                            54 => 273,
                            55 => 78,
                            _ => 360,
                        })
                    && PtInRegion(region, left, top) == 0
                    && PtInRegion(region, right - 1, top) == 0
                    && PtInRegion(region, left, bottom - 1) == 0
                    && PtInRegion(region, right - 1, bottom - 1) == 0
                    && PtInRegion(region, (left + right) / 2, top) != 0,
            );
            DeleteObject(region);
            if id == 56 {
                PostMessageW(popup, WM_KEYDOWN, 0x28, 1);
                SetTimer(h, 57, 120, Some(inspect));
            } else if id == 51 || id == 54 {
                for key in [0x28, 0x28, 0x0d] {
                    PostMessageW(popup, WM_KEYDOWN, key, 1);
                }
            } else {
                PostMessageW(popup, WM_KEYDOWN, 0x1b, 1);
            }
            return;
        }
        EndMenu();
    }
    crate::tests::private_desktop(|| unsafe {
        assist::FLAGS.set(
            settings::NOEL
                | smart::DARK
                | smart::ABBR
                | smart::SPELL
                | smart::ACCENTS
                | smart::CAPS
                | smart::JOINED,
        );
        crate::VIET.set(true);
        let h = CreateWindowExW(
            0,
            w!("STATIC"),
            null(),
            WS_POPUP,
            0,
            0,
            50,
            20,
            null_mut(),
            null_mut(),
            null_mut(),
            null(),
        );
        assert!(!h.is_null());
        for (id, expected) in [(51, Some(1)), (52, None), (54, Some(1)), (55, None)] {
            if id == 52 {
                assist::FLAGS.set(
                    settings::NOEL
                        | smart::ABBR
                        | smart::SPELL
                        | smart::ACCENTS
                        | smart::JOINED
                        | smart::CAPS,
                );
            }
            OK.set(false);
            assert_ne!(SetTimer(h, id, 220, Some(inspect)), 0);
            assert_ne!(SetTimer(h, 53, 1500, Some(inspect)), 0);
            let (x, y) = if id == 51 {
                (100, 100)
            } else {
                (
                    GetSystemMetrics(SM_CXSCREEN) - 10,
                    GetSystemMetrics(SM_CYSCREEN) - 10,
                )
            };
            let result = match id {
                54 => {
                    assist::FLAGS.set(settings::BLOSSOM);
                    let items = crate::options::style_names().map(|name| (name, 0));
                    show_native(h, x, y, &items, Some(0), false)
                }
                55 => {
                    assist::FLAGS.set(settings::AUTUMN | smart::DARK);
                    show_native(
                        h,
                        x,
                        y,
                        &[("Tiếng Việt", 0), ("English", 0)],
                        Some(0),
                        false,
                    )
                }
                _ => tray(h, x, y, &crate::tray_items()),
            };
            assert_eq!(result, expected);
            assert_ne!(KillTimer(h, 53), 0);
            assert!(OK.get(), "rounded popup on private desktop");
        }
        DestroyWindow(h);
    });
}
