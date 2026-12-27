//! One short timer per transitioning BUTTON. A stationary pointer has no timer.
use super::*;
use std::time::Instant;

const TIMER: usize = 3091;
const SECONDS: f32 = 0.12;

#[derive(Clone, Copy)]
struct Transition {
    button: HWND,
    inside: bool,
    progress: f32,
    last: Instant,
}
impl Transition {
    fn advance(&mut self, now: Instant) {
        let step = now.saturating_duration_since(self.last).as_secs_f32() / SECONDS;
        self.last = now;
        self.progress = (self.progress + if self.inside { step } else { -step }).clamp(0., 1.);
    }
    fn finished(&self) -> bool {
        self.progress == self.inside as u8 as f32
    }
}
thread_local! {
    static BUTTONS: RefCell<Vec<Transition>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn amount(b: &DRAWITEMSTRUCT) -> f32 {
    if b.itemState & (ODS_DISABLED | ODS_SELECTED) != 0 {
        return 0.;
    }
    BUTTONS.with_borrow(|items| {
        let t = items
            .iter()
            .find(|a| a.button == b.hwndItem)
            .map_or(0., |a| a.progress);
        t * t * (3. - 2. * t)
    })
}

pub(super) unsafe fn discard() {
    for item in BUTTONS.take() {
        KillTimer(item.button, TIMER);
    }
}

unsafe fn forget(h: HWND) {
    let removed = BUTTONS.with_borrow_mut(|items| {
        let Some(i) = items.iter().position(|a| a.button == h) else {
            return false;
        };
        items.swap_remove(i);
        true
    });
    if removed {
        KillTimer(h, TIMER);
    }
}

unsafe fn tick(h: HWND, now: Instant) {
    let state = BUTTONS.with_borrow_mut(|items| {
        items.iter_mut().find(|a| a.button == h).map(|a| {
            a.advance(now);
            *a
        })
    });
    if let Some(a) = state {
        if a.finished() {
            if a.inside {
                KillTimer(h, TIMER);
            } else {
                forget(h);
            }
        }
        InvalidateRect(h, null(), 0);
    }
}

unsafe fn change(h: HWND, inside: bool) {
    let old = BUTTONS.with_borrow(|items| items.iter().find(|a| a.button == h).copied());
    if old.is_some_and(|a| a.inside) == inside {
        return;
    }
    if inside {
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: h,
            dwHoverTime: 0,
        };
        if TrackMouseEvent(&mut track) == 0 {
            return;
        }
    }
    let now = Instant::now();
    let mut a = old.unwrap_or(Transition {
        button: h,
        inside: false,
        progress: 0.,
        last: now,
    });
    a.advance(now);
    a.inside = inside;
    let mut animate = 1i32;
    SystemParametersInfoW(
        SPI_GETCLIENTAREAANIMATION,
        0,
        (&mut animate as *mut i32).cast(),
        0,
    );
    if animate == 0 || a.finished() || SetTimer(h, TIMER, 15, None) == 0 {
        a.progress = inside as u8 as f32;
    }
    BUTTONS.with_borrow_mut(|items| {
        if let Some(prev) = items.iter_mut().find(|a| a.button == h) {
            *prev = a;
        } else {
            items.push(a);
        }
    });
    // Starting an animation at its existing color needs no extra repaint.
    if a.finished() {
        tick(h, now);
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, w: usize, l: isize, _: usize, _: usize) -> isize {
    match msg {
        // The owner draws every pixel, including the outside of rounded corners.
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            // A button with capture also receives moves outside its bounds.
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let p = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            change(h, PtInRect(&r, p) != 0);
        }
        WM_MOUSELEAVE => change(h, false),
        WM_TIMER if w == TIMER => {
            tick(h, Instant::now());
            return 0;
        }
        WM_SHOWWINDOW | WM_ENABLE if w == 0 => forget(h),
        WM_CANCELMODE | WM_NCDESTROY => forget(h),
        _ => {}
    }
    DefSubclassProc(h, msg, w, l)
}

pub(crate) unsafe fn attach(h: HWND) {
    SetWindowSubclass(h, Some(proc), 11, 0);
}

pub(crate) fn edge(b: &DRAWITEMSTRUCT, color: u32) -> u32 {
    let t = amount(b);
    if t == 0. {
        color
    } else {
        blend(surface(color), ink(TEAL), 0.52 * t)
    }
}

pub(super) fn fill(b: &DRAWITEMSTRUCT, normal: u32, primary: bool) -> u32 {
    let t = amount(b);
    if t == 0. {
        return normal;
    }
    let (to, strength) = if primary {
        (surface(0x474c00), 0.76)
    } else if normal == 0xeeefe0 {
        (ink(TEAL), 0.10)
    } else {
        (surface(0xeeefe0), 0.70)
    };
    blend(surface(normal), to, t * strength)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn reverses_without_restarting() {
        let now = Instant::now();
        let mut a = Transition {
            button: null_mut(),
            inside: true,
            progress: 0.,
            last: now,
        };
        a.advance(now + Duration::from_millis(60));
        assert!((a.progress - 0.5).abs() < 0.001);
        a.inside = false;
        a.advance(now + Duration::from_millis(84));
        assert!((a.progress - 0.3).abs() < 0.001);
        a.advance(now + Duration::from_secs(1));
        assert!(a.finished());
    }

    #[test]
    fn tracks_only_the_button_and_stops() {
        unsafe {
            let h = create();
            assist::FLAGS.set(settings::NOEL);
            let toggle = GetDlgItem(h, PORTABLE);
            assert!(!toggle.is_null());
            let row = DRAWITEMSTRUCT {
                CtlID: PORTABLE as u32,
                hwndItem: toggle,
                ..Default::default()
            };
            SendMessageW(toggle, WM_MOUSEMOVE, 0, 0x10001);
            tick(toggle, Instant::now() + Duration::from_secs(1));
            assert_eq!(amount(&row), 1.);
            assert_ne!(surface(button_fill(&row, BG, false)), surface(BG));
            assert_eq!(KillTimer(toggle, TIMER), 0);
            crate::tests::render_to(h, Some("target/hover-portable.bmp"));
            SendMessageW(toggle, WM_MOUSELEAVE, 0, 0);
            tick(toggle, Instant::now() + Duration::from_secs(2));
            assert_eq!(amount(&row), 0.);
            assert!(BUTTONS.with_borrow(Vec::is_empty));
            let child = GetDlgItem(h, panels::INPUT_HELP);
            let mut b = DRAWITEMSTRUCT {
                CtlID: panels::INPUT_HELP as u32,
                hwndItem: child,
                ..Default::default()
            };
            assert!(!child.is_null());
            SendMessageW(child, WM_MOUSEMOVE, 0, 0x10001);
            tick(child, Instant::now() + Duration::from_secs(1));
            assert_eq!(amount(&b), 1.);
            assert_eq!(KillTimer(child, TIMER), 0);
            assert_ne!(surface(button_fill(&b, WHITE, false)), surface(WHITE));
            crate::tests::render_to(h, Some("target/hover-button.bmp"));
            b.itemState = ODS_SELECTED;
            assert_eq!(amount(&b), 0.);
            b.itemState = 0;
            SendMessageW(child, WM_MOUSELEAVE, 0, 0);
            tick(child, Instant::now() + Duration::from_secs(2));
            assert_eq!(amount(&b), 0.);
            assert_eq!(KillTimer(child, TIMER), 0);
            assert!(BUTTONS.with_borrow(Vec::is_empty));
            SendMessageW(child, WM_MOUSEMOVE, 0, 0x10001);
            SendMessageW(child, WM_SHOWWINDOW, 0, 0);
            assert!(BUTTONS.with_borrow(Vec::is_empty));
            SendMessageW(child, WM_MOUSEMOVE, 0, 0x10001);
            SendMessageW(h, WM_SHOWWINDOW, 0, 0);
            assert!(BUTTONS.with_borrow(Vec::is_empty));
            assert_eq!(KillTimer(child, TIMER), 0);
            SendMessageW(child, WM_MOUSEMOVE, 0, 0x10001);
            DestroyWindow(h);
            assert!(BUTTONS.with_borrow(Vec::is_empty));
        }
    }

    #[test]
    fn draw_button_samples() {
        unsafe {
            let h = create();
            assist::FLAGS.set(settings::NOEL);
            let ids = [
                COPY,
                panels::INPUT_HELP,
                OPEN_SYSTEM,
                OPTIONS,
                VNI,
                PORTABLE,
            ];
            let w = px(173);
            let ht = px(46);
            crate::tests::bitmap(
                w * 3,
                ht * ids.len() as i32,
                "target/hover-steps.bmp",
                |dc| {
                    let mut times = Vec::new();
                    for (row, id) in ids.into_iter().enumerate() {
                        let child = GetDlgItem(h, id);
                        let mut rect = RECT::default();
                        GetClientRect(child, &mut rect);
                        let b = DRAWITEMSTRUCT {
                            CtlID: id as _,
                            hwndItem: child,
                            hDC: dc,
                            rcItem: rect,
                            ..Default::default()
                        };
                        BUTTONS.with_borrow_mut(|items| {
                            items.push(Transition {
                                button: child,
                                inside: true,
                                progress: 0.,
                                last: Instant::now(),
                            })
                        });
                        for (col, p) in [0., 0.5, 1.].into_iter().enumerate() {
                            BUTTONS.with_borrow_mut(|items| items[0].progress = p);
                            SetViewportOrgEx(dc, col as i32 * w, row as i32 * ht, null_mut());
                            super::super::fill(
                                dc,
                                RECT {
                                    left: 0,
                                    top: 0,
                                    right: w,
                                    bottom: ht,
                                },
                                BG,
                            );
                            OffsetViewportOrgEx(
                                dc,
                                (w - rect.right) / 2,
                                (ht - rect.bottom) / 2,
                                null_mut(),
                            );
                            super::super::button(&b);
                            for _ in 0..20 {
                                let start = Instant::now();
                                super::super::button(&b);
                                GdiFlush();
                                times.push(start.elapsed().as_micros());
                            }
                        }
                        forget(child);
                    }
                    times.sort_unstable();
                    eprintln!(
                        "Win32 hover redraws: {} samples, median {} us, p95 {} us",
                        times.len(),
                        times[times.len() / 2],
                        times[times.len() * 95 / 100]
                    );
                },
            );
            DestroyWindow(h);
        }
    }
}
