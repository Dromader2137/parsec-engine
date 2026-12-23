//! Runtime borrow tracking for interior-mutability access modes.
//!
//! This module provides [`BorrowingStats`], which tracks the current [`Access`]
//! mode and the number of outstanding reads, along with [`AccessError`] for
//! invalid borrow transitions.

use std::sync::{Mutex, PoisonError};

/// The current access mode tracked by [`BorrowingStats`].
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Access {
    /// No active borrow; both shared and mutable borrows are allowed.
    #[default]
    ReadWrite,
    /// One or more active shared (read) borrows.
    Read,
    /// A single active mutable (write) borrow.
    None,
}

/// Tracks active borrows and enforces access-mode rules at runtime.
#[derive(Debug, Default)]
pub struct BorrowingStats {
    access: Mutex<Access>,
    borrow_count: Mutex<usize>,
}

impl BorrowingStats {
    /// Acquires a shared (read) borrow.
    ///
    /// # Errors
    ///
    /// Returns [`AccessError::AlreadyBorrowedMut`] if a mutable borrow is
    /// currently active (`Access::None`).
    pub fn borrow(&self) -> Result<(), AccessError> {
        let mut access = self.access.lock().unwrap_or_else(PoisonError::into_inner);
        let mut count = self.borrow_count.lock().unwrap_or_else(PoisonError::into_inner);
        match *access {
            Access::ReadWrite => {
                *access = Access::Read;
                *count = 1;
                Ok(())
            },
            Access::Read => {
                *access = Access::Read;
                *count += 1;
                Ok(())
            },
            Access::None => Err(AccessError::AlreadyBorrowedMut),
        }
    }

    /// Acquires an exclusive mutable (write) borrow.
    ///
    /// # Errors
    ///
    /// Returns [`AccessError::AlreadyBorrowed`] if one or more shared borrows
    /// are active (`Access::Read`), or [`AccessError::AlreadyBorrowedMut`] if
    /// a mutable borrow is already active (`Access::None`).
    pub fn borrow_mut(&self) -> Result<(), AccessError> {
        let mut access = self.access.lock().unwrap_or_else(PoisonError::into_inner);
        match *access {
            Access::ReadWrite => {
                *access = Access::None;
                Ok(())
            },
            Access::Read => Err(AccessError::AlreadyBorrowed),
            Access::None => Err(AccessError::AlreadyBorrowedMut),
        }
    }

    /// Releases one previously acquired borrow, restoring the access mode when
    /// the last borrow is released.
    ///
    /// # Panics
    ///
    /// Panics in debug builds (and wraps in release builds) if `free` is called
    /// more times than `borrow`/`borrow_mut` while the access mode is
    /// [`Access::Read`], because the borrow count is decremented with `-= 1`
    /// and underflows when free is called on an unborrowed read mode.
    pub fn free(&self) {
        let mut access = self.access.lock().unwrap_or_else(PoisonError::into_inner);
        let mut count = self.borrow_count.lock().unwrap_or_else(PoisonError::into_inner);
        match *access {
            Access::Read => {
                *count -= 1;
                if *count == 0 {
                    *access = Access::ReadWrite;
                }
            },
            Access::None => *access = Access::ReadWrite,
            _ => (),
        }
    }
}

/// Errors returned when a requested borrow conflicts with an active borrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AccessError {
    /// A shared borrow was requested while a mutable borrow is active, or an
    /// exclusive borrow conflicted with an active shared borrow.
    #[error("already borrowed immutably")]
    AlreadyBorrowed,
    /// A mutable borrow was requested while a mutable borrow is active.
    #[error("already borrowed mutably")]
    AlreadyBorrowedMut,
}
