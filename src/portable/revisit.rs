//! Resolve a single edit at the user's caret on the existing UIA worker.
//! Read at most a bounded neighborhood or line. No clipboard or document history.
use super::*;
use std::time::{Duration, Instant};

pub(super) struct Request {
    field: usize,
    generation: usize,
    expires: Instant,
    query: Query,
}

enum Query {
    Edit(char, u32, mpsc::SyncSender<Option<Change>>),
    TooShort(usize, mpsc::SyncSender<bool>),
}

struct Change {
    // Cursor motion to the end of the changed slice, then back to the
    // original logical position. Each Vietnamese letter is one UTF-16 unit.
    forward: i32,
    remove: usize,
    insert: String,
    back: i32,
    restored: Option<String>,
    resumed: Option<Box<Word>>,
}

fn revise(left: &[u16], right: &[u16], key: char, flags: u32) -> Option<Change> {
    let Some(edit) = telex::revise_mode(left, right, key, flags & smart::VNI != 0) else {
        // A vowel can extend a marked syllable after a click (trỉ + een).
        // Retain only that syllable for the following keys.
        if !Word::can_extend(key)
            || right
                .first()
                .and_then(|&c| char::from_u32(c.into()))
                .is_some_and(char::is_alphabetic)
        {
            return None;
        }
        let mut word = Word::resume(&String::from_utf16_lossy(left), key)?;
        let before = word.text.clone();
        word.press_configured(key, flags);
        let patch = Patch::difference(&before, &word.text);
        return Some(Change {
            forward: 0,
            remove: patch.remove,
            insert: patch.add,
            back: 0,
            restored: None,
            resumed: Some(Box::new(word)),
        });
    };
    let mut old = left[left.len() - edit.left..].to_vec();
    old.extend_from_slice(&right[..edit.right]);
    let new: Vec<_> = edit.replacement.encode_utf16().collect();
    let first = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let tail = old[first..]
        .iter()
        .rev()
        .zip(new[first..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let motion = edit.right as i32 - tail as i32;
    Some(Change {
        forward: motion,
        remove: old.len() - first - tail,
        insert: String::from_utf16(&new[first..new.len() - tail]).ok()?,
        back: -motion,
        restored: None,
        resumed: None,
    })
}

fn selected(s: &str, key: char, flags: u32) -> Option<Change> {
    if key != '\u{1b}'
        || flags & smart::SELECT_ESC == 0
        || s.is_empty()
        || s.encode_utf16().count() > telex::LIMIT
    {
        return None;
    }
    let insert = typing::original(s, flags & smart::VNI != 0)?;
    Some(Change {
        forward: 0,
        remove: 0,
        insert,
        back: 0,
        restored: Some(s.into()),
        resumed: None,
    })
}

unsafe fn read_range(field: &IUIAutomationElement, key: char, flags: u32) -> Option<Change> {
    let text: IUIAutomationTextPattern = field.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
    let set = text.GetSelection().ok()?;
    if set.Length().ok()? != 1 {
        return None;
    }
    let caret = set.GetElement(0).ok()?;
    let start = TextPatternRangeEndpoint_Start;
    let end = TextPatternRangeEndpoint_End;
    let bound = telex::LIMIT as i32;
    let empty = caret.CompareEndpoints(start, &caret, end).ok()? == 0;
    let result = if !empty {
        if key != '\u{1b}' || flags & smart::SELECT_ESC == 0 {
            return None;
        }
        let s = caret.GetText(bound + 1).ok()?;
        selected(&String::from_utf16(&s).ok()?, key, flags)?
    } else {
        if key == '\u{1b}' {
            return None;
        }
        let before = caret.Clone().ok()?;
        let after = caret.Clone().ok()?;
        before
            .MoveEndpointByUnit(start, TextUnit_Character, -bound)
            .ok()?;
        after
            .MoveEndpointByUnit(end, TextUnit_Character, bound)
            .ok()?;
        let left = before.GetText(2 * bound + 1).ok()?;
        let right = after.GetText(2 * bound + 1).ok()?;
        if left.len() > 2 * telex::LIMIT || right.len() > 2 * telex::LIMIT {
            return None;
        }
        revise(&left, &right, key, flags)?
    };
    // The user or the host may have moved the caret while UIA was busy.
    let current = text.GetSelection().ok()?;
    if current.Length().ok()? != 1 || !current.GetElement(0).ok()?.Compare(&caret).ok()?.as_bool() {
        return None;
    }
    Some(result)
}

// Classic Win32 EDIT controls often expose only ValuePattern. Never
// request its Value: query one bounded line for a deliberate edit instead.
unsafe fn classic_edit(h: HWND) -> bool {
    let mut class = [0u16; 12];
    let n = GetClassNameW(h, class.as_mut_ptr(), 12);
    n == 4 && native(&class[..4])
}
unsafe fn message(h: HWND, msg: u32, w: usize, l: isize) -> Option<usize> {
    let mut result = 0;
    (SendMessageTimeoutW(h, msg, w, l, SMTO_ABORTIFHUNG | SMTO_BLOCK, 6, &mut result) != 0)
        .then_some(result)
}
unsafe fn read_line(h: HWND, key: char, flags: u32) -> Option<Change> {
    if !classic_edit(h)
        || GetWindowLongW(h, GWL_STYLE) & (ES_PASSWORD | ES_READONLY) != 0
        || message(h, EM_GETPASSWORDCHAR, 0, 0)? != 0
    {
        return None;
    }
    let packed = message(h, EM_GETSEL, 0, 0)? as u32;
    if packed == u32::MAX {
        return None;
    }
    let start = (packed & 0xffff) as usize;
    let end = (packed >> 16) as usize;
    if end < start || end - start > telex::LIMIT || (start != end && key != '\u{1b}') {
        return None;
    }
    let line = message(h, EM_LINEFROMCHAR, start, 0)?;
    let offset = message(h, EM_LINEINDEX, line, 0)?;
    let (a, b) = (start.checked_sub(offset)?, end.checked_sub(offset)?);
    let mut buf = [0u16; 512];
    let bound = b.checked_add(telex::LIMIT)?.min(buf.len());
    if b >= bound {
        return None;
    }
    buf[0] = bound as u16;
    let n = message(h, EM_GETLINE, line, buf.as_mut_ptr() as isize)?;
    if n < b || n > bound || message(h, EM_GETSEL, 0, 0)? as u32 != packed {
        return None;
    }
    if a != b {
        selected(&String::from_utf16(&buf[a..b]).ok()?, key, flags)
    } else {
        revise(
            &buf[a.saturating_sub(telex::LIMIT)..a],
            &buf[b..n],
            key,
            flags,
        )
    }
}

unsafe fn focused(api: &IUIAutomation, request: &Request) -> Option<IUIAutomationElement> {
    let mut pid = 0;
    let field = request.field as HWND;
    if GetWindowThreadProcessId(field, &mut pid) == 0 || pid == 0 || pid == GetCurrentProcessId() {
        return None;
    }
    let e = api.GetFocusedElement().ok()?;
    if e.CurrentProcessId().ok()? as u32 != pid
        || e.CurrentIsPassword().ok()?.as_bool()
        || !e.CurrentIsEnabled().ok()?.as_bool()
        || !e.CurrentHasKeyboardFocus().ok()?.as_bool()
    {
        return None;
    }
    let kind = e.CurrentControlType().ok()?;
    let writable = e
        .GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
        .and_then(|v| v.CurrentIsReadOnly())
        .ok()
        .map(|v| !v.as_bool());
    if writable == Some(false)
        || !(editable(kind, || writable == Some(true)) || kind == UIA_ImageControlTypeId)
    {
        return None;
    }
    if e.CurrentClassName()
        .is_ok_and(|name| name == "OmniboxViewViews")
    {
        return None;
    }
    Some(e)
}

// Ask how far the caret can move, never for the host's text. A provider
// which doesn't implement range motion cannot prove a stale composition.
unsafe fn too_short(e: &IUIAutomationElement, count: usize) -> Option<bool> {
    let text: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
    let selection = text.GetSelection().ok()?;
    if selection.Length().ok()? != 1 {
        return None;
    }
    let range = selection.GetElement(0).ok()?;
    let start = TextPatternRangeEndpoint_Start;
    if range
        .CompareEndpoints(start, &range, TextPatternRangeEndpoint_End)
        .ok()?
        != 0
    {
        return None;
    }
    let moved = range
        .MoveEndpointByUnit(start, TextUnit_Character, -(count as i32))
        .ok()?;
    Some(
        moved.unsigned_abs() < count as u32
            && range
                .CompareEndpoints(start, &text.DocumentRange().ok()?, start)
                .ok()?
                == 0,
    )
}

pub(super) unsafe fn service(focus: &Focus, api: &IUIAutomation) {
    let Some(req) = focus.pending.lock().ok().and_then(|mut v| v.take()) else {
        return;
    };
    let valid = || req.expires > Instant::now() && focus.generation.load(SeqCst) == req.generation;
    if !valid() {
        return;
    }
    let Some(e) = focused(api, &req) else {
        return;
    };
    let current = || {
        valid()
            && api
                .GetFocusedElement()
                .and_then(|now| api.CompareElements(&e, &now))
                .is_ok_and(|same| same.as_bool())
            && valid()
    };
    match &req.query {
        Query::Edit(key, flags, reply) => {
            let field = req.field as HWND;
            let result = if classic_edit(field)
                && e.CurrentNativeWindowHandle().is_ok_and(|w| w.0 == field)
            {
                read_line(field, *key, *flags)
            } else {
                read_range(&e, *key, *flags)
            };
            let _ = reply.try_send(result.filter(|_| current()));
        }
        Query::TooShort(count, reply) => {
            let _ = reply.try_send(too_short(&e, *count) == Some(true) && current());
        }
    }
}

unsafe fn native_too_short(field: HWND, count: usize) -> bool {
    message(field, EM_GETSEL, 0, 0).is_some_and(|offsets| {
        let packed = offsets as u32;
        packed != u32::MAX && packed >> 16 == packed & 65535 && (packed & 65535) < count as u32
    })
}
pub(super) unsafe fn missing_prefix(
    rt: &Runtime,
    field: HWND,
    generation: usize,
    count: usize,
) -> bool {
    let mut class = [0u16; 128];
    let len = GetClassNameW(field, class.as_mut_ptr(), class.len() as i32);
    if len > 0 && native(&class[..len as usize]) {
        return native_too_short(field, count);
    }
    let timeout = Duration::from_millis(8);
    let expires = Instant::now() + timeout;
    let Ok(mut pending) = rt.focus.pending.try_lock() else {
        return false;
    };
    if pending
        .as_ref()
        .is_some_and(|req| req.expires > Instant::now())
    {
        return false;
    }
    let (reply, rx) = mpsc::sync_channel(1);
    *pending = Some(Request {
        field: field as usize,
        generation,
        expires,
        query: Query::TooShort(count, reply),
    });
    drop(pending);
    let _ = rt.tx.try_send(());
    rx.recv_timeout(timeout).unwrap_or(false) && Instant::now() < expires
}

fn motion(data: &mut Vec<INPUT>, amount: i32) {
    for _ in 0..amount.unsigned_abs() {
        for direction in [0, KEYEVENTF_KEYUP] {
            data.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: if amount < 0 { VK_LEFT } else { VK_RIGHT },
                        dwFlags: KEYEVENTF_EXTENDEDKEY | direction,
                        ..Default::default()
                    },
                },
            });
        }
    }
}

impl Change {
    fn batch(&self) -> Vec<INPUT> {
        let mut data = Vec::new();
        motion(&mut data, self.forward);
        data.extend(strokes(
            &Patch {
                remove: self.remove,
                add: self.insert.clone(),
            },
            false,
        ));
        motion(&mut data, self.back);
        data
    }
}

pub(super) unsafe fn attempt(rt: &mut Runtime, field: HWND, generation: usize, key: char) -> bool {
    if !(telex::revision_key(key, rt.flags & smart::VNI != 0)
        || Word::can_extend(key)
        || key == '\u{8}'
        || (key == '\u{1b}' && rt.flags & smart::SELECT_ESC != 0))
    {
        return false;
    }
    let (reply, rx) = mpsc::sync_channel(1);
    // Shorter budget for speculative word continuation, longer for an
    // explicit edit. Never send a late reply to a different field.
    let explicit =
        telex::revision_key(key, rt.flags & smart::VNI != 0) || matches!(key, '\u{8}' | '\u{1b}');
    let timeout = Duration::from_millis(if explicit { 32 } else { 16 });
    let expires = Instant::now() + timeout;
    let Ok(mut pending) = rt.focus.pending.try_lock() else {
        return false;
    };
    *pending = Some(Request {
        field: field as usize,
        generation,
        expires,
        query: Query::Edit(key, rt.flags, reply),
    });
    drop(pending);
    let _ = rt.tx.try_send(());
    let Ok(Some(change)) = rx.recv_timeout(expires.saturating_duration_since(Instant::now()))
    else {
        return false;
    };
    if !active_input()
        || Instant::now() >= expires
        || target(rt) != Some((field, 0))
        || rt.focus.generation.load(SeqCst) != generation
        || down(VK_SHIFT)
        || down(VK_CONTROL)
        || down(VK_MENU)
        || down(VK_LWIN)
        || down(VK_RWIN)
    {
        return false;
    }
    let batch = change.batch();
    if !active_input()
        || Instant::now() >= expires
        || rt.focus.generation.load(SeqCst) != generation
    {
        return false;
    }
    let count = SendInput(
        batch.len() as u32,
        batch.as_ptr(),
        size_of::<INPUT>() as i32,
    ) as usize;
    rt.reset();
    if count == batch.len() {
        if let Some(word) = change.resumed {
            rt.composing.context.clone_from(&word.text);
            rt.composing.word = *word;
            rt.field = field as usize;
            rt.generation = generation;
        } else if let Some(old) = change.restored {
            rt.composing.context.clone_from(&change.insert);
            rt.composing.undo = Some((change.insert, old));
            rt.field = field as usize;
            rt.generation = generation;
        } else {
            rt.revisit = true;
        }
    }
    count != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_at_every_offset() {
        for (key, flags) in [('s', 0), ('1', smart::VNI)] {
            let full: Vec<_> = "Một Ảnh sao đêm".encode_utf16().collect();
            for at in 4..=7 {
                let edit = revise(&full[..at], &full[at..], key, flags).unwrap();
                assert_eq!(edit.forward + at as i32, 5);
                assert_eq!(edit.forward + edit.back, 0);
                assert_eq!(edit.remove, 1);
                assert_eq!(edit.insert, "Á");
            }
        }
        assert!(selected("éc", '\u{1b}', 0).is_none());
        assert_eq!(
            selected("éc", '\u{1b}', smart::SELECT_ESC).unwrap().insert,
            "esc"
        );
        assert!(selected("Đây là", '\u{1b}', smart::SELECT_ESC).is_none());
        assert!(selected("éc ", '\u{1b}', 0).is_none());
        assert!(selected("éc rồi ", '\u{1b}', smart::SELECT_ESC).is_none());
        assert!(selected("éc\r\n", '\u{1b}', smart::SELECT_ESC).is_none());
        for (mode, expected) in [(0, "esc  "), (smart::VNI, "e1c  ")] {
            let change = selected("éc  ", '\u{1b}', smart::SELECT_ESC | mode).unwrap();
            assert_eq!(change.insert, expected);
            assert_eq!(change.restored.as_deref(), Some("éc  "));
            assert_eq!((change.remove, change.forward, change.back), (0, 0, 0));
        }
        assert!(selected("Ảnh", 's', smart::SELECT_ESC).is_none());
        assert!(revise(&[], &[], 's', 0).is_none());
        let old: Vec<_> = "trỉ".encode_utf16().collect();
        for (mode, tail) in [(smart::JOINED, "en"), (smart::VNI, "6n")] {
            let mut word = revise(&old, &[], 'e', mode).unwrap().resumed.unwrap();
            for ch in tail.chars() {
                word.press_configured(ch, mode);
            }
            assert_eq!(word.text, "triển");
        }
    }

    // Send only to an isolated local test window. No global keyboard input.
    unsafe fn apply(h: HWND, change: Change) {
        let mut keys = [0u8; 256];
        assert_ne!(GetKeyboardState(keys.as_mut_ptr()), 0);
        // RichEdit reads the thread's modifier state even for synthetic
        // WM_KEYDOWN. A physical Ctrl would turn Backspace into word deletion.
        // Neutralize only this test queue, then restore its previous state.
        assert_ne!(SetKeyboardState([0u8; 256].as_ptr()), 0);
        for event in change.batch() {
            let k = event.Anonymous.ki;
            if k.dwFlags & KEYEVENTF_KEYUP != 0 {
                continue;
            }
            if matches!(k.wVk, VK_LEFT | VK_RIGHT | VK_BACK) {
                SendMessageW(h, WM_KEYDOWN, k.wVk as usize, 0);
                SendMessageW(h, WM_KEYUP, k.wVk as usize, 0);
            } else {
                SendMessageW(
                    h,
                    WM_CHAR,
                    if k.wVk == VK_BACK {
                        8
                    } else {
                        k.wScan as usize
                    },
                    0,
                );
            }
        }
        assert_ne!(SetKeyboardState(keys.as_ptr()), 0);
    }

    #[test]
    fn classic_line_with_selection_and_password_guard() {
        unsafe {
            let h = CreateWindowExW(
                0,
                w!("EDIT"),
                w!("Ảnh sao"),
                WS_POPUP | ES_AUTOHSCROLL as u32,
                0,
                0,
                600,
                48,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!h.is_null());
            for at in 0..=3 {
                SendMessageW(h, EM_SETSEL, at, at as isize);
                assert_eq!(native_too_short(h, 2), at < 2);
                let change = read_line(h, 's', 0).unwrap();
                assert_eq!(change.forward + at as i32, 1);
                assert_eq!(change.insert, "Á");
            }
            SendMessageW(h, EM_SETSEL, 0, 3);
            assert!(!native_too_short(h, 4));
            assert!(read_line(h, 's', 0).is_none());
            assert_eq!(
                read_line(h, '\u{1b}', smart::SELECT_ESC).unwrap().insert,
                "Arnh"
            );
            SendMessageW(h, EM_SETSEL, 0, 4);
            let change = read_line(h, '\u{1b}', smart::SELECT_ESC).unwrap();
            assert_eq!(change.insert, "Arnh ");
            assert_eq!(change.restored.as_deref(), Some("Ảnh "));
            apply(h, change);
            let mut buf = [0u16; 32];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), 32);
            assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), "Arnh sao");
            SendMessageW(h, EM_SETSEL, 1, 1);
            SendMessageW(h, EM_SETPASSWORDCHAR, 42, 0);
            assert!(read_line(h, 's', 0).is_none());
            DestroyWindow(h);
        }
    }

    #[test]
    fn real_edit_and_uia() {
        // Keep real keyboard and mouse input out of the message pump while UIA reads the selection.
        crate::tests::private_desktop(|| unsafe {
            let _richedit =
                LoadLibraryExW(w!("msftedit.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            let parent = CreateWindowExW(
                0,
                w!("STATIC"),
                w!(""),
                WS_POPUP,
                0,
                0,
                600,
                60,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            let h = CreateWindowExW(
                0,
                w!("RICHEDIT50W"),
                w!(""),
                WS_CHILD | WS_VISIBLE | ES_MULTILINE as u32,
                0,
                0,
                600,
                48,
                parent,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!h.is_null());
            SetFocus(h);
            let other = CreateWindowExW(
                0,
                w!("RICHEDIT50W"),
                w!("Ảnh"),
                WS_CHILD | WS_VISIBLE,
                0,
                48,
                600,
                12,
                parent,
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            assert!(!other.is_null());
            SendMessageW(other, EM_SETSEL, 3, 3);
            let probe = |key: char, flags: u32| {
                let id = h as usize;
                let other_id = other as usize;
                let sel = SendMessageW(h, EM_GETSEL, 0, 0) as usize;
                let worker = std::thread::spawn(move || {
                    CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
                    let api: IUIAutomation =
                        CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).unwrap();
                    let e = api
                        .ElementFromHandle(windows::Win32::Foundation::HWND(id as HWND))
                        .unwrap();
                    if sel >> 16 == sel & 65535 {
                        assert_eq!(too_short(&e, 2), Some((sel & 65535) < 2));
                    }
                    let at = sel & 65535;
                    if sel >> 16 != at || at == 0 {
                        assert_eq!(continuity::matches_caret(&e, "a"), Some(false));
                    } else if matches!(key, 's' | '1') {
                        let prefix = ["", "Ả", "Ản", "Ảnh"][at];
                        assert_eq!(continuity::matches_caret(&e, prefix), Some(true));
                        assert_eq!(continuity::matches_caret(&e, "Anh"), Some(false));
                        if at == 3 {
                            // Same process, same parent, same visible word. Identity still matters.
                            let other = api
                                .ElementFromHandle(windows::Win32::Foundation::HWND(
                                    other_id as HWND,
                                ))
                                .unwrap();
                            assert_eq!(continuity::matches_caret(&other, prefix), Some(true));
                            assert!(!api.CompareElements(&e, &other).unwrap().as_bool());
                            assert!(api.CompareElements(&e, &e).unwrap().as_bool());
                        }
                    }
                    let result = read_range(&e, key, flags);
                    drop(e);
                    drop(api);
                    CoUninitialize();
                    result
                });
                let until = Instant::now() + Duration::from_secs(5);
                while !worker.is_finished() {
                    let mut msg = MSG::default();
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                    assert!(Instant::now() < until);
                    std::thread::sleep(Duration::from_millis(1));
                }
                worker
                    .join()
                    .unwrap()
                    .expect("expected an accessible caret")
            };
            let check = |expected: &str| {
                let mut text = [0u16; 128];
                let n = GetWindowTextW(h, text.as_mut_ptr(), 128);
                assert_eq!(String::from_utf16_lossy(&text[..n as usize]), expected);
            };
            for (key, flags) in [('s', 0), ('1', smart::VNI)] {
                for at in 0..=3 {
                    SetWindowTextW(h, w!("Ảnh sao đêm cho con."));
                    SendMessageW(h, EM_SETSEL, at, at as isize);
                    apply(h, probe(key, flags));
                    check("Ánh sao đêm cho con.");
                    let selection = SendMessageW(h, EM_GETSEL, 0, 0) as usize;
                    assert_eq!(selection, at | (at << 16));
                }
            }
            SetWindowTextW(h, w!("day sau"));
            SendMessageW(h, EM_SETSEL, 3, 3);
            apply(h, probe('d', 0));
            check("đay sau");
            apply(h, probe('a', 0));
            check("đây sau");
            apply(h, probe('\u{8}', 0));
            check("đay sau");
            SetWindowTextW(h, w!("éc rồi"));
            SendMessageW(h, EM_SETSEL, 0, 2);
            apply(h, probe('\u{1b}', smart::SELECT_ESC));
            check("esc rồi");
            for (mode, expected) in [(0, "Gõ esc  rồi"), (smart::VNI, "Gõ e1c  rồi")] {
                SetWindowTextW(h, w!("Gõ éc  rồi"));
                SendMessageW(h, EM_SETSEL, 3, 7);
                apply(h, probe('\u{1b}', smart::SELECT_ESC | mode));
                check(expected);
            }
            DestroyWindow(parent);
        });
    }
}
