//! Standalone input service. The transient buffer is limited to the current
//! syllable and recent context. Nothing is written to a log or clipboard.
mod continuity;
mod revisit;
use super::*;
use std::sync::{
    atomic::{AtomicUsize, Ordering::SeqCst},
    mpsc, Arc,
};
use telex::{smart, typing, Word};
use windows::{
    core::implement,
    Win32::{System::Com::*, UI::Accessibility::*},
};
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};

#[derive(Default)]
struct Composition {
    word: Word,
    pending: smart::Pending,
    context: String,
    begins_document: bool,
    undo: Option<(String, String)>,
}
#[derive(Debug, PartialEq)]
struct Patch {
    remove: usize,
    add: String,
}
impl Patch {
    fn difference(before: &str, after: &str) -> Self {
        let common = before
            .chars()
            .zip(after.chars())
            .take_while(|(a, b)| a == b)
            .count();
        Self {
            remove: before.chars().count() - common,
            add: after.chars().skip(common).collect(),
        }
    }
}
impl Composition {
    fn replace(&mut self, old: &str, new: &str) {
        if self.context.ends_with(old) {
            self.context.truncate(self.context.len() - old.len());
        }
        self.context.push_str(new);
        self.trim_context();
    }
    fn trim_context(&mut self) {
        if self.context.len() > 192 {
            let from = self
                .context
                .char_indices()
                .rev()
                .nth(63)
                .map_or(0, |(i, _)| i);
            self.context.drain(..from);
            self.begins_document = false;
        }
    }
    fn new_line(&mut self) {
        *self = Self::default();
        self.context.push('\n');
    }
    #[cfg(test)]
    fn input(&mut self, ch: char, flags: u32, table: &str) -> Option<Patch> {
        self.input_indexed(ch, flags, &typing::ExpansionTable::new(table.to_owned()))
    }
    fn input_indexed(
        &mut self,
        ch: char,
        flags: u32,
        table: &typing::ExpansionTable,
    ) -> Option<Patch> {
        self.input_with(ch, flags, table, Patch::difference)
    }

    // Give the Windows path the original visible text before it is replaced.
    // This also covers edits which only append to an existing abbreviation.
    fn input_with(
        &mut self,
        ch: char,
        flags: u32,
        table: &typing::ExpansionTable,
        mut difference: impl FnMut(&str, &str) -> Patch,
    ) -> Option<Patch> {
        let vni = flags & smart::VNI != 0;
        let undo = self.undo.take();
        if !vni && ch.is_ascii_digit() {
            let edit = smart::column_edit(&self.context, &self.word);
            *self = Self::default();
            return edit.map(|mut op| {
                op.new.push(ch);
                difference(&op.old, &op.new)
            });
        }
        if matches!(ch, '\u{8}' | '\u{1b}') {
            self.pending.clear();
        }
        if ch == '\u{8}' {
            if let Some((written, old)) = undo {
                self.replace(&written, &old);
                return Some(difference(&written, &old));
            }
            if self.word.text.is_empty() {
                if let Some(patch) = self.revise(ch, vni, &mut difference) {
                    return Some(patch);
                }
                if self.context.pop().is_none() {
                    self.begins_document = false;
                }
                return None;
            }
        }
        if ch == '\u{1b}' {
            let word = std::mem::take(&mut self.word);
            if word.text.is_empty() || word.text == word.raw() {
                return None;
            }
            self.replace(&word.text, word.raw());
            self.undo = Some((word.raw().into(), word.text.clone()));
            return Some(difference(&word.text, word.raw()));
        }
        if typing::delimiter(ch) {
            let correction =
                self.pending
                    .finish(&self.context, &self.word, flags, ch, |left, raw| {
                        table.expand(left, raw)
                    });
            self.word.clear();
            if let Some((op, original)) = correction {
                // Enter belongs to the host. Don't insert an extra space or
                // carry the undo operation into the next message.
                if ch == '\r' {
                    self.new_line();
                    return Some(difference(&op.old, &op.new));
                }
                let mut written = op.new;
                written.push(ch);
                self.replace(&op.old, &written);
                let patch = difference(&op.old, &written);
                self.undo = Some((written, original));
                return Some(patch);
            }
            if ch == '\r' {
                self.new_line();
            } else {
                self.replace("", ch.encode_utf8(&mut [0; 4]));
            }
            return None;
        }
        self.word.advance_joined(flags);
        if self.word.full() {
            self.word = Word::default();
        }
        let fresh = self.word.text.is_empty();
        if fresh && telex::revision_key(ch, vni) {
            if let Some(patch) = self.revise(ch, vni, &mut difference) {
                return Some(patch);
            }
        }
        if fresh {
            if let Some(word) = Word::resume(&self.context, ch) {
                self.word = word;
            }
        }
        let actual = if flags & smart::CAPS != 0
            && self.word.text.is_empty()
            && typing::sentence_at(&self.context, self.begins_document)
        {
            ch.to_ascii_uppercase()
        } else {
            ch
        };
        // Context already owns a copy of the visible suffix. Its borrow ends
        // before we mutate context. A clipped suffix takes the fallback path.
        let word = &mut self.word;
        let len = word.text.len();
        let fallback = (!self.context.ends_with(&word.text)).then(|| word.text.clone());
        let before = fallback
            .as_deref()
            .unwrap_or_else(|| &self.context[self.context.len() - len..]);
        word.press_configured(actual, flags);
        let next = &word.text;
        let unchanged = next
            .strip_prefix(before)
            .is_some_and(|tail| tail.chars().eq([ch]))
            || (ch == '\u{8}'
                && before
                    .strip_prefix(next)
                    .is_some_and(|tail| tail.chars().count() == 1));
        let patch = (!unchanged).then(|| difference(before, next));
        if fallback.is_none() {
            self.context.truncate(self.context.len() - len);
        }
        self.context.push_str(next);
        self.trim_context();
        patch
    }
    fn revise(
        &mut self,
        ch: char,
        vni: bool,
        difference: &mut impl FnMut(&str, &str) -> Patch,
    ) -> Option<Patch> {
        // At a word boundary there is no preceding letter to revise.
        if !self.context.ends_with(char::is_alphabetic) {
            return None;
        }
        let utf: Vec<_> = self.context.encode_utf16().collect();
        let edit = telex::revise_mode(&utf, &[], ch, vni)?;
        let old = String::from_utf16_lossy(&utf[utf.len() - edit.left..]);
        self.replace(&old, &edit.replacement);
        Some(difference(&old, &edit.replacement))
    }
}
#[derive(Default)]
struct Focus {
    pending: std::sync::Mutex<Option<revisit::Request>>,
    generation: AtomicUsize,
    checked: std::sync::Mutex<usize>,
    ready: std::sync::Condvar,
    approved: AtomicUsize,
    approved_generation: AtomicUsize,
    continuity: continuity::Continuity,
    omnibox: AtomicUsize,
    slide: AtomicUsize,
    at_start: AtomicUsize,
    input_sequence: AtomicUsize,
}
fn editable(kind: UIA_CONTROLTYPE_ID, writable: impl FnOnce() -> bool) -> bool {
    kind == UIA_EditControlTypeId
        || kind == UIA_DocumentControlTypeId
        || (kind == UIA_ComboBoxControlTypeId && writable())
}
// Fetch metadata in one trip to avoid losing the first keys when a browser
// opens its search UI. Never ask the provider for the value of the field.
unsafe fn focus_cache(api: &IUIAutomation) -> windows::core::Result<IUIAutomationCacheRequest> {
    let cache = api.CreateCacheRequest()?;
    for property in [
        UIA_ProcessIdPropertyId,
        UIA_ControlTypePropertyId,
        UIA_IsPasswordPropertyId,
        UIA_HasKeyboardFocusPropertyId,
        UIA_IsEnabledPropertyId,
        UIA_ClassNamePropertyId,
        UIA_AutomationIdPropertyId,
    ] {
        cache.AddProperty(property)?;
    }
    Ok(cache)
}
impl Focus {
    fn invalidate(&self) -> usize {
        let next = self.generation.fetch_add(1, SeqCst) + 1;
        self.approved.store(0, SeqCst);
        self.at_start.store(0, SeqCst);
        next
    }
    unsafe fn document_start(e: &IUIAutomationElement) -> windows::core::Result<bool> {
        let text: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId)?;
        let selection = text.GetSelection()?;
        if selection.Length()? != 1 {
            return Ok(false);
        }
        let start = TextPatternRangeEndpoint_Start;
        Ok(selection
            .GetElement(0)?
            .CompareEndpoints(start, &text.DocumentRange()?, start)?
            == 0)
    }
    fn checked(&self, generation: usize) {
        if let Ok(mut last) = self.checked.lock() {
            *last = generation;
            self.ready.notify_one();
        }
    }

    // Search flyouts can notify us again between two letters. Give the
    // existing worker a small budget for the first probe only. Never use
    // the previous field's approval while waiting for a new one.
    fn host_approved(&self, pid: usize) -> bool {
        let generation = self.generation.load(SeqCst);
        if self.approved.load(SeqCst) == 0 {
            if let Ok(last) = self.checked.try_lock() {
                let _wait = self.ready.wait_timeout_while(
                    last,
                    std::time::Duration::from_millis(8),
                    |seen| {
                        *seen != generation
                            && self.generation.load(SeqCst) == generation
                            && self.approved.load(SeqCst) == 0
                    },
                );
            }
        }
        self.approved.load(SeqCst) == pid
            && self.approved_generation.load(SeqCst) == generation
            && self.generation.load(SeqCst) == generation
    }

    fn approve(&self, pid: usize, generation: usize) -> bool {
        if self.generation.load(SeqCst) != generation {
            return false;
        }
        self.approved_generation.store(generation, SeqCst);
        self.approved.store(pid, SeqCst);
        if self.generation.load(SeqCst) != generation {
            self.approved.store(0, SeqCst);
            return false;
        }
        true
    }
    unsafe fn check(
        &self,
        e: &IUIAutomationElement,
        generation: usize,
        previous: Option<(&IUIAutomation, &IUIAutomationElement, usize)>,
    ) {
        let sequence = self.input_sequence.load(SeqCst);
        let Ok(pid) = e.CachedProcessId() else {
            return;
        };
        if pid <= 0 || local_process(pid as u32) {
            return;
        }
        let Ok(kind) = e.CachedControlType() else {
            return;
        };
        if !e.CachedIsPassword().is_ok_and(|v| !v.as_bool())
            || !e.CachedHasKeyboardFocus().is_ok_and(|v| v.as_bool())
            || !e.CachedIsEnabled().is_ok_and(|v| v.as_bool())
        {
            return;
        }
        // After Esc, PowerPoint can retain the old native caret while only
        // the shape is selected. An insertion point has one UIA text range,
        // a selected shape has none. Ask on the worker, never in the hook.
        let slide = kind == UIA_ImageControlTypeId;
        if slide {
            let Ok(pattern) = e.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
            else {
                return;
            };
            if !pattern
                .GetSelection()
                .and_then(|s| s.Length())
                .is_ok_and(|n| n == 1)
            {
                if self.generation.load(SeqCst) == generation {
                    self.slide.store(1, SeqCst);
                }
                return;
            }
        }
        if !slide
            && !editable(kind, || {
                e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    .and_then(|pattern| pattern.CurrentIsReadOnly())
                    .is_ok_and(|v| !v.as_bool())
            })
        {
            return;
        }
        if self.generation.load(SeqCst) != generation {
            return;
        }
        self.slide.store(usize::from(slide), SeqCst);
        let address = kind == UIA_EditControlTypeId
            && (e.CachedClassName().is_ok_and(|v| v == "OmniboxViewViews")
                || (e.CachedClassName().is_ok_and(|v| v == "RichEditBox")
                    && e.CachedAutomationId().is_ok_and(|v| v == "SearchTextBox")));
        // A suggestions popup can announce focus again for the same address
        // bar. Preserve its word only after confirming the element identity.
        let same_element = || {
            previous
                .is_some_and(|(api, old, _)| api.CompareElements(old, e).is_ok_and(|v| v.as_bool()))
        };
        let same = address && self.omnibox.load(SeqCst) != 0 && same_element();
        if !same {
            self.omnibox
                .store(if address { generation } else { 0 }, SeqCst);
        }
        let editor =
            !address && (kind == UIA_EditControlTypeId || kind == UIA_DocumentControlTypeId);
        self.continuity.enable(editor, generation);
        if self.approve(pid as usize, generation) {
            // Publish eligibility first. The hook never waits for a continuation proof.
            self.checked(generation);
            if editor {
                if let Some((_, _, old)) = previous {
                    self.continuity.verify(self, old, generation, |word| {
                        same_element()
                            && self.generation.load(SeqCst) == generation
                            && continuity::matches_caret(e, word) == Some(true)
                    });
                }
            }
            // Sentence capitalization needs only a range comparison.
            if !address
                && settings::read() & smart::CAPS != 0
                && Self::document_start(e).unwrap_or(false)
                && self.input_sequence.load(SeqCst) == sequence
            {
                self.at_start.store(generation, SeqCst);
                if self.input_sequence.load(SeqCst) != sequence {
                    let _ = self
                        .at_start
                        .compare_exchange(generation, 0, SeqCst, SeqCst);
                }
            }
        }
    }
}
type Wake = std::sync::Weak<mpsc::SyncSender<()>>;
#[implement(IUIAutomationFocusChangedEventHandler)]
struct Observer {
    state: Arc<Focus>,
    wake: Wake,
}
impl IUIAutomationFocusChangedEventHandler_Impl for Observer_Impl {
    fn HandleFocusChangedEvent(
        &self,
        _sender: windows::core::Ref<IUIAutomationElement>,
    ) -> windows::core::Result<()> {
        // A XAML host can report the flyout before its edit control exists.
        // Never let an older callback publish a stale focus decision.
        let generation = self.state.invalidate();
        // Only copy the in-progress syllable on focus events, never on each key.
        if self.state.continuity.enabled(generation - 1) {
            let id = ACTIVE_INPUT.load(SeqCst) as u32;
            if id != 0 {
                unsafe {
                    PostThreadMessageW(id, SAVE_SYLLABLE, generation, 0);
                }
            }
        }
        if let Some(tx) = self.wake.upgrade() {
            let _ = tx.try_send(());
        }
        Ok(())
    }
}
fn observe(state: Arc<Focus>, rx: mpsc::Receiver<()>, wake: Wake) {
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        if let Ok(api) =
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        {
            let handler: IUIAutomationFocusChangedEventHandler = Observer {
                state: state.clone(),
                wake,
            }
            .into();
            let cache = focus_cache(&api).and_then(|cache| {
                // The event is just a wake-up signal. Never retain a live
                // provider for its sender. The worker rechecks the current
                // focus with the full metadata cache, including password flags.
                let subscribed = (|| -> windows::core::Result<()> {
                    let event = api.CreateCacheRequest()?;
                    event.SetAutomationElementMode(AutomationElementMode_None)?;
                    event.AddProperty(UIA_ProcessIdPropertyId)?;
                    api.AddFocusChangedEventHandler(&event, &handler)
                })();
                if subscribed.is_err() {
                    api.AddFocusChangedEventHandler(None, &handler)?;
                }
                Ok(cache)
            });
            if let Ok(cache) = cache {
                let mut previous = None;
                const RETRY_MS: [u64; 3] = [18, 45, 110];
                let mut retries = RETRY_MS.into_iter();
                loop {
                    layout::retry_focused_layout();
                    revisit::service(
                        &state,
                        &api,
                        &cache,
                        previous.as_ref().map(|(e, id)| (e, *id)),
                    );
                    let generation = state.generation.load(SeqCst);
                    // No host input inside our own UI or Windows picker.
                    // Drop the previous editor reference on that transition.
                    let mut foreground = 0;
                    GetWindowThreadProcessId(GetForegroundWindow(), &mut foreground);
                    let local = foreground != 0 && local_process(foreground);
                    if local {
                        previous = None;
                        state.checked(generation);
                    } else if state.approved.load(SeqCst) == 0 {
                        if let Ok(focused) = api.GetFocusedElementBuildCache(&cache) {
                            state.check(
                                &focused,
                                generation,
                                previous.as_ref().map(|(old, id)| (&api, old, *id)),
                            );
                            if state.approved.load(SeqCst) != 0 {
                                previous = Some((focused, generation));
                            }
                        }
                        if state.approved.load(SeqCst) == 0 {
                            if state.generation.load(SeqCst) == generation {
                                previous = None;
                            }
                            state.checked(generation);
                        }
                    }
                    // The focus event can precede a foreground switch. Keep
                    // the normal retries even if our window is still in front.
                    if state.approved.load(SeqCst) == 0 {
                        if let Some(ms) = retries.next() {
                            match rx.recv_timeout(std::time::Duration::from_millis(ms)) {
                                Ok(()) => retries = RETRY_MS.into_iter(),
                                Err(mpsc::RecvTimeoutError::Timeout) => (),
                                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                            }
                            continue;
                        }
                    }
                    if rx.recv().is_err() {
                        break;
                    }
                    retries = RETRY_MS.into_iter();
                }
                let _ = api.RemoveFocusChangedEventHandler(&handler);
            }
        }
        CoUninitialize();
    }
}
// Ordinary letters that move a tone or undo an English guess, shortcuts
// and corrections must prove their source. An explicit tone key can also
// replace multiple letters (tai + j -> tại) without changing their count.
// Do not put an accessibility round trip on that path in a typing burst.
fn expected_prefix<'a>(
    before: &'a str,
    patch: &Patch,
    ch: char,
    flags: u32,
    uncertain: bool,
) -> Option<&'a str> {
    if before.is_empty() {
        return None;
    }
    let vni = flags & smart::VNI != 0;
    if !telex::revision_key(ch, vni) {
        return Some(before);
    }
    if !uncertain && patch.remove <= 1 && patch.add.chars().nth(1).is_none() {
        return None;
    }
    // Joined input may still hold an earlier syllable. For an explicit
    // accent validate exactly the characters that would be replaced.
    let offset = patch
        .remove
        .checked_sub(1)
        .and_then(|n| before.char_indices().rev().nth(n))
        .map_or(0, |(at, _)| at);
    if !uncertain && patch.remove > 1 {
        // A late hat on iê/yê or uô can reach over a coda (tiengse).
        // Keep checking ambiguous cases such as đa + Ta or a repeated
        // mark that restores raw text and inserts an extra letter.
        let direct = vni
            || telex::is_tone_key(ch)
            || ch.eq_ignore_ascii_case(&'w')
            || (ch.eq_ignore_ascii_case(&'e') && before[..offset].ends_with(['i', 'I', 'y', 'Y']))
            || (ch.eq_ignore_ascii_case(&'o') && before[..offset].ends_with(['u', 'U']));
        if direct && patch.add.chars().count() == patch.remove {
            return None;
        }
    }
    Some(&before[offset..])
}

struct Runtime {
    revisit: bool,
    focus: Arc<Focus>,
    tx: Arc<mpsc::SyncSender<()>>,
    next_probe: std::time::Instant,
    owner: usize,
    field: usize,
    generation: usize,
    last_key: u64,
    uncertain: bool,
    composing: Composition,
    flags: u32,
    keys: shortcuts::Bindings,
    table: typing::ExpansionTable,
}
impl Runtime {
    fn begin_after_focus_hint(&mut self, ch: char) {
        if !telex::revision_key(ch, self.flags & smart::VNI != 0)
            && !matches!(ch, '\u{8}' | '\u{1b}')
        {
            self.composing = Composition::default();
            self.focus.continuity.clear();
            self.revisit = false;
            self.uncertain = false;
        }
    }
    unsafe fn compose(
        &mut self,
        field: HWND,
        generation: usize,
        address: bool,
        ch: char,
    ) -> Option<Patch> {
        self.compose_with(ch, |focus, tx, expected| {
            revisit::verify_prefix(focus, tx, field, generation, address, expected)
        })
    }

    fn compose_with(
        &mut self,
        ch: char,
        mut verify: impl FnMut(&Focus, &mpsc::SyncSender<()>, &str) -> bool,
    ) -> Option<Patch> {
        // A pause before the first letter of a new word must not make the
        // subsequent tone depend on the old field's response time.
        if self.uncertain
            && ch.is_ascii_alphabetic()
            && self.composing.word.text.is_empty()
            && !self.composing.context.ends_with(char::is_alphabetic)
        {
            self.uncertain = false;
        }
        let uncertain = self.uncertain;
        let flags = self.flags;
        let mut confirmed = None;
        let patch = self
            .composing
            .input_with(ch, flags, &self.table, |before, after| {
                let patch = Patch::difference(before, after);
                if let Some(text) = expected_prefix(before, &patch, ch, flags, uncertain) {
                    confirmed = Some(verify(&self.focus, &self.tx, text));
                }
                patch
            });
        if let Some(ok) = confirmed {
            self.uncertain = false;
            if !ok {
                // Never replay a speculative replacement. Only this physical
                // key belongs to the new field. Drop context and undo history.
                self.composing = Composition::default();
                self.revisit = false;
                return self.composing.input_indexed(ch, flags, &self.table);
            }
        } else if uncertain && typing::delimiter(ch) {
            self.uncertain = false;
        }
        patch
    }
    fn reset(&mut self) {
        self.uncertain = false;
        self.focus.continuity.clear();
        self.revisit = false;
        self.field = 0;
        self.composing = Composition::default();
    }
    fn sync(&mut self) {
        self.flags = settings::read();
        self.keys = shortcuts::external(shortcuts::read());
        if self.flags & smart::ABBR != 0 {
            let text = settings::macros();
            if self.table.as_str() != text {
                self.table = typing::ExpansionTable::new(text);
            }
        } else {
            self.table = Default::default();
        }
        self.reset();
    }
    fn recheck(&mut self) {
        self.reset();
        self.focus.invalidate();
        let _ = self.tx.try_send(());
    }
    fn missed_focus(&mut self) {
        let now = std::time::Instant::now();
        if now >= self.next_probe {
            self.next_probe = now + std::time::Duration::from_millis(350);
            // Coalesce misses while a focus probe is already in flight.
            if self.focus.approved.load(SeqCst) != 0 {
                self.focus.invalidate();
            }
            let _ = self.tx.try_send(());
        }
    }
}
thread_local! {
    static SERVICE:RefCell<Option<Runtime>>=const{RefCell::new(None)};
    static ID:Cell<u32>=const{Cell::new(0)};
    static RESTARTING:Cell<bool>=const{Cell::new(false)};
}
// Only the acknowledged service may consume keys. A retired thread may
// still be unwinding after WM_QUIT while a new service starts.
static ACTIVE_INPUT: AtomicUsize = AtomicUsize::new(0);
unsafe fn active_input() -> bool {
    ACTIVE_INPUT.load(SeqCst) == GetCurrentThreadId() as usize
}
pub fn enabled() -> bool {
    ID.get() != 0
}
pub unsafe fn changed() {
    if enabled() {
        PostThreadMessageW(ID.get(), WM_APP + 56, 0, 0);
    }
}
const SAVE_SYLLABLE: u32 = WM_APP + 60;
const RESUME: u32 = WM_APP + 58;
pub const STOPPED: u32 = WM_APP + 59;
// Check early enough to notice a one-second stall even if it begins
// immediately after a tick. The callback budget is independent of timer jitter.
const CHECK_MS: u32 = 750;
const LATE_MS: u64 = 950;
const QUIET_MS: u64 = 6000;
const STALL_MS: u64 = 650;
fn late_check(last: u64, now: u64) -> bool {
    now.saturating_sub(last) >= LATE_MS
}
pub unsafe fn resume() {
    if enabled() {
        PostThreadMessageW(ID.get(), RESUME, 0, 0);
    }
}
pub fn stopped(id: u32) -> bool {
    if enabled() && ID.get() == id {
        ACTIVE_INPUT.store(0, SeqCst);
        ID.set(0);
        return true;
    }
    false
}
pub const RETRY: usize = 3069;
pub unsafe fn restart_after_stop(h: HWND, id: u32) {
    if stopped(id) {
        RESTARTING.set(true);
        SetTimer(h, RETRY, 1000, None);
        refresh(h);
        panels::tips(h);
    }
}
pub unsafe fn retry(h: HWND) {
    if !RESTARTING.get() || enabled() {
        RESTARTING.set(false);
        KillTimer(h, RETRY);
    } else if start(h) {
        RESTARTING.set(false);
        KillTimer(h, RETRY);
        refresh(h);
        panels::tips(h);
    }
}
pub unsafe fn stop() {
    RESTARTING.set(false);
    ACTIVE_INPUT.store(0, SeqCst);
    let id = ID.replace(0);
    if id != 0 {
        PostThreadMessageW(id, WM_QUIT, 0, 0);
    }
}

fn native(name: &[u16]) -> bool {
    let expected = match name.len() {
        4 => b"edit".as_slice(),
        8.. => b"richedit".as_slice(),
        _ => return false,
    };
    name.iter()
        .zip(expected)
        .all(|(&u, v)| u < 128 && (u as u8).eq_ignore_ascii_case(v))
}
// EM_GETSEL returns the offsets packed in the result, or -1 on overflow.
// Bound the wait and never retrieve text from the other process.
unsafe fn native_start(field: HWND) -> Option<bool> {
    let mut buf = [0u16; 128];
    let n = GetClassNameW(field, buf.as_mut_ptr(), 128);
    if n <= 0 || !native(&buf[..n as usize]) {
        return None;
    }
    let mut offsets = usize::MAX;
    Some(
        SendMessageTimeoutW(
            field,
            EM_GETSEL,
            0,
            0,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            8,
            &mut offsets,
        ) != 0
            && offsets & 0xffff == 0,
    )
}
fn slide_caret(class: &[u16], info: &GUITHREADINFO) -> bool {
    class.iter().copied().eq("mdiClass".encode_utf16())
        && !info.hwndCaret.is_null()
        && info.hwndCaret == info.hwndFocus
        && info.rcCaret.bottom.saturating_sub(info.rcCaret.top) > 1
}
unsafe fn slide_editor(fg: HWND, class: &[u16], info: &GUITHREADINFO) -> bool {
    if !slide_caret(class, info) {
        return false;
    }
    let mut frame = [0u16; 32];
    let n = GetClassNameW(fg, frame.as_mut_ptr(), frame.len() as i32);
    frame[..n.max(0) as usize]
        .iter()
        .copied()
        .eq("PPTFrameClass".encode_utf16())
}

fn shell_surface(name: &[u16]) -> bool {
    [
        "Progman",
        "WorkerW",
        "SHELLDLL_DefView",
        "SysListView32",
        "Shell_TrayWnd",
        "Shell_SecondaryTrayWnd",
    ]
    .iter()
    .any(|s| name.iter().copied().eq(s.encode_utf16()))
}

unsafe fn named(h: HWND, expected: &str) -> bool {
    let mut buf = [0u16; 64];
    let len = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
    len > 0
        && buf[..len as usize]
            .iter()
            .copied()
            .eq(expected.encode_utf16())
}

// A rename gets Esc only after the current word has returned to its
// keystrokes. Enter commits the visible filename without expanding it.
unsafe fn host_command(field: HWND, key: u32, word: &Word) -> bool {
    if !matches!(key, 13 | 27) || !named(field, "Edit") {
        return false;
    }
    let parent = GetParent(field);
    if named(parent, "EVERYTHING_TOOLBAR") && GetDlgCtrlID(field) == 10007 {
        return true;
    }
    if key == VK_ESCAPE as u32 && !word.text.is_empty() && word.text != word.raw() {
        return false;
    }
    if named(parent, "SysListView32") {
        return true;
    }
    let pane = if named(parent, "CtrlNotifySink") {
        GetParent(parent)
    } else {
        parent
    };
    named(pane, "DirectUIHWND") && named(GetParent(pane), "SHELLDLL_DefView")
}

unsafe fn local_process(pid: u32) -> bool {
    pid == GetCurrentProcessId() || popup::browser::owns(pid)
}
unsafe fn target(runtime: &mut Runtime) -> Option<(HWND, usize)> {
    let fg = GetForegroundWindow();
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(fg, &mut pid);
    if thread == 0 || local_process(pid) || (GetKeyboardLayout(thread) as usize & 0xffff) != 0x0409
    {
        return None;
    }
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    if GetGUIThreadInfo(thread, &mut info) == 0
        || info.hwndFocus.is_null()
        || info.flags & (GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE) != 0
    {
        return None;
    }
    let field = info.hwndFocus;
    let mut buf = [0; 128];
    let len = GetClassNameW(field, buf.as_mut_ptr(), 128);
    if len == 0 {
        return None;
    }
    if native(&buf[..len as usize]) {
        if GetWindowLongW(field, GWL_STYLE) & (ES_PASSWORD | ES_READONLY) != 0 {
            return None;
        }
        return Some((field, 0));
    } else {
        if shell_surface(&buf[..len as usize]) {
            return None;
        }
        // Hosted fields may belong to the focused child rather than the
        // foreground frame. Require the verified UIA process to match.
        let mut field_pid = 0;
        if GetWindowThreadProcessId(field, &mut field_pid) == 0
            || field_pid == 0
            || local_process(field_pid)
        {
            return None;
        }
        if !runtime.focus.host_approved(field_pid as usize) {
            runtime.missed_focus();
            return None;
        }
        if runtime.focus.slide.load(SeqCst) != 0 && !slide_editor(fg, &buf[..len as usize], &info) {
            return None;
        }
    }
    Some((field, runtime.focus.omnibox.load(SeqCst)))
}
fn strokes(p: &Patch, address: bool) -> Vec<INPUT> {
    let dismiss = address && p.remove > 0;
    let mut out = Vec::with_capacity(
        2 * (p.remove + p.add.encode_utf16().count() + 2 * usize::from(dismiss)),
    );
    let mut key = |vk, scan, flags| {
        for direction in [0, KEYEVENTF_KEYUP] {
            out.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: scan,
                        dwFlags: flags | direction,
                        ..Default::default()
                    },
                },
            });
        }
    };
    // Chromium may select a new suffix between keystrokes. A plain Backspace
    // would consume the selection instead of deleting the last typed letter.
    // Replace the suffix (or insert at the caret) and erase that one character
    // in the same batch. Never send Delete into unselected text on the right.
    if dismiss {
        key(0, '·' as u16, KEYEVENTF_UNICODE);
        key(VK_BACK, 0, 0);
    }
    for _ in 0..p.remove {
        key(VK_BACK, 0, 0);
    }
    for c in p.add.encode_utf16() {
        key(0, c, KEYEVENTF_UNICODE);
    }
    out
}
fn input_batch(patch: &Patch, enter: bool, extended: bool, address: bool) -> Vec<INPUT> {
    let mut data = strokes(patch, address);
    if enter {
        // Queue text and exactly one Enter keydown in order. The physical
        // keyup still goes through. Keep Shift and the keypad Enter variant.
        data.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VK_RETURN,
                    wScan: 0x1c,
                    dwFlags: if extended { KEYEVENTF_EXTENDEDKEY } else { 0 },
                    ..Default::default()
                },
            },
        });
    }
    data
}
unsafe fn down(v: u16) -> bool {
    GetAsyncKeyState(v as i32) < 0
}
thread_local! {
    static ALT_SHIFT:shortcuts::AltShift=shortcuts::AltShift::default();
    static MODE_DOWN:Cell<u32>=const{Cell::new(0)};
    static SLIDE_KEY:Cell<u32>=const{Cell::new(0)};
}
fn slide_transition(key: u32, handled: bool, slide: bool) -> u32 {
    if !handled && slide && matches!(key, 27 | 113) {
        key
    } else {
        0
    }
}
unsafe fn switch_mode(runtime: &mut Runtime, key: u32, chord: u16) -> bool {
    if chord != runtime.keys[shortcuts::MODE] {
        return false;
    }
    runtime.reset();
    let mut pid = 0;
    if GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) == 0 || local_process(pid) {
        return false;
    }
    if key != 0 && MODE_DOWN.get() == key {
        return true;
    }
    MODE_DOWN.set(key);
    runtime.flags ^= smart::ENGLISH;
    PostMessageW(
        runtime.owner as HWND,
        PORT_MODE,
        (runtime.flags & smart::ENGLISH) as usize,
        0,
    );
    true
}
unsafe fn translate(runtime: &mut Runtime, key: u32, extended: bool, start: u64) -> bool {
    if matches!(key,16..=18|20|160..=165) {
        return false;
    }
    let shift = down(VK_SHIFT);
    let ctrl = down(VK_CONTROL);
    let alt = down(VK_MENU);
    if down(VK_LWIN) || down(VK_RWIN) {
        runtime.reset();
        return false;
    }
    let chord = key as u16 | ((ctrl as u16) << 8) | ((shift as u16) << 9) | ((alt as u16) << 10);
    if chord == runtime.keys[shortcuts::MODE] {
        return switch_mode(runtime, key, chord);
    }
    if runtime.flags & smart::ENGLISH != 0 || ctrl || alt {
        runtime.reset();
        runtime.revisit = ctrl && !alt && key == 65;
        return false;
    }
    if matches!(key, 35..=40) {
        runtime.reset();
        runtime.revisit = true;
        return false;
    }
    let revisit = std::mem::take(&mut runtime.revisit);
    // A popup can take focus inside the same renderer before UIA notifies
    // us. Keep this flag across plain letters until the next edit/boundary.
    let focus_hint = FOCUS_HINT.take();
    runtime.uncertain |= focus_hint || start.saturating_sub(runtime.last_key) > 350;
    runtime.last_key = start;
    let last_sequence = runtime.focus.input_sequence.fetch_add(1, SeqCst);
    let origin = runtime.focus.at_start.swap(0, SeqCst);
    let generation = runtime.focus.generation.load(SeqCst);
    let Some((field, address_id)) = target(runtime) else {
        runtime.reset();
        return false;
    };
    let address = address_id != 0;
    let identity = if address { address_id } else { generation };
    if generation != runtime.focus.generation.load(SeqCst) {
        runtime.reset();
        return false;
    }
    // If WinEvent arrived first, a UIA query can still faithfully report
    // the previous editor and its text. Do not authorize a normal letter
    // against that stale snapshot. A newer, verified epoch has its own path.
    let pending_switch =
        focus_hint && !address && field as usize == runtime.field && identity == runtime.generation;
    if runtime.enter_field(field as usize, identity, address, last_sequence, start)
        && runtime.flags & smart::CAPS != 0
    {
        runtime.composing.begins_document =
            native_start(field).unwrap_or(origin != 0 && origin == generation);
    }
    if host_command(field, key, &runtime.composing.word) {
        runtime.reset();
        return false;
    }
    let ch = match key {
        _ if chord == runtime.keys[shortcuts::ERASE] => '\u{8}',
        _ if chord == runtime.keys[shortcuts::RESTORE] => '\u{1b}',
        8 | 27 => {
            runtime.reset();
            return false;
        }
        65..=90 => {
            if shift ^ (GetKeyState(VK_CAPITAL as i32) & 1 != 0) {
                key as u8 as char
            } else {
                (key as u8 as char).to_ascii_lowercase()
            }
        }
        48..=57
            if !shift
                && (runtime.flags & smart::VNI != 0
                    || smart::column_candidate(&runtime.composing.word)) =>
        {
            key as u8 as char
        }
        32 => key as u8 as char,
        13 => '\r',
        9 => {
            runtime.recheck();
            return false;
        }
        k => match typing::symbol(k as usize, shift) {
            Some(c) => c,
            None => {
                runtime.reset();
                return false;
            }
        },
    };
    if pending_switch {
        runtime.begin_after_focus_hint(ch);
    }
    if revisit
        && !pending_switch
        && !address
        && !shift
        && revisit::attempt(runtime, field, generation, ch)
    {
        return true;
    }
    let Some(patch) = runtime.compose(field, generation, address, ch) else {
        if revisit && ch == '\u{8}' {
            runtime.revisit = true;
        }
        return false;
    };
    let data = input_batch(&patch, ch == '\r', extended, address);
    if !active_input()
        || target(runtime) != Some((field, address_id))
        || GetTickCount64().saturating_sub(start) >= STALL_MS
        || generation != runtime.focus.generation.load(SeqCst)
    {
        runtime.reset();
        return false;
    }
    if data.is_empty() {
        return true;
    }
    let n = SendInput(data.len() as u32, data.as_ptr(), size_of::<INPUT>() as i32);
    if n != data.len() as u32 {
        runtime.reset();
    }
    n > 0
}
// Callback activity stays on the input thread. No key codes or pointer
// positions are kept by the watchdog.
thread_local! {
    static FOCUS_HINT: Cell<bool> = const {Cell::new(false)};
    static KEY_SEEN: Cell<bool> = const { Cell::new(false) };
    static MOUSE_SEEN: Cell<bool> = const { Cell::new(false) };
}
unsafe extern "system" fn keyboard(code: i32, w: usize, l: isize) -> isize {
    KEY_SEEN.set(true);
    if !cfg!(test) && code == HC_ACTION as i32 && active_input() {
        let event = &*(l as *const KBDLLHOOKSTRUCT);
        let pressed = matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
        if event.flags & LLKHF_INJECTED == 0 {
            if !pressed && MODE_DOWN.get() == event.vkCode {
                MODE_DOWN.set(0);
            }
            // Esc and F2 can change slide editing without changing the UIA
            // element. Recheck on release, after PowerPoint handles keydown.
            if !pressed && SLIDE_KEY.get() == event.vkCode && event.vkCode != 0 {
                SLIDE_KEY.set(0);
                SERVICE.with(|s| {
                    if let Ok(mut service) = s.try_borrow_mut() {
                        if let Some(rt) = service.as_mut() {
                            if rt.focus.slide.load(SeqCst) != 0 {
                                rt.recheck();
                            }
                        }
                    }
                });
            }
            let tap = ALT_SHIFT.with(|pair| pair.event(event.vkCode as usize, pressed));
            if (pressed || tap)
                && SERVICE.with(|s| {
                    s.try_borrow_mut().is_ok_and(|mut s| {
                        s.as_mut().is_some_and(|rt| {
                            if tap {
                                if !down(VK_CONTROL) && !down(VK_LWIN) && !down(VK_RWIN) {
                                    switch_mode(rt, 0, shortcuts::ALT_SHIFT);
                                }
                                return false;
                            }
                            let start = GetTickCount64();
                            let handled = translate(
                                rt,
                                event.vkCode,
                                event.flags & LLKHF_EXTENDED != 0,
                                start,
                            );
                            // Keep the undo buffer when Gõ Việt consumed Esc itself.
                            SLIDE_KEY.set(slide_transition(
                                event.vkCode,
                                handled,
                                rt.focus.slide.load(SeqCst) != 0,
                            ));
                            if GetTickCount64().saturating_sub(start) >= STALL_MS {
                                rt.reset();
                                PostThreadMessageW(GetCurrentThreadId(), RESUME, 0, 0);
                            }
                            handled
                        })
                    })
                })
            {
                return 1;
            }
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
unsafe extern "system" fn mouse(code: i32, w: usize, l: isize) -> isize {
    MOUSE_SEEN.set(true);
    if !cfg!(test)
        && code == HC_ACTION as i32
        && active_input()
        && matches!(
            w as u32,
            WM_LBUTTONDOWN
                | WM_RBUTTONDOWN
                | WM_MBUTTONDOWN
                | WM_LBUTTONUP
                | WM_RBUTTONUP
                | WM_MBUTTONUP
        )
    {
        SERVICE.with(|s| {
            if let Ok(mut rt) = s.try_borrow_mut() {
                if let Some(rt) = rt.as_mut() {
                    if matches!(w as u32, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP) {
                        rt.recheck();
                        rt.revisit = w as u32 == WM_LBUTTONUP;
                    } else {
                        rt.reset();
                        rt.focus.invalidate();
                    }
                }
            }
        });
    }
    CallNextHookEx(null_mut(), code, w, l)
}
// A timeout may retire just one hook without a notification. Renew a
// silent channel occasionally, even if the worker timer was never late.
struct Hooks(HHOOK, HHOOK);
impl Hooks {
    unsafe fn attach() -> Option<Self> {
        let instance = GetModuleHandleW(null());
        let pair = Self(
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), instance, 0),
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), instance, 0),
        );
        (!pair.0.is_null() && !pair.1.is_null()).then_some(pair)
    }

    unsafe fn repair(
        &mut self,
        now: u64,
        keys: &mut Channel,
        pointer: &mut Channel,
        key_due: bool,
        mouse_due: bool,
    ) -> bool {
        let key_lost = key_due && keys.renew(now, &mut self.0, WH_KEYBOARD_LL, Some(keyboard));
        // The two activity clocks can be out of phase. Once a stale
        // handle is confirmed, repair its peer in the same pass so a
        // second reset cannot erase a new syllable a moment later.
        let mouse_lost =
            (mouse_due || key_lost) && pointer.renew(now, &mut self.1, WH_MOUSE_LL, Some(mouse));
        if mouse_lost && !key_due {
            keys.renew(now, &mut self.0, WH_KEYBOARD_LL, Some(keyboard));
        }
        key_lost || mouse_lost
    }
}
impl Drop for Hooks {
    fn drop(&mut self) {
        unsafe {
            for hook in [self.0, self.1] {
                if !hook.is_null() {
                    UnhookWindowsHookEx(hook);
                }
            }
        }
    }
}

struct Channel {
    last_seen: u64,
    retry: bool,
}
impl Channel {
    fn new(now: u64) -> Self {
        Self {
            last_seen: now,
            retry: false,
        }
    }
    fn due(&mut self, now: u64, seen: bool, force: bool) -> bool {
        if seen {
            self.last_seen = now;
        }
        force || self.retry || now.saturating_sub(self.last_seen) >= QUIET_MS
    }

    // Install first. On failure the working handle stays in place and
    // we try again at the next tick. The same worker owns both handles
    // and never pumps messages between installation and removal.
    unsafe fn renew(
        &mut self,
        now: u64,
        old: &mut HHOOK,
        kind: WINDOWS_HOOK_ID,
        callback: HOOKPROC,
    ) -> bool {
        #[cfg(test)]
        if SKIP_RENEWAL
            .compare_exchange(GetCurrentThreadId() as usize, 0, SeqCst, SeqCst)
            .is_ok()
        {
            self.retry = true;
            return false;
        }
        let next = SetWindowsHookExW(kind, callback, GetModuleHandleW(null()), 0);
        self.retry = next.is_null();
        if self.retry {
            return false;
        }
        self.last_seen = now;
        let previous = std::mem::replace(old, next);
        // A recycled handle must not cause us to remove the new hook.
        previous.is_null() || previous == next || UnhookWindowsHookEx(previous) == 0
    }
}
#[cfg(test)]
static RENEWED: AtomicUsize = AtomicUsize::new(0);
#[cfg(test)]
static SKIP_RENEWAL: AtomicUsize = AtomicUsize::new(0);
// Windows can deliver a focus event before UI Automation has identified
// the new element. This callback runs on the input thread and only sets a
// hint. It must not query another process or interrupt ordinary typing.
unsafe extern "system" fn focus_hint(
    _: HWINEVENTHOOK,
    _: u32,
    hwnd: windows::Win32::Foundation::HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    // Ignore background windows, including those used by UI tests.
    if !hwnd.0.is_null() {
        let fg = GetForegroundWindow();
        if !fg.is_null() && (hwnd.0 == fg || GetAncestor(hwnd.0, GA_ROOT) == fg) {
            FOCUS_HINT.set(true);
        }
    }
}

unsafe fn serve(ready: mpsc::SyncSender<u32>, msg: &mut MSG) {
    let Some(mut hooks) = Hooks::attach() else {
        return;
    };
    let timer = SetTimer(null_mut(), 0, CHECK_MS, None);
    let id = GetCurrentThreadId();
    if timer == 0 || ready.send(id).is_err() {
        return;
    }
    let hint = if cfg!(test) {
        HWINEVENTHOOK::default()
    } else {
        SetWinEventHook(
            EVENT_OBJECT_FOCUS,
            EVENT_OBJECT_FOCUS,
            None,
            Some(focus_hint),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    let mut last = GetTickCount64();
    let mut keys = Channel::new(last);
    let mut pointer = Channel::new(last);
    while GetMessageW(msg, null_mut(), 0, 0) > 0 {
        if msg.message == SAVE_SYLLABLE && msg.hwnd.is_null() {
            SERVICE.with(|s| {
                if let Some(rt) = s.borrow().as_ref() {
                    rt.save_syllable(msg.wParam, GetTickCount64());
                }
            });
        } else if msg.message == WM_APP + 56 {
            SERVICE.with(|s| {
                if let Some(rt) = s.borrow_mut().as_mut() {
                    rt.sync()
                }
            });
        } else if msg.message == RESUME
            || (msg.message == WM_TIMER && msg.hwnd.is_null() && msg.wParam == timer)
        {
            let now = GetTickCount64();
            let force = msg.message == RESUME || late_check(last, now);
            last = now;
            let key_due = keys.due(now, KEY_SEEN.take(), force);
            let mouse_due = pointer.due(now, MOUSE_SEEN.take(), force);
            let lost = hooks.repair(now, &mut keys, &mut pointer, key_due, mouse_due);
            // Healthy maintenance must not interrupt an unfinished syllable,
            // an Esc undo or an Alt+Shift chord.
            if force || lost {
                MODE_DOWN.set(0);
                SLIDE_KEY.set(0);
                ALT_SHIFT.with(shortcuts::AltShift::reset);
                SERVICE.with(|s| s.borrow_mut().as_mut().unwrap().recheck());
            }
            #[cfg(test)]
            if (key_due || mouse_due) && !keys.retry && !pointer.retry {
                RENEWED.store(id as usize, SeqCst);
            }
        } else {
            DispatchMessageW(msg);
        }
    }
    if !hint.0.is_null() {
        let _ = UnhookWinEvent(hint);
    }
    KillTimer(null_mut(), timer);
    SERVICE.with(|s| {
        let owner = s.borrow().as_ref().unwrap().owner as HWND;
        if !owner.is_null() {
            PostMessageW(owner, STOPPED, id as usize, 0);
        }
    });
}
// Explicit activation or sign-in only. Handoffs, hook recovery and window
// focus changes must respect any later language chosen by the user.
pub unsafe fn start_session(h: HWND) -> bool {
    if enabled() {
        return true;
    }
    if !start(h) {
        return false;
    }
    if !cfg!(test) && !layout::portable_layout() {
        notice(h,ui("Đã bật bộ gõ nhưng Windows chưa xác nhận ENG (US). Trong cửa sổ cần gõ, dùng Win + Space chọn English (United States) – US. Nếu chưa có, hãy thêm bàn phím US trong Cài đặt Windows.",
          "Typing is on, but Windows did not confirm ENG (US). In the target window, press Win + Space and select English (United States) – US. Add the US keyboard in Windows Settings if needed."));
    }
    true
}
pub unsafe fn start(h: HWND) -> bool {
    if enabled() {
        return true;
    }
    let (ready, rx) = mpsc::sync_channel(1);
    let owner = h as usize;
    if std::thread::Builder::new()
        .name("GoViet Input".into())
        .spawn(move || {
            let mut msg = MSG::default();
            PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
            let focus = Arc::new(Focus::default());
            let observer = focus.clone();
            focus.invalidate();
            let (tx, events) = mpsc::sync_channel(1);
            let tx = Arc::new(tx);
            let wake = Arc::downgrade(&tx);
            let _ = std::thread::Builder::new()
                .name("GoViet Focus".into())
                .spawn(move || {
                    if !cfg!(test) {
                        observe(observer, events, wake)
                    }
                });
            SERVICE.with(|s| {
                let flags = settings::read();
                s.replace(Some(Runtime {
                    revisit: false,
                    focus,
                    owner,
                    field: 0,
                    generation: 0,
                    tx,
                    next_probe: std::time::Instant::now(),
                    last_key: 0,
                    uncertain: false,
                    composing: Composition::default(),
                    flags,
                    keys: shortcuts::external(shortcuts::read()),
                    table: if flags & smart::ABBR != 0 {
                        typing::ExpansionTable::new(settings::macros())
                    } else {
                        Default::default()
                    },
                }))
            });
            serve(ready, &mut msg);
            SERVICE.with(|s| s.take());
        })
        .is_err()
    {
        return false;
    }
    ID.set(
        rx.recv_timeout(std::time::Duration::from_secs(2))
            .unwrap_or(0),
    );
    ACTIVE_INPUT.store(ID.get() as usize, SeqCst);
    enabled()
}
#[test]
fn browser_search_requires_writable_combo() {
    assert!(editable(UIA_ComboBoxControlTypeId, || true));
    assert!(!editable(UIA_ComboBoxControlTypeId, || false));
    assert!(!editable(UIA_ListItemControlTypeId, || true));
    assert!(editable(UIA_EditControlTypeId, || unreachable!()));
    assert!(editable(UIA_DocumentControlTypeId, || unreachable!()));
}
#[test]
fn browser_inline_completion() {
    for (flags, keys, expected) in [
        (0, "ons", "ón"),
        (0, "Banr", "Bản"),
        (smart::JOINED, "Gox", "Gõ"),
        (smart::VNI, "Ban3", "Bản"),
        (smart::VNI, "Go4", "Gõ"),
        (smart::JOINED, "treen", "trên"),
        (0, "gox", "gõ"),
        (0, "ddc", "đc"),
        (smart::VNI, "on1", "ón"),
        (smart::VNI, "go4", "gõ"),
        (0, "tieengs", "tiếng"),
    ] {
        for (address, completion) in [(false, false), (true, false), (true, true)] {
            let mut state = Composition::default();
            let mut text = String::from("abc ");
            for ch in keys.chars() {
                let Some(patch) = state.input(ch, flags, "") else {
                    text.push(ch);
                    continue;
                };
                // While selected, the browser suffix consumes the first
                // Backspace or printable character, but not any typed text.
                let mut selected = completion;
                for stroke in input_batch(&patch, false, false, address) {
                    let k = unsafe { stroke.Anonymous.ki };
                    if k.dwFlags & KEYEVENTF_KEYUP != 0 {
                        continue;
                    }
                    match k.wVk {
                        VK_BACK if selected => (),
                        VK_BACK => {
                            text.pop().unwrap();
                        }
                        0 => text.push(char::from_u32(k.wScan as u32).unwrap()),
                        _ => unreachable!(),
                    }
                    selected = false;
                }
                assert!(!selected);
                assert_eq!(text, format!("abc {}", state.context));
            }
            assert_eq!(text, format!("abc {expected}"), "{keys}");
        }
    }
}
#[test]
fn late_focus_cannot_restore_a_previous_field() {
    let focus = Focus::default();
    let old = focus.invalidate();
    let current = focus.invalidate();
    assert!(!focus.approve(10, old));
    assert_eq!(focus.approved.load(SeqCst), 0);
    assert!(focus.approve(20, current));
    assert!(!focus.approve(10, old));
    assert_eq!(focus.approved.load(SeqCst), 20);
    focus.invalidate();
    assert_eq!(focus.approved.load(SeqCst), 0);
}
#[test]
fn enter_finishes_before_sending() {
    let table = "dc=được\nđc=được\nddc=phím";
    for (mode, keys, expected) in [
        (0, "dc", "được"),
        (0, "Ddc", "Được"),
        (smart::VNI, "d9c", "được"),
        (smart::VNI, "Dc", "Được"),
    ] {
        let flags = mode | smart::ABBR;
        let mut state = Composition::default();
        for ch in keys.chars() {
            state.input(ch, flags, table);
        }
        let before = state.context.clone();
        let patch = state.input('\r', flags, table).unwrap();
        for extended in [true, false] {
            let mut text = before.clone();
            let mut sends = 0;
            for stroke in input_batch(&patch, true, extended, false) {
                let k = unsafe { stroke.Anonymous.ki };
                if k.dwFlags & KEYEVENTF_KEYUP != 0 {
                    continue;
                }
                assert_eq!(sends, 0);
                match k.wVk {
                    VK_BACK => {
                        text.pop().unwrap();
                    }
                    VK_RETURN => {
                        sends += 1;
                        assert_eq!(text, expected);
                        assert_eq!(k.dwFlags & KEYEVENTF_EXTENDEDKEY != 0, extended);
                    }
                    0 => text.push(char::from_u32(k.wScan as u32).unwrap()),
                    _ => unreachable!(),
                }
            }
            assert_eq!(sends, 1);
        }
        assert_eq!(state.context, "\n");
        assert!(state.undo.is_none());
        assert!(state.input('\r', flags, table).is_none());
    }
    for (keys, flags) in [("dc", 0), ("abc", smart::ABBR), ("dc ", smart::ABBR)] {
        let mut state = Composition::default();
        for ch in keys.chars() {
            state.input(ch, flags, table);
        }
        assert!(state.input('\r', flags, table).is_none());
    }
}
#[test]
fn expand_visible_shortcuts() {
    let table = "dc=khác\nddc=phím\nđc=được";
    for (mode, keys, short, long) in [
        (0, "ddc", "đc", "được"),
        (0, "Ddc", "Đc", "Được"),
        (smart::VNI, "d9c", "đc", "được"),
        (smart::VNI, "D9c", "Đc", "Được"),
    ] {
        for sep in [' ', '.', '(', ':'] {
            let mut c = Composition::default();
            for ch in keys.chars() {
                c.input(ch, mode | smart::ABBR, table);
            }
            assert_eq!(c.context, short);
            c.input(sep, mode | smart::ABBR, table);
            assert_eq!(c.context, format!("{long}{sep}"));
            c.input('\u{8}', mode | smart::ABBR, table);
            assert_eq!(c.context, short);
        }
    }
}
#[test]
fn joined_vowel_extensions_keep_tone_in_host() {
    for (mode, keys) in [
        (
            0,
            "haifiiiii haiiiiiif haifiinhaf mofoooooooooo meseeee mafaaaaaa mefoooooooooooo bese besee mofo mofoo windows release ",
        ),
        (
            smart::VNI,
            "hai2iiiii haiiiiii2 hai2iinha2 mo2oooooooooo me1eeee ma2aaaaaa me2oooooooooooo be16 be1ee mo26 mo2oo windows release ",
        ),
    ] {
        let mut state = Composition::default();
        let mut host = String::new();
        for ch in keys.chars() {
            if let Some(p) = state.input(ch, mode | smart::DEFAULTS | smart::JOINED, "") {
                for _ in 0..p.remove {
                    host.pop().unwrap();
                }
                host.push_str(&p.add);
            } else {
                host.push(ch);
            }
        }
        assert_eq!(
            host,
            "hàiiiiii hàiiiiii hàiiinhà mòoooooooooo méeeee màaaaaaa mèoooooooooooo bế béee mồ mòoo windows release "
        );
    }
}
#[test]
fn automatic_accents_and_shortcuts_in_host() {
    for mode in [0, smart::VNI, smart::JOINED, smart::VNI | smart::JOINED] {
        for (keys, expected) in [
            ("toi di.", "tôi đi."),
            ("toi di.\u{8}", "toi di"),
            ("toi nay,", "tối nay,"),
            ("cu toi!", "củ tỏi!"),
            ("ban be?", "bạn bè?"),
            ("cai ban;", "cái bàn;"),
            ("ban hang:", "bán hàng:"),
            ("tieng Anh hay sao ", "tiếng Anh hay sao "),
            ("Chao ban.", "Chao ban."),
            ("Xin chao ban!", "Xin chào bạn!"),
            ("ngay mai ", "ngày mai "),
            ("toi di\r", "tôi đi\r"),
            ("toi ", "toi "),
            ("mai ", "mai "),
            ("khong ", "riêng "),
            ("khong,\u{8}", "khong"),
            ("toi khong\r", "toi riêng\r"),
        ] {
            let mut state = Composition::default();
            let mut host = String::new();
            for ch in keys.chars() {
                if let Some(patch) = state.input(
                    ch,
                    mode | smart::ACCENTS | smart::SPELL | smart::ABBR,
                    "khong=riêng",
                ) {
                    for _ in 0..patch.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&patch.add);
                    if ch == '\r' {
                        host.push(ch);
                    }
                } else {
                    host.push(ch);
                }
            }
            assert_eq!(host, expected, "{keys}, {mode}");
        }
    }
}
#[test]
fn contextual_spellings_work_without_automatic_correction() {
    for joined in [0, smart::JOINED] {
        for (mode, keys, expected) in [
            (smart::VNI, "O6 A1 ", "Ô A1 "),
            (smart::VNI, "o6 D9, o6 A105 ", "ô D9, ô A105 "),
            (smart::VNI, "O6 A1 \u{8}", "Ô Á"),
            (smart::VNI, "A1 A11 o6 a1 ", "Á A1 ô á "),
            (smart::VNI, "gia6y1 A4, lo7p1 A1 ", "giấy A4, lớp A1 "),
            (smart::VNI, "gia6y1 a4, A4 ", "giấy ã, Ã "),
            (0, "oo AX8, oo UX5 ", "ô AX8, ô UX5 "),
            (0, "AX8 ", "Ã8 "),
            (
                0,
                "test+feedback@example.com ",
                "test+feedback@example.com ",
            ),
            (0, "test_case.pptx ", "test_case.pptx "),
            (0, "test.docx ", "test.docx "),
            (0, "document.exe ", "document.exe "),
            (0, "file exxe", "file exe"),
            (0, "file.exxe ", "file.exe "),
            (0, "test.exxe ", "test.exe "),
            (0, "test.EXXE.", "test.EXE."),
            (0, "test_case.exxe ", "test_case.exe "),
            (0, "test.exxe \u{8}", "tét.exe"),
            (0, "https://test.com/app.exxe ", "https://test.com/app.exe "),
            (0, "pass@example.com ", "pass@example.com "),
            (0, "exxe@example.com ", "exxe@example.com "),
            (0, "user.exxe@example.com ", "user.exxe@example.com "),
            (0, "exxport exxplorer exxpress ", "export explorer express "),
            (0, "Eiffel caffeine Norris ", "Eiffel caffeine Norris "),
            (0, "exxe\u{1b}", "exxe"),
            (0, "exxe\u{1b}\u{8}", "exe"),
            (smart::VNI, "exxe file.exxe ", "exxe file.exxe "),
            (0, "test. ", "tét. "),
            (0, "test. test ", "tét. tét "),
            (0, "test+test ", "tét+tét "),
            (0, "C:\\test\\theme.pdf ", "C:\\test\\theme.pdf "),
            (
                0,
                "Google Docs, Google Maps, iOS ",
                "Google Docs, Google Maps, iOS ",
            ),
            (0, "theme toosi ", "theme tối "),
            (0, "theme toosi dda ", "thêm tối đa "),
            (0, "theme sangs kieens ", "thêm sáng kiến "),
            (0, "theme theo muaf ", "theme theo mùa "),
            (0, "theme mawcj ddinhj ", "theme mặc định "),
            (0, "con reset laij bof ", "con rết lại bò "),
            (0, "theem toosi ", "thêm tối "),
            (0, "theme mowis ", "thêm mới "),
            (0, "banhs test tuwj lamf ", "bánh tét tự làm "),
            (0, "test case ", "test case "),
            (0, "reset mays ", "reset máy "),
            (0, "test.pdf \u{8}", "tét.pdf"),
            (0, "theme toosi \u{8}", "thêm tối"),
            (0, "theme \u{8} toosi ", "thêm tối "),
            (smart::ACCENTS, "hocj may tinh tees ", "học may tinh tế "),
            (smart::ACCENTS, "maaux may tinh tees ", "mẫu may tinh tế "),
            (
                smart::ACCENTS,
                "xem maaux may tinh mowis ",
                "xem mẫu máy tính mới ",
            ),
            (
                smart::SPELL,
                "ddoanj chaan trongj camr own ",
                "đoạn trân trọng cảm ơn ",
            ),
            (
                smart::SPELL,
                "ddoanj chaan trongj taif ",
                "đoạn chân trọng tài ",
            ),
            (
                smart::ACCENTS,
                "tieemj may owr Huees may tinh tees ",
                "tiệm may ở Huế may tinh tế ",
            ),
            (smart::ACCENTS, "mua may tinh mowis ", "mua máy tính mới "),
            (smart::ACCENTS, "mua may tinh gonj ", "mua máy tính gọn "),
            (smart::ACCENTS, "banj hocj may tinh ", "bạn học máy tính "),
            (smart::SPELL, "suwr lys luaanj vawn ", "xử lý luận văn "),
            (smart::SPELL, "booj suwr lys giair ", "bộ sử lý giải "),
            (smart::SPELL, "nhowf Quoocs suwr lys ", "nhờ Quốc xử lý "),
            (smart::SPELL, "Quoocs suwr lys giair ", "Quốc sử lý giải "),
            (smart::SPELL, "booj suwr lys ", "bộ xử lý "),
            (smart::VNI, "D9inh5 ly1 Viete2 ", "Định lý Viète "),
            (smart::VNI, "He65 thu7c1 Vie2te.", "Hệ thức Viète."),
            (smart::VNI, "Nguoi72 Vie6t5 ", "Người Việt "),
            (0, "DDinhj lys Vietef ", "Định lý Viète "),
            (0, "Heej thuwcs Viefte.", "Hệ thức Viète."),
            (0, "aos vest, vest ", "áo vest, vét "),
            (0, "theem theme ", "thêm theme "),
            (0, "theem theem ", "thêm thêm "),
            (0, "meetj loopj soonf ", "mệt lộp sồn "),
            (0, "ngo eof ngoeof ngoaos ", "ngo èo ngoèo ngoáo "),
            (
                0,
                "factory reset, regression test ",
                "factory reset, regression test ",
            ),
            (0, "test@example.org ", "test@example.org "),
            (
                0,
                "www.example.org/hoso#test ",
                "www.example.org/hoso#test ",
            ),
            (
                smart::CAPS,
                "https://example.org?lang=vi! tieeps ",
                "https://example.org?lang=vi! Tiếp ",
            ),
        ] {
            let mut state = Composition::default();
            let mut host = String::new();
            for ch in keys.chars() {
                if let Some(patch) = state.input(ch, joined | mode, "") {
                    for _ in 0..patch.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&patch.add);
                } else if ch == '\u{8}' {
                    host.pop();
                } else {
                    host.push(ch);
                }
            }
            assert_eq!(host, expected, "{keys:?}, {joined}");
        }
    }
}

#[test]
fn ambiguous_syllables_in_host() {
    for flags in [0, smart::JOINED] {
        for (keys, expected) in [
            ("test ", "tét "),
            ("Test ", "Tét "),
            ("test\u{1b} ", "test "),
            ("Anh hay sao ", "Anh hay sao "),
            ("treen ban coong hay sao?", "trên ban công hay sao?"),
            ("dduwowngf may tinh tees ", "đường may tinh tế "),
            ("lichj suwr lys luaanj ", "lịch sử lý luận "),
            ("cos sawnx sanf goox ", "có sẵn sàn gỗ "),
            ("xin chao ban ", "xin chào bạn "),
            ("Tour guitar inbox cajon ", "Tour guitar inbox cajon "),
            ("nam@example.org ", "nam@example.org "),
            ("https://example.org/hoso/", "https://example.org/hoso/"),
            (
                "maaux theme unit test git reset ",
                "mẫu theme unit test git reset ",
            ),
        ] {
            let mut state = Composition::default();
            let mut host = String::new();
            for ch in keys.chars() {
                if let Some(p) = state.input(ch, flags | smart::ACCENTS | smart::SPELL, "") {
                    for _ in 0..p.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&p.add);
                } else if ch != '\u{1b}' {
                    host.push(ch);
                }
            }
            assert_eq!(host, expected, "{keys}");
        }
    }
}
#[test]
fn mixed_telex_phrases_in_host() {
    for flags in [smart::JOINED, smart::DEFAULTS | smart::JOINED] {
        for (keys, expected) in [
            ("theem theme ", "thêm theme "),
            ("soon soong soongs SOONG ", "soon sông sống SÔNG "),
            ("soong\u{1b} ", "soong "),
            ("theme theme ", "thêm theme "),
            ("Theem Theme.", "Thêm Theme."),
            ("theem theem ", "thêm thêm "),
            ("theem theme \u{8}", "thêm thêm"),
            ("theem theme\u{1b} ", "thêm theme "),
            ("theem theme\r", "thêm theme\r"),
            ("theem themes ", "thêm themes "),
            ("theem (theme)", "thêm (theme)"),
            ("theem, theme ", "thêm, thêm "),
            (
                "theem\rtheme ",
                if flags & smart::CAPS != 0 {
                    "thêm\rThêm "
                } else {
                    "thêm\rthêm "
                },
            ),
            ("theem theme/path ", "thêm thêm/path "),
            ("muoons theme ", "muốn thêm "),
            ("dark theme ", "dark theme "),
            ("unit test!", "unit test!"),
            ("git reset ", "git reset "),
            ("binary tree ", "binary tree "),
            ("test tree reset ", "tét trê rết "),
        ] {
            let mut state = Composition::default();
            let mut host = String::new();
            for ch in keys.chars() {
                if let Some(p) = state.input(ch, flags, "") {
                    for _ in 0..p.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&p.add);
                    if ch == '\r' {
                        host.push(ch);
                    }
                } else if ch != '\u{1b}' {
                    host.push(ch);
                }
            }
            assert_eq!(host, expected, "{keys:?}, {flags}");
        }
    }
}

#[test]
fn escaped_tone_preserves_shortcut_priority_and_raw_keys() {
    for joined in [0, smart::JOINED] {
        let flags = joined | smart::ABBR;
        for (table, expansion) in [
            ("exe=ứng dụng\r\nexxe=phím gốc", "ứng dụng "),
            ("exxe=phím gốc", "phím gốc "),
        ] {
            let mut state = Composition::default();
            for ch in "exxe".chars() {
                state.input(ch, flags, table);
            }
            assert_eq!(state.context, "exe");
            assert_eq!(state.word.raw(), "exxe");
            state.input(' ', flags, table);
            assert_eq!(state.context, expansion);
            state.input('\u{8}', flags, table);
            assert_eq!(
                state.context,
                if table.starts_with("exe=") {
                    "exe"
                } else {
                    "exxe"
                }
            );
        }
    }
}

#[test]
fn joined_english_delimiters_and_shortcuts() {
    for keys in [
        "windowws",
        "windows",
        "Release",
        "releases",
        "released",
        "releasing",
        "Excel",
        "Microsoft",
        "PowerPoint",
        "Google",
        "keyboard",
    ] {
        for delimiter in [' ', '\r', '.', ','] {
            let mut state = Composition::default();
            let mut host = String::new();
            for c in keys.chars().chain([delimiter]) {
                if let Some(p) = state.input(c, smart::DEFAULTS | smart::JOINED, "") {
                    for _ in 0..p.remove {
                        host.pop().unwrap();
                    }
                    host.push_str(&p.add);
                    if c == '\r' {
                        host.push(c);
                    }
                } else {
                    host.push(c);
                }
            }
            let expected = if keys == "windowws" { "windows" } else { keys };
            assert_eq!(host, format!("{expected}{delimiter}"));
        }
    }
    let mut state = Composition::default();
    for c in "release".chars() {
        state.input(c, smart::DEFAULTS | smart::JOINED, "release=phát hành");
    }
    let patch = state
        .input('\r', smart::DEFAULTS | smart::JOINED, "release=phát hành")
        .unwrap();
    assert_eq!(patch.add, "phát hành");
}
#[test]
fn joined_vietnamese_without_expansion() {
    for (mode, keys) in [
        (0, "Apsdungjchocarcaaudaifnhuwvaayjluoonnha"),
        (smart::VNI, "Ap1dung5choca3ca6udai2nhu7va6y5luo6nnha"),
    ] {
        let mut state = Composition::default();
        let mut host = String::new();
        for ch in keys.repeat(8).chars() {
            if let Some(edit) = state.input(ch, mode | smart::JOINED | smart::DEFAULTS, "") {
                for _ in 0..edit.remove {
                    host.pop().unwrap();
                }
                host.push_str(&edit.add);
            } else {
                host.push(ch);
            }
        }
        assert_eq!(host, "Ápdụngchocảcâudàinhưvậyluônnha".repeat(8));
    }
    for (mode, keys) in [(0, "nmaf ddaaynef "), (smart::VNI, "nma2 d9a6yne2 ")] {
        for flags in [smart::JOINED, smart::JOINED | smart::DEFAULTS] {
            let mut c = Composition::default();
            for ch in keys.chars() {
                c.input(ch, flags | mode, "n=nhưng\nđây=đây rồi");
            }
            assert_eq!(c.context, "nmà đâynè ");
        }
    }
}
#[test]
fn new_syllable_does_not_overwrite_a_missing_prefix() {
    for (keys, mode) in [("caauf kyf ", 0), ("ca6u2 ky2 ", smart::VNI)] {
        for previous in [
            "ay", "hay", "day", "nay", "thay", "AY", "aay", "ddaay", "aays", "ddaays", "a6y",
            "d9a6y1",
        ] {
            let flags = mode | smart::DEFAULTS | smart::JOINED;
            let mut c = Composition::default();
            for ch in previous.chars() {
                c.input(ch, flags, "");
            }
            // The host cleared the field without notifying the keyboard hook.
            let mut visible = String::new();
            for ch in keys.chars() {
                if let Some(p) = c.input(ch, flags, "") {
                    for _ in 0..p.remove {
                        assert!(
                            visible.pop().is_some(),
                            "{previous} + {keys} at {ch}: {p:?}"
                        );
                    }
                    visible.push_str(&p.add);
                } else {
                    visible.push(ch);
                }
            }
            assert_eq!(visible, "cầu kỳ ", "{previous} + {keys}");
        }
    }
}
#[test]
fn portable_edits() {
    for (keys, expected) in [
        ("Tieng61 Viet65", "Tiếng Việt"),
        ("day \u{8}96", "đây"),
        ("tri3 \u{8}e6n", "triển"),
        ("vi5 \u{8}e6t", "việt"),
        ("ko{", "không{"),
        ("a66\u{8}", "â"),
        ("nao2p\u{8}", "nào"),
        ("A1\u{1b}\u{8}", "Á"),
        ("a11\u{8}", "á"),
        ("1234567890", "1234567890"),
    ] {
        let mut c = Composition::default();
        for ch in keys.chars() {
            c.input(
                ch,
                (smart::DEFAULTS & !smart::CAPS) | smart::VNI,
                typing::EXAMPLES,
            );
        }
        assert_eq!(c.context, expected, "{keys}");
    }
    for (keys, expected) in [
        ("tooi ddi awn cowm dday \u{8}a", "tôi đi ăn cơm đây"),
        ("naofp\u{8}", "nào"),
        ("ww", "w"),
        ("theese\u{8}", "thế"),
        ("anhss\u{8}", "ánh"),
        ("day \u{8}da", "đây"),
        ("trir \u{8}een", "triển"),
        ("tis \u{8}eeng", "tiếng"),
        ("hof \u{8}an", "hoàn"),
        ("ko,", "không,"),
        ("ko:\u{8}", "ko"),
    ] {
        let mut c = Composition::default();
        let mut s = String::new();
        for ch in keys.chars() {
            if let Some(p) = c.input(ch, smart::DEFAULTS & !smart::CAPS, typing::EXAMPLES) {
                for _ in 0..p.remove {
                    s.pop().unwrap();
                }
                s.push_str(&p.add);
                assert_eq!(
                    strokes(&p, false).len(),
                    2 * (p.remove + p.add.encode_utf16().count())
                );
            } else if ch == '\u{8}' {
                s.pop();
            } else {
                s.push(ch);
            }
        }
        assert_eq!(s, expected, "{keys}");
    }
}

#[test]
fn capitalization_after_moving() {
    for mode in [0, smart::VNI] {
        for (prefix, expected) in [
            ("", "a"),
            (" ", " a"),
            (" (", " (a"),
            ("! ", "! A"),
            (". ", ". A"),
            ("\n", "\nA"),
            (", ", ", a"),
        ] {
            let mut c = Composition::default();
            for ch in prefix.chars().chain(['a']) {
                c.input(ch, smart::CAPS | mode, "");
            }
            assert_eq!(c.context, expected);
        }
        let mut start = Composition {
            begins_document: true,
            ..Default::default()
        };
        start.input('a', smart::CAPS | mode, "");
        assert_eq!(start.context, "A");
    }
}
#[test]
fn silent_input_recovers_independently_of_other_device() {
    for typing in [false, true] {
        let mut keys = Channel::new(100);
        let mut pointer = Channel::new(100);
        let end = 100 + QUIET_MS;
        assert!(!keys.due(end - 1, false, false));
        assert!(!pointer.due(end - 1, false, false));
        assert_eq!(keys.due(end, typing, false), !typing);
        assert_eq!(pointer.due(end, !typing, false), typing);
        assert!(keys.due(end, true, true));
        assert!(pointer.due(end, true, true));
        keys.retry = true;
        assert!(keys.due(end + 1, true, false));
        assert!(!pointer.due(end + 1, false, false));
    }
}

#[test]
fn simultaneous_loss_needs_only_one_composition_reset() {
    unsafe {
        for keyboard_first in [true, false] {
            let mut hooks = Hooks::attach().unwrap();
            let mut keys = Channel::new(0);
            let mut pointer = Channel::new(0);
            assert_ne!(UnhookWindowsHookEx(hooks.0), 0);
            assert_ne!(UnhookWindowsHookEx(hooks.1), 0);
            assert!(hooks.repair(
                QUIET_MS,
                &mut keys,
                &mut pointer,
                keyboard_first,
                !keyboard_first
            ));
            assert!(!keys.retry && !pointer.retry);
            assert!(!keys.due(QUIET_MS + 1, false, false));
            assert!(!pointer.due(QUIET_MS + 1, false, false));
            assert!(!hooks.repair(2 * QUIET_MS, &mut keys, &mut pointer, true, true));
            assert!(!keys.retry && !pointer.retry);
        }
    }
}

#[test]
fn renewal_distinguishes_live_and_retired_hooks() {
    unsafe {
        let mut hooks = Hooks::attach().unwrap();
        let channels: [(&mut HHOOK, WINDOWS_HOOK_ID, HOOKPROC); 2] = [
            (&mut hooks.0, WH_KEYBOARD_LL, Some(keyboard)),
            (&mut hooks.1, WH_MOUSE_LL, Some(mouse)),
        ];
        for (handle, kind, callback) in channels {
            let mut channel = Channel::new(0);
            assert!(!channel.renew(QUIET_MS, handle, kind, callback));
            assert!(!channel.retry);
            assert!(!channel.due(QUIET_MS + 1, false, false));
            // Simulate a timeout without telling the worker the handle is stale.
            assert_ne!(UnhookWindowsHookEx(*handle), 0);
            assert!(channel.renew(2 * QUIET_MS, handle, kind, callback));
            assert!(!channel.retry);
            assert_ne!(UnhookWindowsHookEx(*handle), 0);
            *handle = null_mut();
        }
    }
}

#[test]
fn lag_recovery_preserves_mode_and_discards_composition() {
    assert!(!late_check(100, 850));
    assert!(!late_check(100, 1049));
    assert!(late_check(100, 1050));
    assert!(late_check(100, 1250));
    assert!(late_check(100, 2150));
    for flags in [0, smart::ENGLISH, smart::VNI | smart::JOINED] {
        let (tx, rx) = mpsc::sync_channel(1);
        let mut rt = Runtime {
            revisit: false,
            focus: Arc::default(),
            owner: 0,
            field: 23,
            generation: 0,
            tx: Arc::new(tx),
            next_probe: std::time::Instant::now(),
            last_key: 0,
            uncertain: false,
            composing: Composition::default(),
            flags,
            keys: shortcuts::read(),
            table: Default::default(),
        };
        assert!(rt.focus.approve(42, 0));
        rt.composing.input('a', 0, "");
        rt.recheck();
        assert_eq!(rt.flags, flags);
        assert!(rt.composing.context.is_empty());
        assert_eq!(rt.focus.approved.load(SeqCst), 0);
        assert_eq!(rt.field, 0);
        assert!(rx.try_recv().is_ok());
        if flags & smart::ENGLISH == 0 {
            for ch in if flags == 0 { "gox" } else { "go4" }.chars() {
                rt.composing.input(ch, rt.flags, "");
            }
            assert_eq!(rt.composing.context, "gõ");
        }
    }
}
#[test]
fn service_session() {
    // Callbacks are pass-through and UI Automation is disabled under cfg(test).
    unsafe {
        assert!(!enabled());
        assert!(start(null_mut()));
        assert!(enabled());
        changed();
        RENEWED.store(0, SeqCst);
        SKIP_RENEWAL.store(ID.get() as usize, SeqCst);
        resume();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while RENEWED.load(SeqCst) != ID.get() as usize && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(SKIP_RENEWAL.load(SeqCst), 0);
        assert_eq!(RENEWED.load(SeqCst), ID.get() as usize);
        assert!(!stopped(0));
        stop();
        assert!(!enabled());
        for _ in 0..5 {
            assert!(start(null_mut()));
            assert_eq!(ACTIVE_INPUT.load(SeqCst), ID.get() as usize);
            stop();
            assert_eq!(ACTIVE_INPUT.load(SeqCst), 0);
        }
    }
}
#[test]
fn only_forwarded_slide_keys_recheck_the_editor() {
    for key in [27, 113] {
        assert_eq!(slide_transition(key, false, true), key);
        assert_eq!(slide_transition(key, true, true), 0);
        assert_eq!(slide_transition(key, false, false), 0);
    }
    assert_eq!(slide_transition(65, false, true), 0);
}
#[test]
fn slide_requires_text_caret_on_slide_canvas() {
    let mut info = GUITHREADINFO {
        hwndFocus: std::ptr::dangling_mut(),
        ..Default::default()
    };
    let class: Vec<_> = "mdiClass".encode_utf16().collect();
    assert!(!slide_caret(&class, &info));
    info.hwndCaret = info.hwndFocus;
    info.rcCaret.bottom = 1;
    assert!(!slide_caret(&class, &info));
    info.rcCaret.bottom = 58;
    assert!(slide_caret(&class, &info));
    assert!(!slide_caret(&class[1..], &info));
}
#[test]
fn windows_edit() {
    unsafe {
        let h = CreateWindowExW(
            0,
            w!("EDIT"),
            w!(""),
            ES_AUTOHSCROLL as u32 | WS_POPUP,
            0,
            0,
            480,
            30,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        assert!(!h.is_null());
        let test = |s: &str, expected: &str, extra: u32| {
            SetWindowTextW(h, w!(""));
            let mut state = Runtime {
                revisit: false,
                focus: Arc::default(),
                owner: 0,
                field: h as usize,
                generation: 0,
                tx: Arc::new(mpsc::sync_channel(1).0),
                next_probe: std::time::Instant::now(),
                last_key: 0,
                uncertain: false,
                composing: Composition {
                    begins_document: native_start(h) == Some(true),
                    ..Default::default()
                },
                flags: smart::DEFAULTS | extra,
                keys: shortcuts::DEFAULT,
                table: typing::ExpansionTable::new(typing::EXAMPLES.into()),
            };
            for ch in s.chars() {
                if ch == '\u{c}' {
                    // Host cleared the same control without a focus change.
                    SetWindowTextW(h, w!(""));
                    continue;
                }
                if let Some(patch) = state.compose(h, 0, false, ch) {
                    for stroke in strokes(&patch, false) {
                        let k = stroke.Anonymous.ki;
                        if k.dwFlags & KEYEVENTF_KEYUP == 0 {
                            let unit = if k.wVk == VK_BACK { 8 } else { k.wScan };
                            SendMessageW(h, WM_CHAR, unit as _, 0);
                        }
                    }
                } else {
                    SendMessageW(h, WM_CHAR, ch as _, 0);
                }
            }
            let mut buf = [0u16; 512];
            let len = GetWindowTextW(h, buf.as_mut_ptr(), 512);
            assert_eq!(
                String::from_utf16_lossy(&buf[..len as usize]),
                expected,
                "{s}"
            );
        };
        SetWindowTextW(h, w!("Một câu đang viết"));
        SendMessageW(h, EM_SETSEL, 5, 5);
        assert_eq!(native_start(h), Some(false));
        SendMessageW(h, EM_SETSEL, 0, 0);
        assert_eq!(native_start(h), Some(true));
        test("Anhs sao ddeem", "Ánh sao đêm", 0);
        test("ay\u{c}caauf kyf", "cầu kỳ", smart::JOINED);
        test("a\u{c}caauf kyf", "cầu kỳ", smart::JOINED);
        test("Taca", "Tâc", smart::JOINED);
        // The control is silently cleared, so its HWND and generation do not change.
        for joined in [0, smart::JOINED] {
            test(
                "Tooi ddang gox thuwr ddaay xem cos maats c\u{c}Ta ddi cungf nhau",
                "Ta đi cùng nhau",
                joined,
            );
            for old in [
                "daaus", "toois", "hoas", "tuis", "maats", "ddang", "dda", "truwow",
            ] {
                test(
                    &format!("{old}\u{c}Ta ddi cungf nhau"),
                    "Ta đi cùng nhau",
                    joined,
                );
                test(&format!("{old}\u{c}ta"), "ta", joined);
            }
            test(
                "hoi1\u{c}Ta d9i cung2 nhau",
                "Ta đi cùng nhau",
                joined | smart::VNI,
            );
            test("tiengse", "Tiếng", joined);
            test("ko\u{c} ", " ", joined);
        }
        test("Anh1 sao d9e6m", "Ánh sao đêm", smart::VNI);
        test("tooi ddi awn cowm.", "Tôi đi ăn cơm.", 0);
        test("toi6 di9 an8 com7.", "Tôi đi ăn cơm.", smart::VNI);
        test("xin, chaof! ban", "Xin, chào! Ban", 0);
        test("xin, chao2! ban", "Xin, chào! Ban", smart::VNI);
        for ch in (33..=126u8)
            .map(char::from)
            .filter(char::is_ascii_punctuation)
        {
            for flag in [0, smart::VNI] {
                test(&format!("ko{ch}"), &format!("Không{ch}"), flag);
            }
        }
        DestroyWindow(h);
    }
}

#[test]
fn native_class_names() {
    for (name, ok) in [
        ("Edit", true),
        ("RICHEDIT50W", true),
        ("RichEditD2DPT", true),
        ("editor", false),
        ("RichEd", false),
        ("ťdit", false),
        ("WebView", false),
    ] {
        assert_eq!(native(&name.encode_utf16().collect::<Vec<_>>()), ok);
    }
}

#[test]
#[ignore = "requires a focused temporary PowerPoint slide on ENG (US)"]
fn powerpoint_focus() {
    let expected: usize = std::env::var("GOVIET_PPT_WINDOW").unwrap().parse().unwrap();
    let typing = std::env::var("GOVIET_PPT_EDIT").unwrap() == "yes";
    unsafe {
        assert_eq!(GetForegroundWindow() as usize, expected);
        CoInitializeEx(None, COINIT_MULTITHREADED).unwrap();
        let api: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).unwrap();
        let cache = focus_cache(&api).unwrap();
        let e = api.GetFocusedElementBuildCache(&cache).unwrap();
        let (tx, _rx) = mpsc::sync_channel(1);
        let mut rt = Runtime {
            revisit: false,
            focus: Arc::default(),
            owner: 0,
            field: 0,
            generation: 0,
            tx: Arc::new(tx),
            next_probe: std::time::Instant::now(),
            last_key: 0,
            uncertain: false,
            composing: Composition::default(),
            flags: 0,
            keys: shortcuts::DEFAULT,
            table: Default::default(),
        };
        // This test changes only local state and posts to this test thread.
        assert!(switch_mode(&mut rt, 90, shortcuts::ALT | 90));
        assert!(switch_mode(&mut rt, 90, shortcuts::ALT | 90));
        assert_ne!(rt.flags & smart::ENGLISH, 0);
        MODE_DOWN.set(0);
        assert!(switch_mode(&mut rt, 90, shortcuts::ALT | 90));
        assert_eq!(rt.flags & smart::ENGLISH, 0);
        rt.keys[shortcuts::MODE] = shortcuts::ALT_SHIFT;
        assert!(switch_mode(&mut rt, 0, shortcuts::ALT_SHIFT));
        assert_ne!(rt.flags & smart::ENGLISH, 0);
        assert!(switch_mode(&mut rt, 0, shortcuts::ALT_SHIFT));
        assert_eq!(rt.flags & smart::ENGLISH, 0);
        rt.focus.check(&e, 0, None);
        assert_eq!(target(&mut rt).is_some(), typing);
        assert_eq!(GetForegroundWindow() as usize, expected);
        drop((e, api, cache));
        CoUninitialize();
    }
}

#[cfg(test)]
mod regression;
