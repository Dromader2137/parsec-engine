//! Thread-safe sequential ID generation.
//!
//! Provides [`IdCounter`], an atomic counter yielding monotonically increasing
//! [`IdType`] values, and the [`create_counter!`] macro for declaring static
//! counters.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::utils::IdType;

/// A thread-safe counter that hands out sequential [`IdType`] values.
///
/// Values start at 1 after construction (via [`Default`]) and increase by one
/// on each call to [`IdCounter::next`].
#[derive(Debug)]
pub struct IdCounter {
    id: AtomicU32,
}

impl IdCounter {
    fn new() -> IdCounter { IdCounter { id: AtomicU32::new(0) } }

    /// Returns the next sequential ID.
    ///
    /// The returned value begins at `1` for a freshly default-constructed
    /// counter and increases by one per call, shared across all threads.
    pub fn next(&self) -> IdType {
        self.id.fetch_add(1, Ordering::SeqCst);
        self.id.load(Ordering::SeqCst)
    }
}

impl Default for IdCounter {
    fn default() -> Self { IdCounter::new() }
}

/// Declares a static [`IdCounter`] with the given name.
///
/// The counter is initialized lazily via `LazyLock` and can be used to generate
/// sequential IDs from anywhere in the crate.
///
/// # Examples
///
/// ```ignore
/// create_counter!(NEXT_ID);
/// let id = NEXT_ID.next();
/// ```
#[macro_export]
macro_rules! create_counter {
    ($name:ident) => {
        static $name: ::std::sync::LazyLock<$crate::utils::id_counter::IdCounter> =
            ::std::sync::LazyLock::new(|| $crate::utils::id_counter::IdCounter::default());
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple() {
        let id_counter = IdCounter::default();
        assert_eq!(id_counter.next(), 1);
        assert_eq!(id_counter.next(), 2);
        assert_eq!(id_counter.next(), 3);
    }
}
