//! Module responsible for thread-safe sequential ID generation.

use std::sync::atomic::{AtomicU32, Ordering};

use crate::utils::IdType;

/// A thread-safe counter that hands out sequential [`IdType`] values.
#[derive(Debug)]
pub struct IdCounter {
    id: AtomicU32,
}

impl IdCounter {
    fn new() -> IdCounter { IdCounter { id: AtomicU32::new(0) } }

    /// Returns the next sequential ID, starting at `1` for a new counter.
    pub fn next(&self) -> IdType {
        self.id.fetch_add(1, Ordering::SeqCst);
        self.id.load(Ordering::SeqCst)
    }
}

impl Default for IdCounter {
    fn default() -> Self { IdCounter::new() }
}

/// Declares a static [`IdCounter`](crate::utils::id_counter::IdCounter) with the given name.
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
