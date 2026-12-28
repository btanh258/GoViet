//! A redundant focus event may interrupt one syllable. Only the UIA
//! worker can attest to continuity. A missing or late proof means reset.
use super::*;
use std::sync::Mutex;

const MAX_AGE_MS: u64 = 1200;

#[derive(Clone, Copy)]
struct Anchor {
    source: usize,
    verified: usize,
    sequence: usize,
    time: u64,
    bytes: [u8; telex::LIMIT * 3],
    len: usize,
}
impl Anchor {
    fn recent(&self, now: u64) -> bool {
        now.saturating_sub(self.time) <= MAX_AGE_MS
    }
    fn word(&self) -> &str {
        // Written only from a complete UTF-8 string.
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}

#[derive(Default)]
pub(super) struct Continuity {
    editor: AtomicUsize,
    anchor: Mutex<Option<Anchor>>,
}
impl Continuity {
    pub(super) fn enable(&self, editor: bool, generation: usize) {
        self.editor
            .store(if editor { generation } else { 0 }, SeqCst);
    }
    pub(super) fn enabled(&self, generation: usize) -> bool {
        generation != 0 && self.editor.load(SeqCst) == generation
    }
    pub(super) fn clear(&self) {
        if let Ok(mut slot) = self.anchor.try_lock() {
            *slot = None;
        }
    }
    fn remember(&self, generation: usize, sequence: usize, word: &str, time: u64) {
        let Ok(mut slot) = self.anchor.try_lock() else {
            return;
        };
        if word.is_empty() || word.len() > telex::LIMIT * 3 {
            *slot = None;
            return;
        }
        if slot
            .as_ref()
            .is_some_and(|a| a.sequence == sequence && a.source == generation)
        {
            return;
        }
        let mut bytes = [0; telex::LIMIT * 3];
        bytes[..word.len()].copy_from_slice(word.as_bytes());
        *slot = Some(Anchor {
            source: generation,
            verified: generation,
            sequence,
            time,
            bytes,
            len: word.len(),
        });
    }

    // No lock held during provider calls. A different key, an explicit reset
    // or another focus event prevents the worker from reviving stale input.
    pub(super) fn verify(
        &self,
        focus: &Focus,
        old: usize,
        generation: usize,
        matches: impl FnOnce(&str) -> bool,
    ) {
        let Some(a) = self.anchor.try_lock().ok().and_then(|slot| *slot) else {
            return;
        };
        let current = || {
            focus.generation.load(SeqCst) == generation
                && focus.input_sequence.load(SeqCst) == a.sequence
                && a.recent(unsafe { GetTickCount64() })
        };
        if a.verified != old || !current() {
            return;
        }
        if !matches(a.word()) {
            return;
        }
        if let Ok(mut slot) = self.anchor.try_lock() {
            if let Some(live) = slot.as_mut() {
                if live.sequence == a.sequence && live.verified == old && current() {
                    live.verified = generation;
                }
            }
        }
    }
}

// Read only the expected span, never the value of the control. Require one
// collapsed, stable caret and the exact visible spelling, including case.
pub(super) unsafe fn matches_caret(e: &IUIAutomationElement, word: &str) -> Option<bool> {
    matches_prefix(e, word, false)
}

// A browser address bar can select an inline suggestion after the typed
// text. Its replacement starts at the beginning of that selection.
pub(super) unsafe fn matches_prefix(
    e: &IUIAutomationElement,
    word: &str,
    address: bool,
) -> Option<bool> {
    let units = word.encode_utf16().count();
    if units == 0 || units > smart::CONTEXT {
        return None;
    }
    let pattern: IUIAutomationTextPattern = e.GetCurrentPatternAs(UIA_TextPatternId).ok()?;
    let selection = pattern.GetSelection().ok()?;
    if selection.Length().ok()? != 1 {
        return None;
    }
    let caret = selection.GetElement(0).ok()?;
    let start = TextPatternRangeEndpoint_Start;
    let end = TextPatternRangeEndpoint_End;
    let before = caret.Clone().ok()?;
    if caret.CompareEndpoints(start, &caret, end).ok()? != 0 {
        if !address {
            return Some(false);
        }
        before.MoveEndpointByRange(end, &caret, start).ok()?;
    }
    let count = units as i32;
    if before
        .MoveEndpointByUnit(start, TextUnit_Character, -count)
        .ok()?
        != -count
        || !before
            .GetText(count + 1)
            .ok()?
            .iter()
            .copied()
            .eq(word.encode_utf16())
    {
        return Some(false);
    }
    let current = pattern.GetSelection().ok()?;
    Some(current.Length().ok()? == 1 && current.GetElement(0).ok()?.Compare(&caret).ok()?.as_bool())
}

impl Runtime {
    pub(super) fn save_syllable(&self, event: usize, now: u64) {
        if self.field == 0
            || self.generation >= event
            || self.last_key == 0
            || now.saturating_sub(self.last_key) > MAX_AGE_MS
            || self.focus.generation.load(SeqCst) < event
        {
            return;
        }
        self.focus.continuity.remember(
            self.generation,
            self.focus.input_sequence.load(SeqCst),
            &self.composing.word.text,
            self.last_key,
        );
    }

    // True means a new editing context. Preserve only the verified syllable,
    // never cross-word corrections, previous sentences, or undo history.
    #[inline]
    pub(super) fn enter_field(
        &mut self,
        field: usize,
        identity: usize,
        address: bool,
        last_sequence: usize,
        now: u64,
    ) -> bool {
        if field == self.field && identity == self.generation {
            return false;
        }
        self.change_field(field, identity, address, last_sequence, now)
    }

    #[cold]
    fn change_field(
        &mut self,
        field: usize,
        identity: usize,
        address: bool,
        last_sequence: usize,
        now: u64,
    ) -> bool {
        let keep = field == self.field
            && !address
            && self.focus.continuity.enabled(identity)
            && self
                .focus
                .continuity
                .anchor
                .try_lock()
                .ok()
                .and_then(|mut s| s.take())
                .is_some_and(|a| {
                    a.source == self.generation
                        && a.verified == identity
                        && a.sequence == last_sequence
                        && a.recent(now)
                        && a.word() == self.composing.word.text
                        && !a.word().is_empty()
                });
        self.generation = identity;
        if keep {
            let word = std::mem::take(&mut self.composing.word);
            self.composing = Composition {
                context: word.text.clone(),
                word,
                ..Default::default()
            };
            self.revisit = false;
            false
        } else {
            self.reset();
            self.field = field;
            true
        }
    }
}
