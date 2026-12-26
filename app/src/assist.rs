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
}
pub fn toggle(id: i32) -> bool {
    FLAGS.get() & feature(id) != 0
}
pub fn forget() {
    UNDO.with(|v| v.take());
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
unsafe fn apply(edit: HWND, a: usize, edit_op: Edit, separator: char) {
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
                new: edit_op.old,
            },
        )))
    });
}
pub unsafe fn process(edit: HWND, ch: char) -> bool {
    let undo = UNDO.with(|v| v.take());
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
                UNDO.with(|v| v.replace(Some((a + new.len(), Edit { old: new, new: old }))));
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
    if telex::typing::delimiter(ch)
        && FLAGS.get() & (smart::SPELL | smart::ACCENTS | smart::ABBR) != 0
        && WORD.with(|v| v.borrow().0.can_correct())
    {
        if let Some((a, left)) = context(edit) {
            let expansion = if toggle(ABBR) {
                let (end, word, raw) = WORD.with(|w| {
                    let w = w.borrow();
                    (w.1, w.0.text.clone(), w.0.raw().to_owned())
                });
                if end == a && left.ends_with(&word) {
                    settings::expansion(&left, &raw).filter(|(op, _)| op.old == word)
                } else {
                    None
                }
            } else {
                None
            };
            if let Some((fix, original)) = expansion {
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
                apply(edit, a, fix, ch);
                UNDO.with(|v| {
                    if let Some((_, op)) = v.borrow_mut().as_mut() {
                        op.new = original;
                    }
                });
                return true;
            }
            if !matches!(ch, ' ' | '.' | ',' | '!' | '?' | '\r' | ';' | ':') {
                return false;
            }
            if let Some(fix) = smart::correction(&left, FLAGS.get()) {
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
                apply(edit, a, fix, ch);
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
