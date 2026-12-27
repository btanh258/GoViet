//! Present each finished region in one copy. Only a small item bitmap
//! survives between paints, never a window-sized surface.
use super::*;

struct Surface {
    dc: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    width: i32,
    height: i32,
}

impl Surface {
    unsafe fn new(target: HDC, width: i32, height: i32) -> Option<Self> {
        let dc = CreateCompatibleDC(target);
        if dc.is_null() {
            return None;
        }
        let bmp = CreateCompatibleBitmap(target, width, height);
        if bmp.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bmp);
        if old.is_null() {
            DeleteObject(bmp);
            DeleteDC(dc);
            return None;
        }
        Some(Self {
            dc,
            bmp,
            old,
            width,
            height,
        })
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}

thread_local! {
    static ITEM: Cell<Option<Surface>> = const { Cell::new(None) };
}
pub(crate) fn discard() {
    ITEM.set(None);
}

unsafe fn buffered(dc: HDC, r: RECT, reuse: bool, draw: impl Fn(HDC)) {
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 || RectVisible(dc, &r) == 0 {
        return;
    }
    // Take ownership before drawing, as native calls may re-enter WM_DRAWITEM.
    let reuse = reuse && w <= px(340) && h <= px(80);
    let mut slot = if reuse { ITEM.take() } else { None };
    if !slot.as_ref().is_some_and(|s| s.width >= w && s.height >= h) {
        let (width, height) = slot
            .as_ref()
            .map_or((w, h), |s| (w.max(s.width), h.max(s.height)));
        slot = Surface::new(dc, width, height);
    }
    let Some(surface) = slot else {
        return draw(dc);
    };
    let mem = surface.dc;
    let save = SaveDC(mem);
    if save == 0
        || SetViewportOrgEx(mem, -r.left, -r.top, null_mut()) == 0
        || IntersectClipRect(mem, r.left, r.top, r.right, r.bottom) <= NULLREGION
    {
        return draw(dc);
    }
    draw(mem);
    let copied = BitBlt(dc, r.left, r.top, w, h, mem, r.left, r.top, SRCCOPY);
    if RestoreDC(mem, save) != 0 && reuse && copied != 0 {
        ITEM.set(Some(surface));
    }
    if copied == 0 {
        draw(dc);
    }
}

pub(crate) unsafe fn item(b: &DRAWITEMSTRUCT, draw: impl Fn(&DRAWITEMSTRUCT)) {
    buffered(b.hDC, b.rcItem, true, |dc| {
        draw(&DRAWITEMSTRUCT { hDC: dc, ..*b })
    });
}

pub(crate) unsafe fn page(dc: HDC, r: RECT) {
    // The draft already presents its own composed pixels on fade ticks.
    let frame = area(22, 166, 556, 200);
    if panels::PAGE.get() == HOME
        && fade::draft_visible()
        && r.left >= frame.left
        && r.top >= frame.top
        && r.right <= frame.right
        && r.bottom <= frame.bottom
    {
        scenery::paint_frame(dc);
        return;
    }
    // The hover rectangle is fully inside the white table, including the last
    // row. Respect the destination's clip if two distant rows changed together.
    let rows = area(30, 230, 526, 28 * options::VISIBLE as i32 - 1);
    if panels::PAGE.get() == EXPANSIONS
        && options::count() != 0
        && r.left >= rows.left
        && r.right <= rows.right
        && r.top >= rows.top
        && r.bottom <= rows.bottom
    {
        buffered(dc, r, false, |target| {
            fill(target, r, WHITE);
            expansion_rows(target);
        });
        return;
    }
    buffered(dc, r, false, |target| {
        // An icon and a hint can invalidate two small disjoint rectangles.
        // Their bounding box alone would also repaint the scenery in between.
        if target != dc {
            for art in [area(140, 0, 460, 76), frame] {
                if RectVisible(dc, &art) == 0 {
                    ExcludeClipRect(target, art.left, art.top, art.right, art.bottom);
                }
            }
        }
        paint(target);
    });
}

#[test]
fn partial_page_matches_direct_paint_and_leaves_header_intact() {
    unsafe {
        let h = create();
        assist::FLAGS.set(settings::BLOSSOM);
        crate::tests::bitmap(px(600), px(594), "target/partial-paint.bmp", |dc| {
            for id in [OPTIONS, panels::INPUT, GUIDE, EXPANSIONS, HOME] {
                command(h, id);
                paint(dc);
                let body = area(0, 108, 600, 486);
                let sample = || {
                    let mut colors = Vec::new();
                    for y in (body.top..body.bottom).step_by(19) {
                        for x in (0..body.right).step_by(23) {
                            colors.push(GetPixel(dc, x, y));
                        }
                    }
                    colors
                };
                let expected = sample();
                let header = GetPixel(dc, px(45), px(28));
                fill(dc, body, 0x19ee57);
                page(dc, body);
                assert_eq!(GetPixel(dc, px(45), px(28)), header);
                let actual = sample();
                let mismatch = expected.iter().zip(&actual).position(|(a, b)| a != b);
                assert_eq!(mismatch, None, "page {id}");
            }
        });
        DestroyWindow(h);
        assert!(ITEM.take().is_none());
    }
}
