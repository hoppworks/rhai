//! Counts what the scripts of one package keep open.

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
