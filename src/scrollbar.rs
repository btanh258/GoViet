//! Shared vertical scrollbar. Keep native scroll information for accessibility.
use super::*;

#[derive(Clone, Copy)]
struct Track {
    height: i32,
    travel: i32,
    last: i32,
    page: usize,
    row: usize,
}
impl Track {
    fn new(height: i32, rows: usize, page: usize, row: usize, minimum: i32) -> Self {
        let page = page.max(1);
        let last = rows.saturating_sub(page) as i32;
        let height = height.max(0);
        let thumb = (height * page as i32 / rows.max(page) as i32)
            .max(minimum)
            .min(height);
        Self {
            height,
            travel: height - thumb,
            last,
            page,
            row: row.min(last as usize),
        }
    }
    fn top(self, row: usize) -> i32 {
        ((row as i64 * self.travel as i64 + (self.last / 2) as i64) / self.last.max(1) as i64)
            as i32
    }
    fn row(self, y: i32) -> usize {
        ((y.clamp(0, self.travel) as i64 * self.last as i64 + (self.travel / 2) as i64)
            / self.travel.max(1) as i64) as usize
    }
}

#[derive(Clone, Copy)]
struct Drag {
    owner: HWND,
    grab: i32,
    top: i32,
}
thread_local! {
    static HOVER:Cell<HWND>=const{Cell::new(null_mut())};
    static DRAG:Cell<Option<Drag>>=const{Cell::new(None)};
}
pub const MOVE_TO: u32 = WM_APP + 74;

pub unsafe fn update(bar: HWND, rows: usize, page: usize, row: usize) {
    let info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as _,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS | SIF_DISABLENOSCROLL,
        nMax: rows.saturating_sub(1) as i32,
        nPage: page as u32,
        nPos: row as i32,
        ..Default::default()
    };
    SetScrollInfo(bar, SB_CTL, &info, 0);
    InvalidateRect(bar, null(), 0);
}
pub unsafe fn create(h: HWND, id: i32, x: i32, y: i32, height: i32) {
    let bar = CreateWindowExW(
        0,
        w!("SCROLLBAR"),
        w!(""),
        WS_CHILD | SBS_VERT as u32,
        view::px(x),
        view::px(y),
        view::px(17),
        view::px(height),
        h,
        id as HMENU,
        GetModuleHandleW(null()),
        null(),
    );
    SetWindowSubclass(bar, Some(proc), 1, 0);
}

// Leave word wrap, selection and the text buffer in the native EDIT.
// Cache just the line range and avoid repainting for every keystroke.
thread_local! {
    static RANGE: Cell<(usize,usize,usize)> = const { Cell::new((0,0,0)) };
    static LINE_METRICS: Cell<(i32,i32)> = const { Cell::new((0,0)) };
    static WHEEL: Cell<i32> = const { Cell::new(0) };
}
// First pixel below the native text and caret, relative to the EDIT.
pub fn draft_clearance() -> i32 {
    let (top, height) = LINE_METRICS.get();
    let lines = RANGE.get().0.clamp(1, 10) as i32;
    top + lines * (if height > 0 { height } else { view::px(28) }) + view::px(3)
}
pub fn editor_overflows() -> bool {
    let (lines, page, _) = RANGE.get();
    lines > page
}
pub unsafe fn editor_setup(h: HWND, edit: HWND) {
    create(h, EDIT_BAR, 550, 179, 174);
    remeasure(edit);
}
pub unsafe fn remeasure(edit: HWND) {
    let mut rect = RECT::default();
    SendMessageW(edit, EM_GETRECT, 0, &mut rect as *mut _ as isize);
    let dc = GetDC(edit);
    let font = SelectObject(dc, SendMessageW(edit, WM_GETFONT, 0, 0) as HGDIOBJ);
    let mut tm = TEXTMETRICW::default();
    GetTextMetricsW(dc, &mut tm);
    SelectObject(dc, font);
    ReleaseDC(edit, dc);
    let page = ((rect.bottom - rect.top) / tm.tmHeight.max(1)).max(1) as usize;
    LINE_METRICS.set((rect.top, tm.tmHeight));
    let was_overflow = editor_overflows();
    RANGE.set((if was_overflow { usize::MAX } else { 0 }, page, usize::MAX));
    WHEEL.set(0);
    editor_sync(edit);
}
pub unsafe fn editor_sync(edit: HWND) {
    let (old, page, pos) = RANGE.get();
    let lines = SendMessageW(edit, EM_GETLINECOUNT, 0, 0) as usize;
    view::fade::draft_changed(edit, lines <= 1 && GetWindowTextLengthW(edit) == 0);
    let top = SendMessageW(edit, EM_GETFIRSTVISIBLELINE, 0, 0) as usize;
    if (old, pos) == (lines, top) {
        return;
    }
    RANGE.set((lines, page, top));
    if old != lines && panels::PAGE.get() == HOME && view::fade::draft_visible() {
        InvalidateRect(GetParent(edit), &view::area(22, 166, 556, 200), 0);
        InvalidateRect(edit, null(), 1);
    }
    let bar = GetDlgItem(GetParent(edit), EDIT_BAR);
    if lines > page {
        update(bar, lines, page, top);
    }
    if (old > page) != (lines > page) && panels::PAGE.get() == HOME {
        ShowWindow(bar, if lines > page { SW_SHOWNA } else { SW_HIDE });
    }
}
pub unsafe fn editor_move(h: HWND, row: usize) {
    let edit = GetDlgItem(h, EDIT);
    let (lines, page, _) = RANGE.get();
    let top = SendMessageW(edit, EM_GETFIRSTVISIBLELINE, 0, 0);
    let delta = row.min(lines.saturating_sub(page)) as isize - top;
    if delta != 0 {
        SendMessageW(edit, EM_LINESCROLL, 0, delta);
    }
}
pub unsafe fn editor_wheel(h: HWND, w: usize) {
    let (lines, page, top) = RANGE.get();
    if lines <= page {
        return;
    }
    let delta = (w >> 16) as i16 as i32 + WHEEL.get();
    WHEEL.set(delta % 120);
    let ticks = delta / 120;
    if ticks == 0 {
        return;
    }
    let mut step = 3u32;
    SystemParametersInfoW(
        SPI_GETWHEELSCROLLLINES,
        0,
        (&mut step as *mut u32).cast(),
        0,
    );
    let target = top as i32 - ticks * (step as usize).min(page) as i32;
    editor_move(h, target.max(0) as usize);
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

// The same palette drives the editor, expansions and file picker.
fn colors(hot: bool, dragging: bool) -> (u32, u32, u32) {
    let rgb = |c: u32| c.swap_bytes() >> 8;
    let panel = rgb(view::surface(view::WHITE));
    let accent = rgb(view::ink(view::TEAL));
    let track = view::blend(panel, rgb(view::surface(view::LINE)), 0.52);
    let thumb = if dragging {
        rgb(view::surface(0x474c00))
    } else if hot {
        accent
    } else {
        view::blend(panel, accent, 0.80)
    };
    (panel, track, thumb)
}
unsafe fn paint(bar: HWND, dc: HDC, rect: RECT, track: Track) {
    let drag = DRAG.get().filter(|d| d.owner == bar);
    let hot = HOVER.get() == bar || drag.is_some();
    let (stride, height) = (rect.right, track.height);
    if stride <= 0 || height <= 0 {
        return;
    }
    let width = view::px(if hot { 8 } else { 6 }).min(stride).min(height) as usize;
    let top = drag
        .map_or_else(|| track.top(track.row), |d| d.top)
        .clamp(0, track.travel);
    let (panel, rail, color) = colors(hot, drag.is_some());
    let mut pixels = vec![panel; (stride * height) as usize];
    capsule(
        &mut pixels,
        stride as usize,
        width,
        0,
        height as usize,
        rail,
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
    let parent = GetParent(bar);
    if msg == WM_MOUSEWHEEL {
        return SendMessageW(parent, msg, w, l);
    }
    if !matches!(
        msg,
        WM_PAINT
            | WM_PRINTCLIENT
            | WM_LBUTTONDOWN
            | WM_LBUTTONDBLCLK
            | WM_MOUSEMOVE
            | WM_MOUSELEAVE
            | WM_LBUTTONUP
            | WM_CAPTURECHANGED
            | WM_CANCELMODE
            | WM_DESTROY
            | WM_SHOWWINDOW
            | WM_ERASEBKGND
    ) {
        return DefSubclassProc(bar, msg, w, l);
    }
    let mut rect = RECT::default();
    GetClientRect(bar, &mut rect);
    let mut info = SCROLLINFO {
        cbSize: size_of::<SCROLLINFO>() as _,
        fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
        ..Default::default()
    };
    GetScrollInfo(bar, SB_CTL, &mut info);
    let track = Track::new(
        rect.bottom,
        info.nMax as usize + 1,
        info.nPage as usize,
        info.nPos as usize,
        view::px(24),
    );
    let move_to = |row: usize| {
        SendMessageW(parent, MOVE_TO, row.min(track.last as usize), bar as isize);
    };
    let y = (l >> 16) as i16 as i32;
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(bar, &mut ps);
            paint(bar, dc, rect, track);
            EndPaint(bar, &ps);
        }
        WM_PRINTCLIENT => paint(bar, w as HDC, rect, track),
        WM_ERASEBKGND => return 1,

        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let top = track.top(track.row);
            if y < top {
                move_to(track.row.saturating_sub(track.page));
            } else if y >= top + track.height - track.travel {
                move_to(track.row + track.page);
            } else {
                SetCapture(bar);
                if GetCapture() == bar {
                    DRAG.set(Some(Drag {
                        owner: bar,
                        grab: y - top,
                        top,
                    }));
                    InvalidateRect(bar, null(), 0);
                }
            }
        }
        WM_MOUSEMOVE => {
            if HOVER.replace(bar) != bar {
                let mut request = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: bar,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut request);
                InvalidateRect(bar, null(), 0);
            }
            if let Some(mut drag) = DRAG.get().filter(|d| d.owner == bar) {
                drag.top = (y - drag.grab).clamp(0, track.travel);
                DRAG.set(Some(drag));
                move_to(track.row(drag.top));
                InvalidateRect(bar, null(), 0);
            }
        }
        WM_MOUSELEAVE => {
            if HOVER.get() == bar {
                HOVER.set(null_mut());
            }
            InvalidateRect(bar, null(), 0);
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE | WM_DESTROY | WM_SHOWWINDOW
            if msg != WM_SHOWWINDOW || w == 0 =>
        {
            if DRAG.get().is_some_and(|d| d.owner == bar) {
                DRAG.set(None);
            }
            if HOVER.get() == bar
                && (!matches!(msg, WM_LBUTTONUP | WM_CAPTURECHANGED)
                    || (msg == WM_LBUTTONUP && !(0..rect.bottom).contains(&y)))
            {
                HOVER.set(null_mut());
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
        for (page, n) in [
            (5, 0),
            (5, 5),
            (5, 6),
            (5, 12),
            (5, 80),
            (5, 2048),
            (10, 37),
            (10, 100_000),
        ] {
            let t = Track::new(height, n, page, 0, 24);
            let last = n.saturating_sub(page);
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

#[test]
fn all_themes_color_the_track_and_thumb() {
    let saved = assist::FLAGS.get();
    unsafe {
        crate::tests::bitmap(496, 336, "target/scroll-themes.bmp", |dc| {
            for (i, &style) in settings::STYLES[1..].iter().enumerate() {
                for (row, mode) in [0, telex::smart::DARK].into_iter().enumerate() {
                    assist::FLAGS.set(style | mode);
                    let p = view::palette().unwrap();
                    let (x, y) = (i as i32 * 82 + 2, row as i32 * 168);
                    SetDCBrushColor(dc, p.panel);
                    FillRect(
                        dc,
                        &RECT {
                            left: x - 2,
                            top: y,
                            right: x + 82,
                            bottom: y + 168,
                        },
                        GetStockObject(DC_BRUSH),
                    );
                    view::text(
                        dc,
                        ["Tết", "Hoa ban", "Biển", "Thu", "Trung thu", "Giáng sinh"][i],
                        RECT {
                            left: x,
                            top: y,
                            right: x + 80,
                            bottom: y + 34,
                        },
                        13,
                        true,
                        view::INK,
                        DT_CENTER,
                    );
                    let rgb = |c: u32| c.swap_bytes() >> 8;
                    for (j, (hot, drag)) in [(false, false), (true, false), (true, true)]
                        .into_iter()
                        .enumerate()
                    {
                        let (panel, rail, thumb) = colors(hot, drag);
                        assert_eq!(panel, rgb(p.panel));
                        assert_ne!(rail, thumb);
                        assert_ne!(rail, panel);
                        if j == 1 {
                            assert_eq!(thumb, rgb(p.accent));
                        }
                        let mut pixels = vec![panel; 14 * 120];
                        let width = if hot { 8 } else { 6 };
                        capsule(&mut pixels, 14, width, 0, 120, rail);
                        capsule(&mut pixels, 14, width, 28, 52, thumb);
                        view::blit(dc, x + 10 + 22 * j as i32, y + 36, 14, 120, &pixels);
                    }
                }
            }
        });
    }
    assist::FLAGS.set(saved);
}
