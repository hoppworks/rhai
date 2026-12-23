//! Limits what the scripts of one package can use.

use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// The places of one package.
#[derive(Clone, Default)]
pub struct Slots(Arc<AtomicUsize>);

/// One place, free again when dropped.
pub struct Slot(Slots);

impl Slots {
    /// Take a place, unless `max` are taken.
    #[must_use]
    pub fn reserve(&self, max: usize) -> Option<Slot> {
        self.0
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                (n < max).then_some(n + 1)
            })
            .ok()
            .map(|_| Slot(self.clone()))
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        (self.0).0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Cut text from a script for an error message. Rhai does not see how long such a message is, so a
/// script could otherwise collect messages until the host runs out of memory.
#[must_use]
pub fn shorten(text: &str) -> Cow<'_, str> {
    const MAX: usize = 4096;
    if text.len() <= MAX {
        return text.into();
    }
    let end = (0..=MAX).rev().find(|&n| text.is_char_boundary(n));
    format!("{}...", &text[..end.unwrap_or(0)]).into()
}
