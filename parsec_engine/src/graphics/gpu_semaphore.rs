//! Module responsible for defining GPU semaphores.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// A opaque handle identifying a GPU semaphore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuSemaphore {
    id: u32,
}

impl GpuSemaphore {
    /// Creates a new semaphore handle from a backend-assigned identifier.
    ///
    /// Should only be created by a graphics backend.
    pub fn new(id: u32) -> GpuSemaphore { GpuSemaphore { id } }

    /// Returns the backend-assigned identifier for this semaphore.
    pub fn id(&self) -> u32 { self.id }

    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), GpuSemaphoreError> {
        backend.delete_gpu_semaphore(self)?;
        Ok(())
    }
}

/// Errors that can occur when working with a semaphore.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuSemaphoreError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
