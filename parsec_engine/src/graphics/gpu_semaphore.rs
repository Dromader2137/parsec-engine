//! GPU semaphore handle and error types.
//!
//! Provides a lightweight, copyable identifier for GPU semaphores used to
//! synchronize work on the graphics device, along with errors that can arise
//! from semaphore-related backend operations.

use crate::graphics::backend::BackendError;

/// A lightweight handle identifying a GPU semaphore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuSemaphore {
    id: u32,
}

impl GpuSemaphore {
    /// Creates a new semaphore handle with the given backend-assigned `id`.
    pub fn new(id: u32) -> GpuSemaphore { GpuSemaphore { id } }

    /// Returns the underlying numeric identifier for this semaphore.
    pub fn id(&self) -> u32 { self.id }
}

/// Errors that can occur during semaphore operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuSemaphoreError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
