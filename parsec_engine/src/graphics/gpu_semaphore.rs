use crate::graphics::backend::BackendError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuSemaphore {
    id: u32,
}

impl GpuSemaphore {
    pub fn new(id: u32) -> GpuSemaphore { GpuSemaphore { id } }

    pub fn id(&self) -> u32 { self.id }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuSemaphoreError {
    #[error(transparent)]
    Backend(#[from] BackendError),
}
