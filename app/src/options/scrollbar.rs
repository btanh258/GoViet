//! The five-row editor keeps a full-width hit target around the slim thumb.
use super::*;

#[derive(Clone, Copy)]
struct Track {
    height: i32,
    travel: i32,
    last: i32,
}
impl Track {
    fn new(height: i32, rows: usize, minimum: i32) -> Self {
        let last = rows.saturating_sub(VISIBLE) as i32;
        let height = height.max(0);
        let thumb = (height * VISIBLE as i32 / rows.max(VISIBLE) as i32)
            .max(minimum)
            .min(height);
        Self {
            height,
            travel: height - thumb,
            last,
        }
    }
    fn top(self, row: usize) -> i32 {
        (row as i32 * self.travel + self.last / 2) / self.last.max(1)
    }
    fn row(self, y: i32) -> usize {
        ((y.clamp(0, self.travel) * self.last + self.travel / 2) / self.travel.max(1)) as usize
    }
}

#[derive(Clone, Copy)]
struct Drag {
    grab: i32,
    top: i32,
}
thread_local! {
    static HOVER:Cell<bool>=const{Cell::new(false)};
    static DRAG:Cell<Option<Drag>>=const{Cell::new(None)};
}
pub(super) unsafe fn attach(bar: HWND) {
    SetWindowSubclass(bar, Some(proc), 1, 0);
}

// GDI RoundRect leaves jagged caps at small sizes. Draw both capsules in
// one small 32-bit bitmap and blend only the curved edges, in device pixels.
fn capsule(pixels: &mut [u32], stride: usize, width: usize, top: usize, height: usize, rgb: u32) {
    let left = (stride - width) / 2;
    let radius = width as f32 / 2.;
    for y in 0..height {
        let edge = y.min(height - 1 - y) as f32 + 0.5;
        let start = (top + y) * stride + left;
        let row = &mut pixels[start..start + width];
        if edge >= radius {
            row.fill(rgb);
            continue;
        }
        for (x, pixel) in row.iter_mut().enumerate() {
            let dx = x as f32 + 0.5 - radius;
            let dy = radius - edge;
            let coverage = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).clamp(0., 1.);
            *pixel = view::blend(*pixel, rgb, coverage);
        }
    }
}

unsafe fn paint(dc: HDC, rect: RECT, track: Track) {
    let drag = DRAG.get();
    let hot = HOVER.get() || drag.is_some();
    let (stride, height) = (rect.right, track.height);
    if stride <= 0 || height <= 0 {
        return;
    }
    let width = view::px(if hot { 12 } else { 10 }).min(stride).min(height) as usize;
    let top = drag
        .map_or_else(|| track.top(OFFSET.get()), |d| d.top)
        .clamp(0, track.travel);
    let color = if drag.is_some() {
        0x00504c
    } else if hot {
        view::TEAL.swap_bytes() >> 8
    } else {
        0x418184
    };
    let mut pixels = vec![0xffffff; (stride * height) as usize];
    capsule(
        &mut pixels,
        stride as usize,
        width,
        0,
        height as usize,
        0xeaf1f1,
    );
    capsule(
        &mut pixels,
        stride as usize,
        width,
        top as usize,
        (height - track.travel) as usize,
        color,
    );
    view::blit(dc, 0, 0, stride, height, &pixels);
}

unsafe extern "system" fn proc(
    bar: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    _: usize,
) -> isize {
    let mut rect = RECT::default();
    GetClientRect(bar, &mut rect);
    let track = Track::new(rect.bottom, count(), view::px(24));
    let y = (l >> 16) as i16 as i32;
    let parent = GetParent(bar);
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(bar, &mut ps);
            paint(dc, rect, track);
            EndPaint(bar, &ps);
        }
        WM_PRINTCLIENT => paint(w as HDC, rect, track),
        WM_ERASEBKGND => return 1,
        WM_MOUSEWHEEL => wheel(parent, w),
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let top = track.top(OFFSET.get());
            if y < top {
                scroll(parent, SB_PAGEUP as usize);
            } else if y >= top + track.height - track.travel {
                scroll(parent, SB_PAGEDOWN as usize);
            } else {
                SetCapture(bar);
                if GetCapture() == bar {
                    DRAG.set(Some(Drag { grab: y - top, top }));
                    InvalidateRect(bar, null(), 0);
                }
            }
        }
        WM_MOUSEMOVE => {
            if !HOVER.replace(true) {
                let mut request = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: bar,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut request);
                InvalidateRect(bar, null(), 0);
            }
            if let Some(mut drag) = DRAG.get() {
                drag.top = (y - drag.grab).clamp(0, track.travel);
                DRAG.set(Some(drag));
                move_to(parent, track.row(drag.top));
                InvalidateRect(bar, null(), 0);
            }
        }
        WM_MOUSELEAVE => {
            HOVER.set(false);
            InvalidateRect(bar, null(), 0);
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE | WM_DESTROY | WM_SHOWWINDOW
            if msg != WM_SHOWWINDOW || w == 0 =>
        {
            DRAG.set(None);
            if !matches!(msg, WM_LBUTTONUP | WM_CAPTURECHANGED)
                || (msg == WM_LBUTTONUP && !(0..rect.bottom).contains(&y))
            {
                HOVER.set(false);
            }
            if GetCapture() == bar {
                ReleaseCapture();
            }
            InvalidateRect(bar, null(), 0);
            if matches!(msg, WM_DESTROY | WM_SHOWWINDOW) {
                return DefSubclassProc(bar, msg, w, l);
            }
        }
        _ => return DefSubclassProc(bar, msg, w, l),
    }
    0
}

#[test]
fn proportional_thumb_and_limits() {
    for height in [125, 156, 188, 250] {
        for n in [0, 5, 6, 12, 80, 2048] {
            let t = Track::new(height, n, 24);
            let last = n.saturating_sub(VISIBLE);
            assert_eq!(t.top(0), 0);
            assert_eq!(t.top(last), t.travel);
            assert_eq!(t.row(-40), 0);
            assert_eq!(t.row(height + 40), last);
            assert!(height - t.travel >= 24);
            for row in 0..last {
                assert!(t.top(row) <= t.top(row + 1));
            }
        }
    }
}
