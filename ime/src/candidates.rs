use super::*;
#[path = "../../flyout.rs"]
mod flyout;
use windows::Win32::UI::WindowsAndMessaging::*;
pub(super) struct Candidates {
    owner: HWND,
    point: RECT,
    anchor: ITfRange,
    options: Vec<smart::Edit>,
}
impl Candidates {
    pub(super) unsafe fn new(
        ctx: &ITfContext,
        ec: u32,
        caret: &ITfRange,
        options: &[smart::Edit],
    ) -> Result<Self> {
        let view = ctx.GetActiveView()?;
        let mut point = RECT::default();
        let mut clipped = FALSE;
        view.GetTextExt(ec, caret, &mut point, &mut clipped)?;
        let owner = view.GetWnd()?;
        if clipped.as_bool()
            || point.bottom <= point.top
            || owner.0.is_null()
            || GetAncestor(owner, GA_ROOT) != GetForegroundWindow()
        {
            return Err(E_FAIL.into());
        }
        Ok(Self {
            owner,
            point,
            anchor: caret.Clone()?,
            options: options.to_vec(),
        })
    }
    pub(super) unsafe fn pick(self) -> Option<(ITfRange, smart::Edit)> {
        let keys = shortcuts::read();
        let items: Vec<_> = self
            .options
            .iter()
            .enumerate()
            .map(|(i, op)| (op.new.as_str(), keys[shortcuts::MENU + i]))
            .collect();
        let chosen = flyout::choose(self.owner.0, self.point.left, self.point.bottom + 3, &items)?;
        if GetAncestor(self.owner, GA_ROOT) != GetForegroundWindow() {
            return None;
        }
        self.options
            .into_iter()
            .nth(chosen)
            .map(|op| (self.anchor, op))
    }
}
