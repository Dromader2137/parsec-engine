//! Module responsible for defining GPU-to-CPU fences.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// An opaque handle identifying a GPU-to-CPU synchronization fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuCpuFence {
    id: u32,
}

impl GpuCpuFence {
    /// Creates a new fence handle from its backend-assigned identifier.
    /// 
    /// Should only be created by a graphics backend.
    pub fn new(id: u32) -> GpuCpuFence { GpuCpuFence { id } }

    /// Returns the backend-assigned identifier for this fence.
    pub fn id(&self) -> u32 { self.id }

    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), GpuCpuFenceError> {
        backend.delete_fence(self)?;
        Ok(())
    }
}

/// Errors that can occur when working with a GPU-to-CPU fence.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuCpuFenceError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
