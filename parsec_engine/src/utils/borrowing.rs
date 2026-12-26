//! Runtime borrow tracking for interior-mutability access modes.

use std::sync::{Mutex, PoisonError};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) enum Access {
    #[default]
    ReadWrite,
    Read,
    None,
}

/// Tracks active borrows and enforces access-mode rules at runtime.
#[derive(Debug, Default)]
pub(crate) struct BorrowingStats {
    access: Mutex<Access>,
    borrow_count: Mutex<usize>,
}

impl BorrowingStats {
    pub(crate) fn borrow(&self) -> Result<(), AccessError> {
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

    pub(crate) fn borrow_mut(&self) -> Result<(), AccessError> {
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

    pub(crate) fn free(&self) {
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
