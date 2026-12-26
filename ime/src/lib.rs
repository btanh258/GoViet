#![allow(non_snake_case)]
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    mem::ManuallyDrop,
    sync::atomic::{AtomicI32, Ordering::SeqCst},
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        System::Com::*,
        UI::{Input::KeyboardAndMouse::*, TextServices::*},
    },
};
mod registration;
#[path = "../../settings.rs"]
mod settings;
#[path = "../../shortcuts.rs"]
mod shortcuts;
use telex::smart;
mod candidates;
const CLSID: GUID = GUID::from_u128(0x5b306678_4e62_4dd9_b1f3_3e80a3ef8c6c);
const PROFILE: GUID = GUID::from_u128(0x39f058a4_287a_40ee_a40a_25c07d182626);
static LIVE: AtomicI32 = AtomicI32::new(0);
struct Lifetime;
impl Default for Lifetime {
    fn default() -> Self {
        LIVE.fetch_add(1, SeqCst);
        Self
    }
}
impl Drop for Lifetime {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, SeqCst);
    }
}
#[implement(IClassFactory)]
#[derive(Default)]
struct Factory {
    _life: Lifetime,
}
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        pp: *mut *mut c_void,
    ) -> Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        if iid.is_null() || pp.is_null() {
            return Err(E_POINTER.into());
        }
        let svc: ITfTextInputProcessorEx = Service::default().into();
        unsafe { svc.query(iid, pp).ok() }
    }
    fn LockServer(&self, lock: BOOL) -> Result<()> {
        LIVE.fetch_add(if lock.as_bool() { 1 } else { -1 }, SeqCst);
        Ok(())
    }
}
#[no_mangle]
unsafe extern "system" fn DllGetClassObject(
    cls: *const GUID,
    iid: *const GUID,
    pp: *mut *mut c_void,
) -> HRESULT {
    if cls.is_null() || iid.is_null() || pp.is_null() {
        return E_POINTER;
    }
    *pp = std::ptr::null_mut();
    if *cls != CLSID {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let f: IClassFactory = Factory::default().into();
    f.query(iid, pp)
}
#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    if LIVE.load(SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

// Direct ranges keep Telex/VNI history private to the service. The host can
// submit the visible text immediately, even before Space or a focus change.
#[derive(Clone)]
enum Span {
    Direct(ITfRange),
    Composing(ITfComposition),
}
impl Span {
    unsafe fn range(&self) -> Result<ITfRange> {
        match self {
            Self::Direct(range) => Ok(range.clone()),
            Self::Composing(comp) => comp.GetRange(),
        }
    }
    unsafe fn slide(&self, ec: u32, range: &ITfRange) -> bool {
        match self {
            Self::Direct(_) => true, // ShiftStart already moved the shared range.
            Self::Composing(comp) => comp.ShiftStart(ec, range).is_ok(),
        }
    }
}
#[derive(Clone)]
struct Active {
    ctx: ITfContext,
    span: Span,
    word: telex::Word,
}
struct Undo {
    caret: ITfRange,
    inserted: String,
    original: String,
}
#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfCompositionSink,
    ITfEditSession
)]
#[derive(Default)]
struct Service {
    _life: Lifetime,
    id: Cell<u32>,
    keys: RefCell<Option<ITfKeystrokeMgr>>,
    active: RefCell<Option<Active>>,
    undo: RefCell<Option<Undo>>,
    menu: RefCell<Option<candidates::Candidates>>,
    choice: RefCell<Option<(ITfRange, smart::Edit)>>,
    allow_ui: Cell<bool>,
    tracking: Cell<bool>,
    mode_tap: shortcuts::AltShift,
    // Set only for the duration of a synchronous edit session.
    request: RefCell<Option<(ITfContext, char, u32)>>,
    handled: Cell<bool>,
    #[cfg(test)]
    reject_direct: bool,
}
impl ITfTextInputProcessor_Impl for Service_Impl {
    fn Activate(&self, tm: Ref<ITfThreadMgr>, tid: u32) -> Result<()> {
        self.ActivateEx(tm, tid, 0)
    }
    fn Deactivate(&self) -> Result<()> {
        self.undo.take();
        self.commit();
        self.active.take();
        settings::clear_input_cache();
        let keys = self.keys.take();
        if let Some(k) = keys {
            unsafe {
                k.UnadviseKeyEventSink(self.id.get())?;
            }
        }
        Ok(())
    }
}
impl ITfTextInputProcessorEx_Impl for Service_Impl {
    fn ActivateEx(&self, tm: Ref<ITfThreadMgr>, tid: u32, flags: u32) -> Result<()> {
        if flags & TF_TMF_SECUREMODE != 0 {
            return Ok(());
        }
        let keys: ITfKeystrokeMgr = tm.ok()?.cast()?;
        self.allow_ui
            .set(flags & (TF_TMF_UIELEMENTENABLEDONLY | TF_TMF_IMMERSIVEMODE) == 0);
        self.id.set(tid);
        unsafe {
            keys.AdviseKeyEventSink(tid, &self.to_interface::<ITfKeyEventSink>(), true)?;
        }
        self.keys.replace(Some(keys));
        Ok(())
    }
}
impl ITfCompositionSink_Impl for Service_Impl {
    fn OnCompositionTerminated(&self, _: u32, comp: Ref<ITfComposition>) -> Result<()> {
        let same = self.active.borrow().as_ref().is_some_and(
            |x| matches!(&x.span,Span::Composing(current) if Some(current)==comp.as_ref()),
        );
        if same {
            self.active.take();
        }
        Ok(())
    }
}
fn shell_surface(class: &[u16]) -> bool {
    ["Progman", "WorkerW", "SHELLDLL_DefView", "SysListView32"]
        .iter()
        .any(|s| class.iter().copied().eq(s.encode_utf16()))
}
fn desktop_target() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return true;
        }
        let mut buf = [0u16; 64];
        let len = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32) as usize;
        if !shell_surface(&buf[..len]) {
            return false;
        }
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(0, &mut info) == 0 || info.hwndFocus.is_null() {
            return true;
        }
        // F2 rename is an Edit child and must still receive Vietnamese input.
        let n = GetClassNameW(info.hwndFocus, buf.as_mut_ptr(), buf.len() as i32) as usize;
        shell_surface(&buf[..n])
    }
}
unsafe fn private(ctx: &ITfContext, ec: u32, caret: &ITfRange) -> bool {
    let Ok(prop) = ctx.GetAppProperty(&GUID_PROP_INPUTSCOPE) else {
        return false;
    };
    let Ok(v) = prop.GetValue(ec, caret) else {
        return false;
    };
    let Ok(scope) = IUnknown::try_from(&v).and_then(|v| v.cast::<ITfInputScope>()) else {
        return false;
    };
    let mut list = std::ptr::null_mut();
    let mut count = 0;
    if scope.GetInputScopes(&mut list, &mut count).is_err() {
        return true;
    }
    if list.is_null() {
        return false;
    }
    let deny = std::slice::from_raw_parts(list, count as usize)
        .iter()
        .any(|x| {
            matches!(
                *x,
                IS_PASSWORD
                    | IS_PRIVATE
                    | IS_NUMERIC_PASSWORD
                    | IS_NUMERIC_PIN
                    | IS_ALPHANUMERIC_PIN
                    | IS_ALPHANUMERIC_PIN_SET
            )
        });
    CoTaskMemFree(Some(list.cast()));
    deny
}
fn down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(key.0.into()) < 0 }
}
unsafe fn select_caret(ctx: &ITfContext, ec: u32, range: ITfRange) -> Result<()> {
    let mut after = [TF_SELECTION {
        range: ManuallyDrop::new(Some(range)),
        style: TF_SELECTIONSTYLE {
            ase: TF_AE_NONE,
            fInterimChar: FALSE,
        },
    }];
    let result = ctx.SetSelection(ec, &after);
    ManuallyDrop::drop(&mut after[0].range);
    result
}

// Keep the original TSF range intact. Hosts that cannot supply surrounding
// text still receive the key through normal composition.
unsafe fn nearby(
    caret: &ITfRange,
    ec: u32,
    ch: char,
    enabled: u32,
) -> Result<Option<telex::Revision>> {
    let mut left = [0; telex::LIMIT];
    let mut right = [0; telex::LIMIT];
    let (mut l, mut r, mut moved) = (0, 0, 0);
    let before = caret.Clone()?;
    let after = caret.Clone()?;
    before.ShiftStart(ec, -(telex::LIMIT as i32), &mut moved, std::ptr::null())?;
    before.GetText(ec, 0, &mut left, &mut l)?;
    if -moved != l as i32 {
        return Ok(None);
    }
    after.ShiftEnd(ec, telex::LIMIT as i32, &mut moved, std::ptr::null())?;
    after.GetText(ec, 0, &mut right, &mut r)?;
    if moved != r as i32 {
        return Ok(None);
    }
    Ok(telex::revise_mode(
        &left[..l as usize],
        &right[..r as usize],
        ch,
        enabled & smart::VNI != 0,
    ))
}
// Expand a fresh composition only at the end of an unchanged syllable.
unsafe fn extension_range(caret: &ITfRange, ec: u32, previous: &str) -> Result<Option<ITfRange>> {
    let mut moved = 0;
    let mut n = 0;
    let mut buffer = [0u16; telex::LIMIT];
    let after = caret.Clone()?;
    after.ShiftEnd(ec, 1, &mut moved, std::ptr::null())?;
    after.GetText(ec, 0, &mut buffer[..1], &mut n)?;
    if moved != n as i32
        || (n != 0 && char::from_u32(buffer[0] as u32).is_some_and(char::is_alphabetic))
    {
        return Ok(None);
    }
    let range = caret.Clone()?;
    let len = previous.encode_utf16().count() as i32;
    range.ShiftStart(ec, -len, &mut moved, std::ptr::null())?;
    range.GetText(ec, 0, &mut buffer, &mut n)?;
    Ok((moved == -len
        && previous
            .encode_utf16()
            .eq(buffer[..n as usize].iter().copied()))
    .then_some(range))
}

unsafe fn prefix(caret: &ITfRange, ec: u32) -> Result<Option<String>> {
    let mut left = [0; smart::CONTEXT];
    let mut right = [0; 1];
    let (mut n, mut moved) = (0, 0);
    let after = caret.Clone()?;
    after.ShiftEnd(ec, 1, &mut moved, std::ptr::null())?;
    after.GetText(ec, 0, &mut right, &mut n)?;
    if n != 0 && char::from_u32(right[0] as u32).is_some_and(char::is_alphabetic) {
        return Ok(None);
    }
    let before = caret.Clone()?;
    before.ShiftStart(ec, -(smart::CONTEXT as i32), &mut moved, std::ptr::null())?;
    before.GetText(ec, 0, &mut left, &mut n)?;
    if -moved != n as i32 {
        return Ok(None);
    }
    Ok(Some(String::from_utf16_lossy(&left[..n as usize])))
}
impl Service_Impl {
    unsafe fn substitute(
        &self,
        ctx: &ITfContext,
        ec: u32,
        caret: &ITfRange,
        old: &str,
        new: &str,
        remember: bool,
    ) -> Result<()> {
        let range = caret.Clone()?;
        let amount = old.encode_utf16().count() as i32;
        let mut moved = 0;
        range.ShiftStart(ec, -amount, &mut moved, std::ptr::null())?;
        if moved != -amount {
            return Ok(());
        }
        let mut actual = [0u16; smart::CONTEXT];
        let mut n = 0;
        range.GetText(ec, 0, &mut actual, &mut n)?;
        if !old.encode_utf16().eq(actual[..n as usize].iter().copied()) {
            return Ok(());
        }
        range.SetText(ec, 0, &new.encode_utf16().collect::<Vec<_>>())?;
        self.handled.set(true);
        range.Collapse(ec, TF_ANCHOR_END)?;
        if remember {
            self.undo.replace(Some(Undo {
                caret: range.Clone()?,
                inserted: new.to_owned(),
                original: old.to_owned(),
            }));
        }
        select_caret(ctx, ec, range)
    }
    unsafe fn revise(
        &self,
        ctx: &ITfContext,
        ec: u32,
        caret: &ITfRange,
        change: telex::Revision,
    ) -> Result<()> {
        let range = caret.Clone()?;
        let mut moved = 0;
        let left = change.left as i32;
        let right = change.right as i32;
        range.ShiftStart(ec, -left, &mut moved, std::ptr::null())?;
        if moved != -left {
            return Err(E_FAIL.into());
        }
        range.ShiftEnd(ec, right, &mut moved, std::ptr::null())?;
        if moved != right {
            return Err(E_FAIL.into());
        }
        let text: Vec<u16> = change.replacement.encode_utf16().collect();
        range.SetText(ec, 0, &text)?;
        self.handled.set(true);
        range.Collapse(ec, TF_ANCHOR_END)?;
        if right > 0 {
            range.ShiftStart(ec, -right, &mut moved, std::ptr::null())?;
            range.Collapse(ec, TF_ANCHOR_START)?;
        }
        select_caret(ctx, ec, range)
    }
    fn commit(&self) {
        let ctx = self
            .active
            .borrow()
            .as_ref()
            .and_then(|v| matches!(v.span, Span::Composing(_)).then(|| v.ctx.clone()));
        if let Some(c) = ctx {
            self.edit(&c, '\0', 0);
        } else {
            self.active.take();
        }
    }
    fn edit(&self, ctx: &ITfContext, key: char, flags: u32) -> bool {
        if self.request.borrow().is_some() {
            return false;
        }
        self.request.replace(Some((ctx.clone(), key, flags)));
        self.handled.set(false);
        let outcome = unsafe {
            ctx.RequestEditSession(
                self.id.get(),
                &self.to_interface::<ITfEditSession>(),
                TF_ES_SYNC | TF_ES_READWRITE,
            )
        };
        self.request.take();
        if !matches!(outcome, Ok(S_OK)) {
            self.active.take();
        }
        self.handled.get()
    }
    fn end(&self, ec: u32) {
        let old = self.active.take();
        if let Some(Active {
            span: Span::Composing(comp),
            ..
        }) = old
        {
            unsafe {
                let _ = comp.EndComposition(ec);
            }
        }
    }
    fn toggle_language(&self) -> bool {
        self.commit();
        self.undo.take();
        if !settings::write(settings::read() ^ smart::ENGLISH) {
            return false;
        }
        #[cfg(not(test))]
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_APP};
            if let Ok(h) = FindWindowW(w!("GoViet.Telex.1.7.3"), None) {
                let _ = PostMessageW(Some(h), WM_APP + 25, WPARAM(0), LPARAM(0));
            }
        }
        true
    }
    fn key(&self, k: usize, flags: &std::cell::OnceCell<u32>) -> Option<char> {
        if down(VK_LWIN) || down(VK_RWIN) || k > 255 {
            return None;
        }
        let ctrl = down(VK_CONTROL);
        let alt = down(VK_MENU);
        let shift = down(VK_SHIFT);
        // Normal letters and Space never load shortcut preferences.
        if !ctrl && !alt && matches!(k, 65..=90 | 32) {
            let upper = shift ^ (unsafe { GetKeyState(VK_CAPITAL.0.into()) } & 1 != 0);
            let ch = k as u8 as char;
            return Some(if upper { ch } else { ch.to_ascii_lowercase() });
        }
        if !ctrl && !alt {
            if let Some(digit) = telex::vni::digit(k, shift) {
                return (*flags.get_or_init(settings::read) & smart::VNI != 0).then_some(digit);
            }
        }
        if !ctrl && !alt && self.active.borrow().is_some() {
            if k == VK_RETURN.0 as usize {
                return Some('\r');
            }
            if let Some(symbol) = telex::typing::symbol(k, shift) {
                return Some(symbol);
            }
        }
        if !matches!(k,8|27|32|46|48..=57|65..=90|112..=123) {
            return None;
        }
        let chord = k as u16 | (ctrl as u16) << 8 | (shift as u16) << 9 | (alt as u16) << 10;
        shortcuts::engine(chord, &shortcuts::read())
    }
    fn wants(&self, c: &ITfContext, ch: Option<char>, flags: &std::cell::OnceCell<u32>) -> bool {
        if self.tracking.get() || self.request.borrow().is_some() {
            return false;
        }
        let changed = self.active.borrow().as_ref().is_some_and(|v| v.ctx != *c);
        if changed {
            self.commit();
        }
        let Some(ch) = ch else { return false };
        if !cfg!(test) && ch != '\u{2}' && desktop_target() {
            return false;
        }
        let enabled = *flags.get_or_init(settings::read);
        if ch != '\u{2}' && enabled & smart::ENGLISH != 0 {
            return false;
        }
        if ch == '\t' && enabled & smart::PREDICT == 0 {
            return false;
        }
        if (ch == ' ' || (ch == '\u{1b}' && enabled & smart::SELECT_ESC == 0))
            && self.active.borrow().is_none()
        {
            return false;
        }
        unsafe {
            if !c
                .GetStatus()
                .is_ok_and(|v| v.dwDynamicFlags & TF_SD_READONLY == 0)
            {
                return false;
            }
            if let Ok(mgr) = c.cast::<ITfCompartmentMgr>() {
                for guid in [
                    GUID_COMPARTMENT_EMPTYCONTEXT,
                    GUID_COMPARTMENT_KEYBOARD_DISABLED,
                ] {
                    if mgr
                        .GetCompartment(&guid)
                        .and_then(|p| p.GetValue())
                        .and_then(|v| i32::try_from(&v))
                        .is_ok_and(|n| n != 0)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
    unsafe fn direct_supported(&self, ctx: &ITfContext, ec: u32, range: &ITfRange) -> bool {
        let mut n = 0;
        ctx.GetStatus()
            .is_ok_and(|s| s.dwStaticFlags & TF_SS_TRANSITORY == 0)
            && range.GetText(ec, 0, &mut [0u16; 1], &mut n).is_ok()
    }
    unsafe fn compose(&self, ctx: &ITfContext, ec: u32, range: &ITfRange) -> Result<Span> {
        let mgr: ITfContextComposition = ctx.cast()?;
        mgr.StartComposition(ec, range, &self.to_interface::<ITfCompositionSink>())
            .map(Span::Composing)
    }
    unsafe fn update(&self, ec: u32, ctx: &ITfContext, mut ch: char, enabled: u32) -> Result<()> {
        if ch == '\0' {
            self.end(ec);
            return Ok(());
        }
        let mut selection = [TF_SELECTION::default()];
        let mut count = 0;
        ctx.GetSelection(ec, TF_DEFAULT_SELECTION, &mut selection, &mut count)?;
        let caret = ManuallyDrop::take(&mut selection[0].range).ok_or(E_FAIL)?;
        if count != 1 || private(ctx, ec, &caret) {
            self.undo.take();
            self.end(ec);
            return Ok(());
        }
        // Release the RefCell borrow before calling back into the host.
        // A word snapshot is needed only when sliding a full joined composition.
        let prior = self
            .active
            .borrow()
            .as_ref()
            .map(|a| (a.span.clone(), a.word.full().then(|| a.word.clone())));
        if let Some((span, full)) = prior {
            let pos = span.range()?;
            // The host can replace a selection without moving its end. Never
            // backspace stale composition text into the replacement.
            let direct = matches!(span, Span::Direct(_));
            let replaced = (direct || ch == '\u{8}') && {
                let mut units = [0u16; telex::LIMIT + 1];
                let mut n = 0;
                if pos.GetText(ec, 0, &mut units, &mut n).is_err() {
                    direct
                } else {
                    self.active.borrow().as_ref().is_some_and(|a| {
                        !a.word
                            .text
                            .encode_utf16()
                            .eq(units[..n as usize].iter().copied())
                    })
                }
            };
            if replaced
                || !caret.IsEmpty(ec)?.as_bool()
                || !caret.IsEqualStart(ec, &pos, TF_ANCHOR_END)?.as_bool()
            {
                self.end(ec);
            } else if let Some(mut word) = full {
                let skip = word.advance_joined(enabled) as i32;
                let mut moved = 0;
                if skip > 0
                    && pos
                        .ShiftStart(ec, skip, &mut moved, std::ptr::null())
                        .is_ok()
                    && moved == skip
                    && span.slide(ec, &pos)
                {
                    if let Some(active) = self.active.borrow_mut().as_mut() {
                        active.word = word;
                    }
                } else {
                    self.end(ec);
                }
            }
        }
        let empty = caret.IsEmpty(ec)?.as_bool();
        if ch == '\u{1b}' && enabled & smart::SELECT_ESC != 0 {
            if !empty {
                let mut buf = [0; telex::LIMIT + 1];
                let mut len = 0;
                caret.GetText(ec, 0, &mut buf, &mut len)?;
                if len as usize > telex::LIMIT {
                    return Ok(());
                }
                let old = String::from_utf16_lossy(&buf[..len as usize]);
                if let Some(new) = telex::typing::original(&old, enabled & smart::VNI != 0) {
                    let end = caret.Clone()?;
                    end.Collapse(ec, TF_ANCHOR_END)?;
                    return self.substitute(ctx, ec, &end, &old, &new, true);
                }
                return Ok(());
            }
            let raw = self
                .active
                .borrow()
                .as_ref()
                .map(|v| (v.word.text.clone(), v.word.raw().to_owned()));
            if let Some((old, new)) = raw {
                if old != new {
                    self.end(ec);
                    return self.substitute(ctx, ec, &caret, &old, &new, true);
                }
            }
        }
        if ch == '\u{1}' {
            let selected = self.choice.take();
            if let Some((anchor, op)) = selected {
                if empty && caret.IsEqualStart(ec, &anchor, TF_ANCHOR_START)?.as_bool() {
                    if ch == '\r' {
                        self.substitute(ctx, ec, &caret, &op.old, &op.new, false)?;
                        return Ok(());
                    }
                    self.substitute(ctx, ec, &caret, &op.old, &op.accept(), true)?;
                    if self.handled.get() {
                        settings::learn(&op.new, enabled);
                    }
                    return Ok(());
                }
            }
            return Ok(());
        }
        if telex::typing::delimiter(ch) {
            let allowed = ch == '\t'
                || self
                    .active
                    .borrow()
                    .as_ref()
                    .is_some_and(|a| a.word.can_correct());
            let abbreviation = if enabled & smart::ABBR != 0 && ch != '\t' {
                self.active
                    .borrow()
                    .as_ref()
                    .map(|v| (v.word.text.clone(), v.word.raw().to_owned()))
            } else {
                None
            };
            self.end(ec);
            if !allowed
                || !empty
                || (ch == ' ' && enabled & (smart::SPELL | smart::ACCENTS | smart::ABBR) == 0)
            {
                return Ok(());
            }
            if let Ok(Some(left)) = prefix(&caret, ec) {
                if let Some((word, raw)) = abbreviation {
                    if let Some((op, original)) =
                        settings::expansion(&left, &raw).filter(|(op, _)| op.old == word)
                    {
                        if ch == '\r' {
                            self.substitute(ctx, ec, &caret, &word, &op.new, false)?;
                            return Ok(());
                        }
                        self.substitute(ctx, ec, &caret, &word, &format!("{}{ch}", op.new), true)?;
                        if let Some(undo) = self.undo.borrow_mut().as_mut() {
                            undo.original = original;
                        }
                        return Ok(());
                    }
                }
                let edit = if ch == '\t' {
                    let options = settings::suggestions(&left, enabled);
                    if self.allow_ui.get() && !options.is_empty() {
                        if let Ok(menu) = candidates::Candidates::new(ctx, ec, &caret, &options) {
                            self.menu.replace(Some(menu));
                            self.handled.set(true);
                            return Ok(());
                        }
                    }
                    options.into_iter().next()
                } else {
                    if !matches!(ch, ' ' | '\r') {
                        return Ok(());
                    }
                    smart::correction(&left, enabled)
                };
                if let Some(op) = edit {
                    self.substitute(ctx, ec, &caret, &op.old, &op.accept(), true)?;
                    if ch == '\t' && self.handled.get() {
                        settings::learn(&op.new, enabled);
                    }
                    return Ok(());
                }
            }
            return Ok(());
        }
        if self.active.borrow().is_none() {
            if ch == '\u{8}' && empty {
                let undo = self.undo.take();
                if let Some(op) = undo {
                    if caret
                        .IsEqualStart(ec, &op.caret, TF_ANCHOR_START)
                        .is_ok_and(|same| same.as_bool())
                    {
                        self.substitute(ctx, ec, &caret, &op.inserted, &op.original, false)?;
                        if self.handled.get() {
                            return Ok(());
                        }
                    }
                }
                if let Ok(Some(change)) = nearby(&caret, ec, ch, enabled) {
                    return self.revise(ctx, ec, &caret, change);
                }
                return Ok(());
            }
            if telex::revision_key(ch, enabled & smart::VNI != 0) && caret.IsEmpty(ec)?.as_bool() {
                if let Ok(Some(change)) = nearby(&caret, ec, ch, enabled) {
                    return self.revise(ctx, ec, &caret, change);
                }
            }
            if !ch.is_ascii_alphabetic() {
                return Ok(());
            }
            let mut range = caret.clone();
            let mut word = telex::Word::default();
            let caps = ch.is_ascii_lowercase() && enabled & smart::CAPS != 0;
            let extend = empty && telex::Word::can_extend(ch);
            // Share the bounded left-context read with sentence capitalization.
            if caps || extend {
                let start = caret.Clone()?;
                start.Collapse(ec, TF_ANCHOR_START)?;
                let mut moved = 0;
                let mut buf = [0; smart::CONTEXT];
                let mut n = 0;
                if start
                    .ShiftStart(ec, -(smart::CONTEXT as i32), &mut moved, std::ptr::null())
                    .is_ok()
                    && start.GetText(ec, 0, &mut buf, &mut n).is_ok()
                    && n as i32 == -moved
                {
                    let left = String::from_utf16_lossy(&buf[..n as usize]);
                    if extend {
                        if let Some(previous) = telex::Word::resume(&left, ch) {
                            if let Ok(Some(expanded)) = extension_range(&caret, ec, &previous.text)
                            {
                                range = expanded;
                                word = previous;
                            }
                        }
                    }
                    if caps
                        && word.text.is_empty()
                        && telex::typing::sentence_at(
                            &left,
                            ctx.GetStart(ec)
                                .and_then(|origin| start.IsEqualStart(ec, &origin, TF_ANCHOR_START))
                                .is_ok_and(|v| v.as_bool()),
                        )
                    {
                        ch = ch.to_ascii_uppercase();
                    }
                }
            }
            let mut span = Span::Direct(range.clone());
            // A transitory document may only hold a single composition. There
            // is no durable range to revise after that composition ends.
            if !self.direct_supported(ctx, ec, &range) {
                span = self.compose(ctx, ec, &range)?;
            }
            self.active.replace(Some(Active {
                ctx: ctx.clone(),
                span,
                word,
            }));
        }
        let (span, text, common) = {
            let mut state = self.active.borrow_mut();
            let v = state.as_mut().ok_or(E_FAIL)?;
            let mut old = [0u16; telex::LIMIT];
            let mut len = 0;
            if matches!(v.span, Span::Direct(_)) {
                for (unit, c) in old.iter_mut().zip(v.word.text.encode_utf16()) {
                    *unit = c;
                    len += 1;
                }
            }
            v.word.press_configured(ch, enabled);
            let text = v.word.text.encode_utf16().collect::<Vec<_>>();
            let common = old[..len]
                .iter()
                .zip(&text)
                .take_while(|(x, y)| x == y)
                .count();
            (v.span.clone(), text, common)
        };
        let whole = span.range()?;
        // Insert ordinary letters at the caret. For a tone or correction,
        // rewrite only the changed suffix so earlier formatting survives.
        let write = || -> Result<ITfRange> {
            #[cfg(test)]
            if self.reject_direct && matches!(span, Span::Direct(_)) {
                return Err(TF_E_COMPOSITION_REJECTED.into());
            }
            let range = if common > 0 {
                whole.Clone()?
            } else {
                whole.clone()
            };
            if common > 0 {
                let mut moved = 0;
                range.ShiftStart(ec, common as i32, &mut moved, std::ptr::null())?;
                if moved != common as i32 {
                    return Err(E_FAIL.into());
                }
            }
            range.SetText(ec, 0, &text[common..])?;
            Ok(range)
        };
        let range = match write() {
            Err(error) if matches!(span, Span::Composing(_)) => return Err(error),
            Err(_) => {
                // Retry only if no direct write succeeded.
                let fallback = self.compose(ctx, ec, &whole)?;
                let range = fallback.range()?;
                self.active.borrow_mut().as_mut().ok_or(E_FAIL)?.span = fallback;
                range.SetText(ec, 0, &text)?;
                self.handled.set(true);
                range
            }
            Ok(range) => {
                self.handled.set(true);
                if matches!(span, Span::Direct(_)) {
                    // Keep an independent range; collapsing the caret must not
                    // collapse the span used to validate the next keystroke.
                    let updated = range.Clone()?;
                    if common > 0 {
                        let mut moved = 0;
                        updated.ShiftStart(ec, -(common as i32), &mut moved, std::ptr::null())?;
                        if moved != -(common as i32) {
                            return Err(E_FAIL.into());
                        }
                    }
                    self.active.borrow_mut().as_mut().ok_or(E_FAIL)?.span = Span::Direct(updated);
                }
                range
            }
        };
        if self.active.borrow().is_none() {
            return Ok(());
        }
        range.Collapse(ec, TF_ANCHOR_END)?;
        let result = select_caret(ctx, ec, range);
        if text.is_empty() || ch == '\u{1b}' {
            self.end(ec);
        }
        result
    }
}
impl ITfEditSession_Impl for Service_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let (ctx, ch, flags) = self.request.borrow().clone().ok_or(E_UNEXPECTED)?;
        let outcome = unsafe { self.update(ec, &ctx, ch, flags) };
        if outcome.is_err() {
            self.end(ec);
        }
        outcome
    }
}
impl ITfKeyEventSink_Impl for Service_Impl {
    fn OnSetFocus(&self, active: BOOL) -> Result<()> {
        if !active.as_bool() {
            self.mode_tap.reset();
            self.undo.take();
            self.commit();
        }
        Ok(())
    }
    fn OnTestKeyDown(&self, c: Ref<ITfContext>, k: WPARAM, _: LPARAM) -> Result<BOOL> {
        let flags = std::cell::OnceCell::new();
        self.mode_tap.event(k.0, true);
        let key = self.key(k.0, &flags);
        if key != Some('\u{8}') && !matches!(k.0,16..=18|160..=165) {
            self.undo.take();
        }
        let eat = c.as_ref().is_some_and(|ctx| self.wants(ctx, key, &flags));
        if !eat && !matches!(k.0, 16..=18 | 20 | 160..=165) {
            self.commit();
        }
        Ok(eat.into())
    }
    fn OnKeyDown(&self, c: Ref<ITfContext>, k: WPARAM, l: LPARAM) -> Result<BOOL> {
        let ctx = c.ok()?;
        let flags = std::cell::OnceCell::new();
        let Some(ch) = self.key(k.0, &flags) else {
            return Ok(FALSE);
        };
        if !self.wants(ctx, Some(ch), &flags) {
            return Ok(FALSE);
        }
        if ch == '\u{2}' {
            if l.0 & (1 << 30) == 0 {
                return Ok(self.toggle_language().into());
            }
            return Ok(TRUE);
        }
        let handled = self.edit(ctx, ch, *flags.get_or_init(settings::read));
        // Finish the word synchronously and let the host process the
        // original Enter (send, line break, etc.) without replaying it.
        if ch == '\r' {
            return Ok(FALSE);
        }
        // Release the document lock before Windows runs the menu's message loop.
        let menu = self.menu.take();
        if let Some(menu) = menu {
            self.tracking.set(true);
            let picked = unsafe { menu.pick() };
            self.tracking.set(false);
            if let Some(choice) = picked {
                self.choice.replace(Some(choice));
                self.edit(ctx, '\u{1}', settings::read());
                self.choice.take();
            }
        }
        Ok(handled.into())
    }
    fn OnTestKeyUp(&self, c: Ref<ITfContext>, k: WPARAM, _: LPARAM) -> Result<BOOL> {
        if self.mode_tap.event(k.0, false)
            && !down(VK_CONTROL)
            && !down(VK_LWIN)
            && !down(VK_RWIN)
            && shortcuts::read()[shortcuts::MODE] == shortcuts::ALT_SHIFT
            && c.as_ref()
                .is_some_and(|ctx| self.wants(ctx, Some('\u{2}'), &std::cell::OnceCell::new()))
        {
            // The matching tray observes modifier releases even in apps
            // that do not forward modifier-only chords to TSF. Never toggle twice.
            let tray_handles = unsafe {
                use windows_sys::{
                    core::w,
                    Win32::UI::WindowsAndMessaging::{FindWindowW, GetPropW},
                };
                let owner = FindWindowW(w!("GoViet.Telex.1.7.3"), std::ptr::null());
                !owner.is_null() && GetPropW(owner, w!("GoViet.AltShift")) == owner
            };
            if tray_handles {
                self.commit();
                self.undo.take();
            } else {
                self.toggle_language();
            }
        }
        Ok(FALSE)
    }
    fn OnKeyUp(&self, _: Ref<ITfContext>, _: WPARAM, _: LPARAM) -> Result<BOOL> {
        Ok(FALSE)
    }
    fn OnPreservedKey(&self, _: Ref<ITfContext>, _: *const GUID) -> Result<BOOL> {
        Ok(FALSE)
    }
}
#[cfg(test)]
mod tests;
