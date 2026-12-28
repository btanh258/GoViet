use super::*;
use telex::smart::{self, Edit};
pub const SPELL: i32 = 123;
pub const ACCENTS: i32 = 124;
pub const CAPS: i32 = 126;
pub const ABBR: i32 = 127;
pub const ESC: i32 = 128;
pub const JOINED: i32 = 130;
fn feature(id: i32) -> u32 {
    match id {
        SPELL => smart::SPELL,
        ACCENTS => smart::ACCENTS,
        CAPS => smart::CAPS,
        ABBR => smart::ABBR,
        ESC => smart::SELECT_ESC,
        JOINED => smart::JOINED,
        _ => 0,
    }
}
thread_local! {
 pub static FLAGS:Cell<u32>=Cell::new(settings::read());
 static UNDO:RefCell<Option<(usize,Edit)>>=const{RefCell::new(None)};
 static PENDING:RefCell<smart::Pending>=RefCell::default();
}
pub fn toggle(id: i32) -> bool {
    FLAGS.get() & feature(id) != 0
}
pub fn forget() {
    UNDO.with(|v| v.take());
    PENDING.with_borrow_mut(smart::Pending::clear);
}
unsafe fn context(edit: HWND) -> Option<(usize, String)> {
    let (a, b) = selection(edit);
    if a != b {
        return None;
    }
    if a == 0 {
        return Some((0, String::new()));
    }
    let left = with_text(edit, a, |before, after| {
        if after
            .first()
            .and_then(|&n| char::from_u32(n as u32))
            .is_some_and(char::is_alphabetic)
        {
            return None;
        }
        Some(String::from_utf16_lossy(before))
    })??;
    Some((a, left))
}
unsafe fn apply(edit: HWND, a: usize, edit_op: Edit, separator: char, original: String) {
    let start = a - edit_op.old.encode_utf16().count();
    let inserted = format!("{}{separator}", edit_op.new);
    SendMessageW(edit, EM_SETSEL, start, a as isize);
    replace(edit, &inserted);
    reset();
    UNDO.with(|v| {
        v.replace(Some((
            start + inserted.encode_utf16().count(),
            Edit {
                old: inserted,
                new: original,
            },
        )))
    });
}
pub unsafe fn process(edit: HWND, ch: char) -> bool {
    let undo = UNDO.with(|v| v.take());
    if matches!(ch, '\u{8}' | '\u{1b}') || (ch.is_ascii_digit() && !vni()) {
        PENDING.with_borrow_mut(smart::Pending::clear);
    }
    if ch == '\u{1b}' && toggle(ESC) {
        let (a, b) = selection(edit);
        let original = if a != b && b - a <= telex::LIMIT {
            with_text(edit, b, |left, _| {
                String::from_utf16_lossy(&left[left.len() - (b - a)..])
            })
        } else {
            None
        };
        if let Some(old) = original {
            if let Some(new) = telex::typing::original(&old, vni()) {
                replace(edit, &new);
                reset();
                let end = a + new.encode_utf16().count();
                UNDO.with(|v| v.replace(Some((end, Edit { old: new, new: old }))));
            }
            return true;
        }
        if a == b {
            let op = WORD.with(|v| {
                let v = v.borrow();
                (v.1 == a && v.0.text != v.0.raw()).then(|| Edit {
                    old: v.0.text.clone(),
                    new: v.0.raw().to_owned(),
                })
            });
            if let Some(op) = op {
                let len = op.old.encode_utf16().count();
                if len <= a {
                    SendMessageW(edit, EM_SETSEL, a - len, a as isize);
                    replace(edit, &op.new);
                    reset();
                    UNDO.with(|v| {
                        v.replace(Some((
                            a - len + op.new.encode_utf16().count(),
                            Edit {
                                old: op.new,
                                new: op.old,
                            },
                        )))
                    });
                    return true;
                }
            }
        }
    }
    if ch == '\u{8}' {
        if let Some((expected, undo)) = undo {
            let (a, b) = selection(edit);
            if a == b
                && a == expected
                && with_text(edit, a, |left, _| {
                    String::from_utf16_lossy(left).ends_with(&undo.old)
                }) == Some(true)
            {
                SendMessageW(
                    edit,
                    EM_SETSEL,
                    a - undo.old.encode_utf16().count(),
                    a as isize,
                );
                replace(edit, &undo.new);
                reset();
                return true;
            }
        }
    }
    let column = ch.is_ascii_digit()
        && !vni()
        && WORD.with_borrow(|(word, _)| smart::column_candidate(word));
    if column
        || (telex::typing::delimiter(ch)
            && (PENDING.with_borrow(smart::Pending::active)
                || WORD.with_borrow(|(word, _)| smart::needs_context(word, FLAGS.get()))))
    {
        let mut pending = PENDING.with(|v| v.take());
        if let Some((a, left)) = context(edit) {
            let result = WORD.with_borrow(|(word, end)| {
                if *end != a {
                    return None;
                }
                if column {
                    let fix = smart::column_edit(&left, word)?;
                    return Some((fix, word.text.clone()));
                }
                let result = pending.finish(&left, word, FLAGS.get(), ch, settings::expansion);
                if pending.active() {
                    PENDING.with(|v| v.replace(pending));
                }
                result
            });
            if let Some((fix, original)) = result {
                if ch == '\r' {
                    SendMessageW(
                        edit,
                        EM_SETSEL,
                        a - fix.old.encode_utf16().count(),
                        a as isize,
                    );
                    replace(edit, &fix.new);
                    reset();
                    return false;
                }
                apply(edit, a, fix, ch, original);
                return true;
            }
        }
    }
    false
}
pub unsafe fn action(h: HWND, id: i32) {
    let edit = GetDlgItem(h, EDIT);
    if (SPELL..=JOINED).contains(&id) {
        let updated = FLAGS.get() ^ feature(id);
        FLAGS.set(updated);
        if !settings::write(updated) {
            notice(
                h,
                ui(
                    "Thay đổi chỉ áp dụng trong cửa sổ hiện tại.",
                    "This change applies in the current window only.",
                ),
            );
        }
        let control = GetDlgItem(h, id);
        if !control.is_null() {
            InvalidateRect(control, null(), 1);
        }
        InvalidateRect(h, null(), 0);
    }
    if id <= CAPS && panels::PAGE.get() == HOME {
        SetFocus(edit);
    }
}
