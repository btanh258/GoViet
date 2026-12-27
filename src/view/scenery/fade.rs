//! Short transition on crossing the empty/non-empty boundary. Keep the
//! native EDIT in charge of text, selection, scrolling and the caret.
use super::*;
use std::time::Instant;

pub(crate) const DRAFT_TIMER: usize = 3078;
const SECONDS: f32 = 0.36;

#[derive(Clone, Copy)]
struct Fade {
    empty: bool,
    phase: f32,
    tick: Option<Instant>,
}

impl Fade {
    const fn still(empty: bool) -> Self {
        Self {
            empty,
            phase: if empty { 1. } else { 0. },
            tick: None,
        }
    }
    fn advance(&mut self, now: Instant) {
        let Some(prev) = self.tick else { return };
        let delta = now.saturating_duration_since(prev).as_secs_f32() / SECONDS;
        self.phase = (self.phase + if self.empty { delta } else { -delta }).clamp(0., 1.);
        self.tick = if self.phase == self.empty as u8 as f32 {
            None
        } else {
            Some(now)
        };
    }
    fn opacity(self) -> f32 {
        let t = self.phase;
        t * t * (3. - 2. * t)
    }
}

thread_local! {
    static FADE: Cell<Fade> = const {Cell::new(Fade::still(true))};
}

pub(crate) fn draft_visible() -> bool {
    illustrated()
}

pub(super) fn visibility() -> (bool, f32) {
    let state = FADE.get();
    (state.empty, 0.65 + 0.35 * state.opacity())
}

unsafe fn active(h: HWND, edit: HWND) -> bool {
    panels::PAGE.get() == HOME && IsWindowVisible(edit) != 0 && IsIconic(h) == 0 && illustrated()
}

pub(crate) unsafe fn draft_changed(edit: HWND, empty: bool) {
    let mut state = FADE.get();
    if state.empty == empty {
        return;
    }
    let h = GetParent(edit);
    state.empty = empty;
    if active(h, edit) && (state.tick.is_some() || SetTimer(h, DRAFT_TIMER, 16, None) != 0) {
        state.tick = Some(Instant::now());
        FADE.set(state);
        // Both surfaces must switch their text guard together even when
        // the last character is deleted and the timer reverses immediately.
        InvalidateRect(h, &area(22, 166, 556, 200), 0);
        if !empty {
            // The native control may repaint only the newly entered glyph.
            // Erase the rest of the occupied lines once, leaving the landscape
            // underneath them to fade on the timer.
            let mut text = RECT::default();
            GetClientRect(edit, &mut text);
            text.bottom = scrollbar::draft_clearance();
            InvalidateRect(edit, &text, 1);
        } else {
            InvalidateRect(edit, null(), 0);
        }
    } else {
        FADE.set(state);
        settle(h, edit);
    }
}

unsafe fn settle(h: HWND, edit: HWND) {
    let state = FADE.get();
    FADE.set(Fade::still(state.empty));
    if state.tick.is_some() {
        KillTimer(h, DRAFT_TIMER);
    }
    if panels::PAGE.get() == HOME && !edit.is_null() {
        InvalidateRect(h, &area(22, 166, 556, 200), 0);
        InvalidateRect(edit, null(), 1);
    }
}

pub(crate) unsafe fn draft_tick(h: HWND) {
    let mut state = FADE.get();
    if state.tick.is_none() {
        return;
    }
    let edit = GetDlgItem(h, EDIT);
    state.advance(Instant::now());
    if !active(h, edit) {
        settle(h, edit);
        discard();
        return;
    }
    if state.tick.is_none() {
        KillTimer(h, DRAFT_TIMER);
    }
    FADE.set(state);
    // Present the last frame directly too, without a final erase/repaint.
    let frame = GetDC(h);
    let field = GetDC(edit);
    if !frame.is_null() && !field.is_null() {
        let hidden = GetFocus() == edit && HideCaret(edit) != 0;
        paint_frame(frame);
        paint_edit(field);
        if hidden {
            ShowCaret(edit);
        }
    } else {
        InvalidateRect(h, &area(22, 166, 556, 200), 0);
        InvalidateRect(edit, null(), 0);
    }
    if !field.is_null() {
        ReleaseDC(edit, field);
    }
    if !frame.is_null() {
        ReleaseDC(h, frame);
    }
}

pub(crate) unsafe fn suspend(h: HWND) {
    let current = FADE.get();
    if current.tick.is_some() {
        KillTimer(h, DRAFT_TIMER);
        FADE.set(Fade::still(current.empty));
    }
    discard();
}

pub(crate) unsafe fn draft_reset(h: HWND) {
    discard();
    KillTimer(h, DRAFT_TIMER);
    FADE.set(Fade::still(true));
}

#[test]
fn typing_and_clearing_reverse_the_timer_and_keep_text_intact() {
    unsafe {
        let h = create();
        SetWindowPos(
            h,
            null_mut(),
            -16000,
            -16000,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
        );
        let edit = GetDlgItem(h, EDIT);
        assert!(draft_visible());
        let mid = || {
            let mut state = FADE.get();
            assert!(state.tick.is_some());
            state.tick = Some(Instant::now() - std::time::Duration::from_millis(160));
            FADE.set(state);
            SendMessageW(h, WM_TIMER, DRAFT_TIMER, 0);
        };
        SetWindowTextW(edit, w!("Tiếng Việt"));
        mid();
        let partial = visibility().1;
        assert!(partial > 0. && partial < 1.);
        crate::tests::render_to(h, Some("target/draft-fading.bmp"));
        command(h, CLEAR);
        assert_eq!(visibility(), (true, partial));
        mid();
        assert!(visibility().1 > partial);
        SetWindowTextW(edit, w!("Dòng đầu\r\nDòng hai"));
        mid();
        let mut state = FADE.get();
        state.tick = Some(Instant::now() - std::time::Duration::from_secs(1));
        FADE.set(state);
        draft_tick(h);
        assert!(draft_visible() && FADE.get().tick.is_none());
        assert_eq!(visibility(), (false, 0.65));
        let mut text = [0; 64];
        let n = GetWindowTextW(edit, text.as_mut_ptr(), text.len() as i32);
        assert_eq!(
            String::from_utf16_lossy(&text[..n as usize]),
            "Dòng đầu\r\nDòng hai"
        );
        command(h, CLEAR);
        command(h, OPTIONS);
        draft_tick(h);
        assert!(draft_visible() && FADE.get().tick.is_none());
        DestroyWindow(h);
    }
}

#[test]
fn transitions_reverse_without_jumping_and_finish_after_a_stall() {
    use std::time::Duration;
    let start = Instant::now();
    let mut f = Fade {
        empty: false,
        phase: 1.,
        tick: Some(start),
    };
    for ms in 1..=180 {
        let before = f.opacity();
        f.advance(start + Duration::from_millis(ms));
        assert!(f.opacity() <= before);
    }
    assert!((f.opacity() - 0.5).abs() < 0.001);
    f.empty = true;
    f.advance(start + Duration::from_millis(181));
    assert!((0.50..0.51).contains(&f.opacity()));
    f.advance(start + Duration::from_secs(1));
    assert_eq!(f.opacity(), 1.);
    assert!(f.tick.is_none());
    f.empty = false;
    f.tick = Some(start);
    f.advance(start + Duration::from_secs(2));
    assert_eq!(f.opacity(), 0.);
    assert!(f.tick.is_none());
}
