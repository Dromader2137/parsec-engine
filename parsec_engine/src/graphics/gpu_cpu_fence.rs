//! Module responsible for defining GPU-to-CPU fences.

use crate::graphics::backend::BackendError;

/// An opaque handle identifying a GPU-to-CPU synchronization fence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuCpuFence {
    id: u32,
}

impl GpuCpuFence {
    /// Creates a new fence handle from its backend-assigned identifier.
    pub fn new(id: u32) -> GpuCpuFence { GpuCpuFence { id } }

    /// Returns the backend-assigned identifier for this fence.
    pub fn id(&self) -> u32 { self.id }
}

/// Errors that can occur while operating on a GPU-to-CPU fence.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuCpuFenceError {
    /// A backend operation on the fence failed.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
