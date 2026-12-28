use super::*;

fn typing_runtime() -> Runtime {
    let mut rt = Runtime {
        revisit: false,
        focus: Arc::default(),
        owner: 0,
        field: 23,
        generation: 1,
        tx: Arc::new(mpsc::sync_channel(1).0),
        next_probe: std::time::Instant::now(),
        last_key: 0,
        uncertain: false,
        composing: Composition::default(),
        flags: smart::DEFAULTS & !smart::CAPS,
        keys: shortcuts::DEFAULT,
        table: Default::default(),
    };
    rt.generation = rt.focus.invalidate();
    rt.focus.continuity.enable(true, rt.generation);
    assert!(rt.focus.approve(42, rt.generation));
    rt
}

#[test]
#[ignore = "release microbenchmark without OS input or UIA calls"]
fn bench_hosted_composition() {
    use std::{hint::black_box, time::Instant};
    let mut rt = typing_runtime();
    let keys = "Tooi ddang gox Tieengs Vieetj cho banj chaof buooir sangs ";
    let mut samples = Vec::with_capacity(15000);
    for _ in 0..15000 {
        rt.composing = Composition::default();
        let now = Instant::now();
        for ch in keys.chars() {
            rt.last_key = black_box(1000);
            let last = rt.focus.input_sequence.fetch_add(1, SeqCst);
            assert!(rt.focus.host_approved(black_box(42)));
            assert!(!rt.enter_field(23, 1, false, last, rt.last_key));
            black_box(rt.compose_with(black_box(ch), |_, _, prefix| !black_box(prefix).is_empty()));
        }
        samples.push(now.elapsed().as_nanos() / keys.len() as u128);
    }
    samples.sort_unstable();
    println!(
        "{} keys | median {} ns/key | p95 {} ns/key",
        samples.len() * keys.len(),
        samples[7500],
        samples[14250]
    );
}

#[test]
fn desktop_is_not_a_text_field() {
    for class in [
        "Progman",
        "WorkerW",
        "SHELLDLL_DefView",
        "SysListView32",
        "Shell_TrayWnd",
    ] {
        assert!(shell_surface(&class.encode_utf16().collect::<Vec<_>>()));
    }
    for class in ["Edit", "RichEditD2DPT", "Chrome_RenderWidgetHostHWND"] {
        assert!(!shell_surface(&class.encode_utf16().collect::<Vec<_>>()));
    }
}

#[test]
fn suggestion_focus_never_reuses_rejected_fields() {
    let focus = Focus::default();
    let first = focus.invalidate();
    assert!(focus.approve(42, first));
    assert!(focus.host_approved(42));
    let next = focus.invalidate();
    focus.checked(next);
    assert!(!focus.host_approved(42));
    assert!(!focus.approve(42, first));
    assert!(focus.approve(77, next));
    assert!(focus.host_approved(77));
    assert!(!focus.host_approved(42));
}

#[test]
fn editing_after_a_space_and_repeated_tones() {
    for extra in [0, smart::JOINED] {
        for (flags, keys, expected) in [
            (0, "tiengse", "tiếng"),
            (0, "goc \u{8}\u{8}x", "gõ"),
            (0, "goxc \u{8}os", "gốc"),
            (0, "goxc\u{8}", "gõ"),
            (0, "anhss\u{8}", "ánh"),
            (0, "day \u{8}da", "đây"),
            (0, "ddaay\u{8}\u{8}", "day"),
            (0, "backspace", "backspace"),
            (0, "treen", "trên"),
            (smart::VNI, "go4c \u{8}61", "gốc"),
            (smart::VNI, "goc \u{8}\u{8}4", "gõ"),
            (smart::VNI, "day \u{8}96", "đây"),
            (smart::VNI, "anh11\u{8}", "ánh"),
        ] {
            let mut state = Composition::default();
            let mut host = String::new();
            for ch in keys.chars() {
                if let Some(patch) =
                    state.input(ch, flags | extra | (smart::DEFAULTS & !smart::CAPS), "")
                {
                    for _ in 0..patch.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&patch.add);
                } else if ch == '\u{8}' {
                    host.pop();
                } else {
                    host.push(ch);
                }
                assert_eq!(state.context, host, "{keys:?} {flags} {extra}");
            }
            assert_eq!(host, expected, "{keys:?} {flags} {extra}");
        }
    }
}

// Use the real Windows label editor, without touching the desktop or
// sending any input to the foreground application.
unsafe fn window(parent: HWND, class: *const u16, style: u32) -> HWND {
    let h = CreateWindowExW(
        0,
        class,
        w!(""),
        style,
        0,
        0,
        480,
        90,
        parent,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    assert!(!h.is_null());
    h
}
unsafe fn input(edit: HWND, keys: &str, flags: u32) -> String {
    type_into(edit, keys, flags, &mut Composition::default())
}
unsafe fn type_into(edit: HWND, keys: &str, flags: u32, state: &mut Composition) -> String {
    for ch in keys.chars() {
        assert!(!host_command(edit, ch as u32, &state.word));
        if let Some(p) = state.input(ch, flags, "") {
            for event in strokes(&p, false) {
                let k = event.Anonymous.ki;
                if k.dwFlags & KEYEVENTF_KEYUP == 0 {
                    let unit = if k.wVk == VK_BACK { 8 } else { k.wScan };
                    SendMessageW(edit, WM_CHAR, unit as usize, 0);
                }
            }
        } else {
            SendMessageW(edit, WM_CHAR, ch as usize, 0);
        }
    }
    let mut text = [0; 128];
    let n = GetWindowTextW(edit, text.as_mut_ptr(), 128);
    String::from_utf16_lossy(&text[..n as usize])
}

#[test]
fn rename_keeps_extension_restores_raw_then_cancels() {
    unsafe {
        InitCommonControls();
        let root = window(null_mut(), w!("STATIC"), WS_POPUP);
        let list = window(
            root,
            WC_LISTVIEWW,
            WS_CHILD | WS_VISIBLE | LVS_EDITLABELS | LVS_REPORT,
        );
        let mut name = wide("Ảnh AI Local.7z");
        let mut item = LVITEMW {
            mask: LVIF_TEXT,
            pszText: name.as_mut_ptr(),
            ..Default::default()
        };
        assert_eq!(
            SendMessageW(list, LVM_INSERTITEMW, 0, &item as *const _ as isize),
            0
        );
        for (keys, mode, visible, restored) in [
            ("Anhs x\u{8}Vieetj", 0, "Ánh Việt.7z", Some("Ánh Vieetj.7z")),
            (
                "Anh1 x\u{8}Vie65t",
                smart::VNI,
                "Ánh Việt.7z",
                Some("Ánh Vie65t.7z"),
            ),
            ("exxe", 0, "exe.7z", Some("exxe.7z")),
            ("EXXE", smart::JOINED, "EXE.7z", Some("EXXE.7z")),
            ("abc", 0, "abc.7z", None),
            ("", 0, "Ảnh AI Local.7z", None),
        ] {
            SetFocus(list);
            let edit = SendMessageW(list, LVM_EDITLABELW, 0, 0) as HWND;
            assert!(!edit.is_null());
            SendMessageW(edit, EM_SETSEL, 0, 12);
            let mut state = Composition::default();
            assert_eq!(type_into(edit, keys, mode, &mut state), visible);
            assert!(host_command(edit, 13, &state.word));
            if let Some(raw) = restored {
                assert!(!host_command(edit, 27, &state.word));
                assert_eq!(type_into(edit, "\u{1b}", mode, &mut state), raw);
                assert_eq!(SendMessageW(list, LVM_GETEDITCONTROL, 0, 0) as HWND, edit);
            }
            assert!(host_command(edit, 27, &state.word));
            SendMessageW(edit, WM_KEYDOWN, VK_ESCAPE as usize, 0);
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            assert_eq!(SendMessageW(list, LVM_GETEDITCONTROL, 0, 0), 0);
            let mut buf = [0; 64];
            item.pszText = buf.as_mut_ptr();
            item.cchTextMax = 64;
            let n = SendMessageW(list, LVM_GETITEMTEXTW, 0, &mut item as *mut _ as isize);
            assert_eq!(
                String::from_utf16_lossy(&buf[..n as usize]),
                "Ảnh AI Local.7z"
            );
        }
        DestroyWindow(root);
    }
}

#[test]
fn everything_edit_keeps_spaces_and_deletes_selection() {
    unsafe {
        let class = WNDCLASSW {
            lpszClassName: w!("EVERYTHING_TOOLBAR"),
            lpfnWndProc: Some(DefWindowProcW),
            hInstance: GetModuleHandleW(null()),
            ..Default::default()
        };
        assert_ne!(RegisterClassW(&class), 0);
        let root = window(null_mut(), class.lpszClassName, WS_POPUP);
        let edit = window(root, w!("Edit"), WS_CHILD | ES_AUTOHSCROLL as u32);
        assert!(!host_command(edit, 27, &Word::default()));
        SetWindowLongW(edit, GWL_ID, 10007);
        assert!(host_command(edit, 27, &Word::default()));
        assert!(host_command(edit, 13, &Word::default()));
        for (keys, mode) in [("Gox Vieetj  \u{8}", 0), ("Go4 Vie65t  \u{8}", smart::VNI)] {
            assert_eq!(input(edit, keys, mode), "Gõ Việt ");
            SendMessageW(edit, EM_SETSEL, 0, -1);
            assert_eq!(input(edit, "\u{8}", mode), "");
        }
        DestroyWindow(root);
        UnregisterClassW(class.lpszClassName, class.hInstance);
    }
}

fn feed(rt: &mut Runtime, host: &mut String, keys: &str) {
    for ch in keys.chars() {
        rt.last_key = unsafe { GetTickCount64() };
        let seq = rt.focus.input_sequence.fetch_add(1, SeqCst);
        let generation = rt.focus.generation.load(SeqCst);
        rt.enter_field(23, generation, false, seq, rt.last_key);
        if let Some(p) = rt.composing.input_indexed(ch, rt.flags, &rt.table) {
            for _ in 0..p.remove {
                host.pop().expect("replacement reached outside this editor");
            }
            host.push_str(&p.add);
        } else {
            host.push(ch);
        }
    }
}

fn notify(rt: &Runtime, matches: impl FnOnce(&str) -> bool) {
    let next = rt.focus.invalidate();
    rt.save_syllable(next, unsafe { GetTickCount64() });
    rt.focus.continuity.enable(true, next);
    assert!(rt.focus.approve(42, next));
    rt.focus
        .continuity
        .verify(&rt.focus, next - 1, next, matches);
}

#[test]
fn repeated_notifications_keep_only_the_verified_word() {
    for (flags, keys, expected) in [
        (0, "tiengse", "tiếng"),
        (0, "tieengs", "tiếng"),
        (0, "ddang", "đang"),
        (0, "exxe", "exe"),
        (smart::VNI, "tieng61", "tiếng"),
        (smart::VNI, "go4", "gõ"),
    ] {
        for extra in [0, smart::JOINED] {
            for split in 1..keys.len() {
                let mut rt = typing_runtime();
                rt.flags |= flags | extra;
                let mut host = String::new();
                feed(&mut rt, &mut host, "abc ");
                feed(&mut rt, &mut host, &keys[..split]);
                for _ in 0..3 {
                    notify(&rt, |word| host.ends_with(word));
                }
                feed(&mut rt, &mut host, &keys[split..]);
                assert_eq!(host, format!("abc {expected}"), "{keys}/{split}");
                assert_eq!(rt.composing.context, expected);
            }
        }
    }
}

#[test]
fn new_field_never_inherits_a_partial_syllable() {
    for flags in [0, smart::JOINED, smart::VNI, smart::VNI | smart::JOINED] {
        let vni = flags & smart::VNI != 0;
        for case in 0..10 {
            let mut rt = typing_runtime();
            rt.flags |= flags;
            let mut first = String::new();
            feed(
                &mut rt,
                &mut first,
                if vni {
                    "d9ang d9i cho7i o73 tru7o7"
                } else {
                    "ddang ddi chowi owr truwow"
                },
            );
            assert_eq!(first, "đang đi chơi ở trươ");
            match case {
                0 => notify(&rt, |_| false), // different element in the same HWND
                1 => {
                    notify(&rt, |_| true);
                    rt.field = 24;
                } // different HWND
                2 => {
                    notify(&rt, |_| true);
                    rt.recheck();
                } // Tab or click
                3 => {
                    rt.last_key = rt.last_key.saturating_sub(3000);
                    notify(&rt, |_| panic!("expired"));
                }
                4 => {
                    notify(&rt, |_| true);
                    rt.focus.input_sequence.fetch_add(1, SeqCst);
                }
                5 => {
                    notify(&rt, |_| true);
                    rt.focus.invalidate();
                } // late callback
                6 => {
                    notify(&rt, |_| {
                        rt.focus.invalidate();
                        true
                    });
                }
                7 => {
                    notify(&rt, |_| false);
                    notify(&rt, |_| true);
                } // switch away and back
                8 => {
                    rt.focus.invalidate();
                } // missing proof
                _ => {
                    notify(&rt, |_| true);
                    rt.reset();
                } // navigation
            }
            let mut second = String::new();
            feed(
                &mut rt,
                &mut second,
                if vni {
                    "Ta cung2 nhau"
                } else {
                    "Ta cungf nhau"
                },
            );
            assert_eq!(second, "Ta cùng nhau", "{flags}/{case}");
            assert_eq!(rt.composing.context, second);
            assert!(rt.composing.undo.is_none());
        }
    }
}

#[test]
fn old_approval_or_late_proof_cannot_authorize_a_new_field() {
    let mut rt = typing_runtime();
    let mut first = String::new();
    feed(&mut rt, &mut first, "tieng");
    let next = rt.focus.invalidate();
    rt.focus.approved.store(42, SeqCst);
    assert!(!rt.focus.host_approved(42));
    rt.save_syllable(next, rt.last_key);
    rt.focus.continuity.enable(true, next);
    assert!(rt.focus.approve(42, next));
    let focus = rt.focus.clone();
    let mut second = String::new();
    focus.continuity.verify(&focus, next - 1, next, |_| {
        feed(&mut rt, &mut second, "T");
        true
    });
    feed(&mut rt, &mut second, "a cungf nhau");
    assert_eq!(second, "Ta cùng nhau");
    assert_eq!(rt.composing.context, second);
}

#[test]
fn coalesced_focus_events_and_expired_proofs() {
    let mut rt = typing_runtime();
    for _ in 0..1000 {
        rt.reset();
        let mut host = String::new();
        feed(&mut rt, &mut host, "tieng");
        let old = rt.generation;
        let first = rt.focus.invalidate();
        let current = rt.focus.invalidate();
        rt.save_syllable(first, rt.last_key);
        rt.focus.continuity.enable(true, current);
        rt.focus
            .continuity
            .verify(&rt.focus, old, current, |word| word == host);
        feed(&mut rt, &mut host, "se");
        assert_eq!(host, "tiếng");
        notify(&rt, |_| true);
        assert!(rt.enter_field(
            23,
            rt.focus.generation.load(SeqCst),
            false,
            rt.focus.input_sequence.load(SeqCst),
            rt.last_key + 3000
        ));
        assert!(rt.composing.context.is_empty());
    }
}

#[test]
#[ignore = "release timing with a private Win32 EDIT and actual replacements"]
fn bench_edit_guard() {
    use std::time::Instant;
    crate::tests::private_desktop(|| unsafe {
        let h = CreateWindowExW(
            0,
            w!("EDIT"),
            w!(""),
            WS_POPUP | ES_AUTOHSCROLL as u32,
            0,
            0,
            800,
            40,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let mut rt = typing_runtime();
        rt.field = h as usize;
        let keys = "Tooi ddang gox Tieengs Vieetj";
        let mut samples = Vec::new();
        for _ in 0..1200 {
            rt.composing = Composition::default();
            SetWindowTextW(h, w!(""));
            let t = Instant::now();
            for ch in keys.chars() {
                if let Some(patch) = rt.compose(h, 1, false, ch) {
                    for _ in 0..patch.remove {
                        SendMessageW(h, WM_CHAR, 8, 0);
                    }
                    for u in patch.add.encode_utf16() {
                        SendMessageW(h, WM_CHAR, u as usize, 0);
                    }
                } else {
                    SendMessageW(h, WM_CHAR, ch as usize, 0);
                }
            }
            samples.push(t.elapsed().as_nanos() / keys.len() as u128);
            let mut text = [0u16; 64];
            let n = GetWindowTextW(h, text.as_mut_ptr(), 64);
            assert_eq!(
                String::from_utf16_lossy(&text[..n as usize]),
                "Tôi đang gõ Tiếng Việt"
            );
        }
        samples.sort_unstable();
        println!(
            "{} EDIT keys | median {} ns/key | p95 {} ns/key",
            keys.len() * samples.len(),
            samples[600],
            samples[1140]
        );
        DestroyWindow(h);
    });
}

#[test]
fn silent_switch_at_any_point_cannot_replay_text_on_t() {
    // The newly focused editor is empty. The host hasn't announced the
    // switch yet, so neither the cached HWND nor its generation has changed.
    for (mode, keys) in [
        (0, "Tooi ddang gox thuwr ddaay xem cos maats c"),
        (smart::VNI, "To6i d9ang go4 thu73 d9a6y xem co1 ma6t1 c"),
    ] {
        for extra in [0, smart::JOINED, smart::CAPS, smart::CAPS | smart::JOINED] {
            let mut rt = typing_runtime();
            rt.flags = mode | extra | smart::SPELL | smart::ACCENTS;
            for end in 0..=keys.len() {
                for start in 0..=end {
                    for ch in ['t', 'T'] {
                        rt.composing = Composition::default();
                        for key in keys[start..end].chars() {
                            rt.composing.input_indexed(key, rt.flags, &rt.table);
                        }
                        let mut host = String::new();
                        for key in [ch, 'a'] {
                            if let Some(p) =
                                rt.compose_with(key, |_, _, expected| host.ends_with(expected))
                            {
                                for _ in 0..p.remove {
                                    assert!(
                                        host.pop().is_some(),
                                        "{start}..{end} {mode} {extra} {p:?}"
                                    );
                                }
                                host.push_str(&p.add);
                            } else {
                                host.push(key);
                            }
                        }
                        assert!(
                            host.eq_ignore_ascii_case("ta"),
                            "{host:?} {start}..{end} {mode} {extra}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn replacements_require_their_source_even_without_backspace() {
    for (keys, ch, flags) in [
        ("hoas", 't', 0),
        ("hoas", 'T', 0),
        ("ddaT", 'a', 0),
        ("hoas", 't', smart::JOINED),
        ("hoa1", 't', smart::VNI),
        ("ddang", '\u{1b}', 0),
        ("go4", '\u{8}', smart::VNI),
        ("bn", ' ', smart::ABBR),
        ("bn", '\r', smart::ABBR),
        ("bn", '.', smart::ABBR),
        ("bn ", '\u{8}', smart::ABBR),
    ] {
        let mut rt = typing_runtime();
        rt.flags = flags;
        rt.table = typing::ExpansionTable::new("bn=bn là bao nhiêu".into());
        let mut visible = String::new();
        feed(&mut rt, &mut visible, keys);
        let mut checks = 0;
        let patch = rt.compose_with(ch, |_, _, expected| {
            checks += 1;
            assert!(
                !expected.is_empty() && visible.ends_with(expected),
                "{visible} {expected}"
            );
            false
        });
        assert_eq!(checks, 1, "{keys} {ch:?}");
        assert!(patch.is_none(), "{keys} {patch:?}");
        assert!(rt.composing.undo.is_none());
        assert!(rt.composing.context.chars().count() <= 1);
    }
}

#[test]
fn one_letter_mark_after_focus_hint_or_pause_requires_confirmation() {
    for (before, key, flags) in [
        ("a", 'a', 0),
        ("d", 'd', 0),
        ("a", 's', 0),
        ("o", '6', smart::VNI),
    ] {
        for ok in [false, true] {
            let mut rt = typing_runtime();
            rt.flags = flags;
            feed(&mut rt, &mut String::new(), before);
            rt.uncertain = true;
            let mut checks = 0;
            let patch = rt.compose_with(key, |_, _, expected| {
                checks += 1;
                assert_eq!(expected, before);
                ok
            });
            assert_eq!(checks, 1);
            assert_eq!(patch.is_some(), ok);
            if !ok {
                assert!(rt.composing.context.chars().count() <= 1);
            }
        }
    }
}

fn apply_host_key(host: &mut String, ch: char, patch: Option<Patch>) {
    if let Some(p) = patch {
        for _ in 0..p.remove {
            host.pop().expect("edit crossed the start of the new field");
        }
        host.push_str(&p.add);
    } else {
        host.push(ch);
    }
}

#[test]
fn ordinary_tone_keys_do_not_depend_on_a_slow_provider() {
    for (flags, keys, expected) in [
        (
            0,
            "Tooi ddang gox thuwr ddaay taij sao laij maats chuwx daaus",
            "Tôi đang gõ thử đây tại sao lại mất chữ dấu",
        ),
        (
            0,
            "taij laij tiengse tieengs Vieetj daaus",
            "tại lại tiếng tiếng Việt dấu",
        ),
        (
            smart::VNI,
            "tai5 lai5 tieng61 Vie6t5 dau61",
            "tại lại tiếng Việt dấu",
        ),
    ] {
        for extra in [0, smart::JOINED] {
            let mut rt = typing_runtime();
            rt.flags |= flags | extra;
            let mut host = String::new();
            let mut paused = true;
            for ch in keys.chars() {
                // Typing can restart after a pause before any new word.
                rt.uncertain |= paused;
                let patch = rt.compose_with(ch, |_, _, text| {
                    panic!("unexpected provider call for {text} + {ch}")
                });
                apply_host_key(&mut host, ch, patch);
                paused = ch == ' ';
            }
            assert_eq!(host, expected);
        }
    }
}

#[test]
fn old_editor_still_reporting_dau_cannot_leak_into_ta() {
    for (flags, keys, continuation) in [
        (0, "daaus", "a ddi cungf nhau"),
        (smart::VNI, "dau61", "a d9i cung2 nhau"),
    ] {
        for extra in [0, smart::JOINED] {
            for first in ['t', 'T'] {
                for hint in [false, true] {
                    for stale in [false, true] {
                        let mut rt = typing_runtime();
                        rt.flags |= flags | extra;
                        let mut old = String::new();
                        feed(&mut rt, &mut old, keys);
                        assert_eq!(old, "dấu");
                        let mut new = String::new();
                        if hint {
                            rt.begin_after_focus_hint(first);
                        }
                        let patch =
                            rt.compose_with(first, |_, _, _| panic!("must not rewrite dấu"));
                        assert!(patch.is_none());
                        apply_host_key(&mut new, first, patch);
                        assert_eq!(new, first.to_string());
                        for (i, ch) in continuation.chars().enumerate() {
                            let patch = rt.compose_with(ch, |_, _, expected| {
                                // A delayed UIA snapshot can still show the old editor.
                                if stale && i == 0 {
                                    old.ends_with(expected)
                                } else {
                                    new.ends_with(expected)
                                }
                            });
                            apply_host_key(&mut new, ch, patch);
                        }
                        assert_eq!(new, format!("{first}a đi cùng nhau"));
                    }
                }
            }
        }
    }
}

#[test]
fn focus_hint_beats_a_stale_positive_when_windows_reuses_the_handle() {
    for keys in ["hoas", "loes", "ddang", "tiengse", "dda", "daaus"] {
        let mut rt = typing_runtime();
        let mut old = String::new();
        feed(&mut rt, &mut old, keys);
        rt.uncertain = true;
        rt.begin_after_focus_hint('t');
        let mut host = String::new();
        for ch in "ta".chars() {
            let patch = rt.compose_with(ch, |_, _, _| true);
            apply_host_key(&mut host, ch, patch);
        }
        assert_eq!(host, "ta", "{old}");
        assert_eq!(rt.composing.context, "ta");
    }
}
