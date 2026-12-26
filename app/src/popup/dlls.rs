use super::*;

pub(crate) struct DllList {
    pub disk: [String; 2],
    pub advice: &'static str,
    pub incomplete: bool,
    pub apps: Vec<(bool, String, String)>,
}

pub(super) const TOP: i32 = 190;
pub(super) const ROW: i32 = 32;
const FOOT: i32 = 90;
const MAX_ROWS: i32 = 9;
const COLUMNS: [(i32, i32); 3] = [(37, 219), (264, 80), (348, 91)];

impl DllList {
    pub(super) fn height(&self, available: i32) -> i32 {
        let count = (self.apps.len() as i32).clamp(1, MAX_ROWS);
        TOP + FOOT + ROW * count.min(((available - TOP - FOOT) / ROW).max(1))
    }
    pub(super) fn list_height(height: i32) -> i32 {
        height - TOP - FOOT
    }
    pub(super) unsafe fn paint(&self, dc: HDC, height: i32) {
        let version = format!("Gõ Việt {}", env!("CARGO_PKG_VERSION"));
        text(
            dc,
            &version,
            area(300, 19, 166, 40),
            14,
            false,
            MUTED,
            DT_RIGHT,
        );
        text(
            dc,
            ui("Đã cài", "Installed"),
            area(26, 69, 98, 23),
            14,
            true,
            MUTED,
            0,
        );
        for (i, arch) in ["32-bit", "64-bit"].iter().enumerate() {
            let x = 154 + i as i32 * 168;
            text(dc, arch, area(x, 69, 53, 23), 14, false, MUTED, 0);
            text(
                dc,
                &self.disk[i],
                area(x + 56, 69, 88, 23),
                15,
                true,
                INK,
                0,
            );
        }
        view::wrap(dc, self.advice, area(26, 99, 440, 56), 14, false, INK);
        for (label, (x, w)) in [
            ui("Ứng dụng", "App"),
            ui("Phiên bản", "Version"),
            ui("Trạng thái", "Status"),
        ]
        .into_iter()
        .zip(COLUMNS)
        {
            text(dc, label, area(x, 155, w, 27), 14, true, MUTED, 0);
        }
        let h = Self::list_height(height);
        rounded(dc, area(25, TOP - 5, 442, h + 10), WHITE, LINE, 8);
        if self.apps.is_empty() {
            text(
                dc,
                ui(
                    "Chưa tìm thấy ứng dụng giữ DLL.",
                    "No apps holding DLLs found.",
                ),
                area(30, TOP, 432, h),
                14,
                false,
                MUTED,
                DT_CENTER,
            );
        }
        let total = self.apps.len();
        let old = self.apps.iter().take_while(|row| !row.0).count();
        let footer = if self.incomplete {
            ui(
                "Danh sách có thể chưa đầy đủ",
                "This list may be incomplete",
            )
            .to_owned()
        } else {
            ui_format!(
                "{total} mục   ·   {old} dùng bản cũ",
                "{total} entries   ·   {old} using older DLLs"
            )
        };
        text(
            dc,
            &footer,
            area(26, height - 57, 296, 36),
            14,
            false,
            MUTED,
            DT_END_ELLIPSIS,
        );
    }

    pub(super) unsafe fn attach(&self, h: HWND, list: HWND, height: i32) {
        let list_height = Self::list_height(height);
        let rows = list_height / ROW;
        // Use whole native rows even at fractional display scales.
        let item = px(ROW);
        SetWindowPos(
            list,
            null_mut(),
            0,
            0,
            px(432),
            rows * item,
            SWP_NOMOVE | SWP_NOACTIVATE | SWP_NOZORDER,
        );
        SendMessageW(list, LB_SETITEMHEIGHT, 0, item as isize);
        for (current, version, name) in &self.apps {
            let label = format!("{}   {}   {}", name, version, status(*current));
            SendMessageW(list, LB_ADDSTRING, 0, wide(&label).as_ptr() as isize);
        }
        files::attach_at(h, list, TOP, list_height);
        files::layout(h);
    }
    pub(super) unsafe fn draw_row(&self, b: &DRAWITEMSTRUCT) {
        let Some((current, version, name)) = self.apps.get(b.itemID as usize) else {
            return;
        };
        let dc = b.hDC;
        let r = b.rcItem;
        let focused = b.itemState & (ODS_SELECTED | ODS_FOCUS) != 0;
        fill(dc, r, if focused { 0xeeefe0 } else { WHITE });
        if b.itemID != 0 {
            fill(
                dc,
                RECT {
                    top: r.top,
                    bottom: r.top + 1,
                    left: r.left + px(7),
                    right: r.right - px(7),
                },
                LINE,
            );
        }
        let tint = if *current {
            TEAL
        } else if view::dark() {
            0x80c1fa
        } else {
            0x14509a
        };
        for (i, (label, (x, w))) in [name.as_str(), version.as_str(), status(*current)]
            .into_iter()
            .zip(COLUMNS)
            .enumerate()
        {
            let mut rect = r;
            rect.left = px(x - 30);
            rect.right = px(x - 30 + w);
            text(
                dc,
                label,
                rect,
                if i == 0 { 15 } else { 14 },
                i == 2,
                [INK, MUTED, tint][i],
                DT_END_ELLIPSIS,
            );
        }
    }
}
fn status(current: bool) -> &'static str {
    if current {
        ui("Hiện tại", "Current")
    } else {
        ui("Bản cũ", "Older")
    }
}

#[cfg(test)]
impl DllList {
    pub(super) unsafe fn test_scroll(&self, h: HWND) {
        let list = GetDlgItem(h, LIST);
        let bar = GetDlgItem(h, BAR);
        assert!(GetDlgItem(h, IDCANCEL).is_null());
        if self.apps.is_empty() {
            assert!(list.is_null() && bar.is_null());
            return;
        }
        assert_eq!(
            SendMessageW(list, LB_GETCOUNT, 0, 0) as usize,
            self.apps.len()
        );
        let mut rect = RECT::default();
        GetClientRect(list, &mut rect);
        let page = (rect.bottom / px(ROW)) as usize;
        assert!(page > 0);
        let last = self.apps.len().saturating_sub(page);
        assert_eq!(
            GetWindowLongW(bar, GWL_STYLE) as u32 & WS_VISIBLE != 0,
            last > 0
        );
        if last == 0 {
            return;
        }
        let top = || SendMessageW(list, LB_GETTOPINDEX, 0, 0) as usize;
        let half = (-60i16 as u16 as usize) << 16;
        SendMessageW(list, WM_MOUSEWHEEL, half, 0);
        assert_eq!(top(), 0);
        SendMessageW(bar, WM_MOUSEWHEEL, half, 0);
        assert_eq!(top(), 1);
        assert_eq!(GetScrollPos(bar, SB_CTL), 1);
        SendMessageW(h, scrollbar::MOVE_TO, usize::MAX, bar as isize);
        assert_eq!(top(), last);
        SendMessageW(list, LB_SETCURSEL, 0, 0);
        SendMessageW(list, WM_KEYDOWN, VK_END as usize, 0);
        assert_eq!(
            SendMessageW(list, LB_GETCURSEL, 0, 0) as usize,
            self.apps.len() - 1
        );
        assert_eq!(GetScrollPos(bar, SB_CTL) as usize, top());
        SendMessageW(list, WM_KEYDOWN, VK_HOME as usize, 0);
        assert_eq!(top(), 0);
        let point = |y: i32| ((y as isize) << 16) | px(8) as isize;
        SendMessageW(bar, WM_LBUTTONDOWN, 1, point(2));
        SendMessageW(bar, WM_MOUSEMOVE, 1, point(rect.bottom + 10));
        SendMessageW(bar, WM_LBUTTONUP, 0, point(rect.bottom + 10));
        assert_eq!(top(), last);
        assert_ne!(GetCapture(), bar);
        SendMessageW(bar, WM_MOUSELEAVE, 0, 0);
        files::move_to(h, 0);
        assert_eq!(GetScrollPos(bar, SB_CTL), 0);
    }
}
#[test]
fn dlls_scroll_without_paging() {
    let flags = assist::FLAGS.get();
    for (n, lang) in [
        (0, 0),
        (3, 0),
        (9, 0),
        (10, 0),
        (21, telex::smart::UI_EN),
        (23, telex::smart::DARK),
    ] {
        assist::FLAGS.set(lang);
        let v = env!("CARGO_PKG_VERSION");
        let names = [
            "Calculator",
            "Chat",
            "Editor",
            "File Manager",
            "Mail",
            "Microsoft.Office.Desktop.PowerPoint",
            "Notepad",
            "Photos",
            "Terminal",
            "Windows Search",
        ];
        let list=DllList{
            disk:[v.into(),v.into()],
            advice:ui("Lưu công việc rồi mở lại ứng dụng giữ DLL cũ. Với ứng dụng nền, bạn có thể đăng xuất rồi đăng nhập lại.","Save your work and reopen apps holding old DLLs. For background apps, sign out and back in."),
            incomplete:false,
            apps:(0..n).map(|i|{
                let current=i>=6;
                (current,if current {v}else{"1.7.8"}.into(),names.get(i).map_or_else(||format!("Window {i}"),|s|s.to_string()))
            }).collect(),
        };
        assert!(list.height(420) <= 420);
        unsafe {
            super::dlls(null_mut(), list);
        }
    }
    assist::FLAGS.set(flags);
}
