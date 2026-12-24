//! Limits what the scripts of one package can use.

use rhai::{Dynamic, NativeCallContext};
use std::borrow::Cow;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The places of one package.
#[derive(Clone, Default)]
pub struct Slots(Arc<AtomicUsize>);

/// One place, free again when dropped.
pub struct Slot(Slots);

impl Slots {
    /// Take a place, unless `max` are taken.
    #[must_use]
    #[allow(deprecated)] // Rust 1.99 has renamed `fetch_update`.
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

/// Read a number of seconds from a script. `None` if it is no number, negative or out of range.
pub fn seconds(value: &Dynamic) -> Option<Duration> {
    let seconds = value.as_int().map(|n| n as f64);
    #[cfg(not(feature = "no_float"))]
    let seconds = seconds.or_else(|_| value.as_float().map(|n| n as f64));
    Duration::try_from_secs_f64(seconds.ok()?).ok()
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

/// The engine's limit for strings, or `usize::MAX` if it has none.
#[allow(unused_variables)]
pub fn max_string(ctx: &NativeCallContext) -> usize {
    #[cfg(not(feature = "unchecked"))]
    if let limit @ 1.. = ctx.engine().max_string_size() {
        return limit;
    }
    usize::MAX
}

/// The engine's limit for arrays and BLOBs, or `usize::MAX` if it has none.
#[cfg(not(feature = "no_index"))]
#[allow(unused_variables)]
pub fn max_array(ctx: &NativeCallContext) -> usize {
    #[cfg(not(feature = "unchecked"))]
    if let limit @ 1.. = ctx.engine().max_array_size() {
        return limit;
    }
    usize::MAX
}

/// Lock a mutex, also if a thread has panicked while it held it.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
