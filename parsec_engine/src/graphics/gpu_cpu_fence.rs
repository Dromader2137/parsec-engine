use crate::graphics::backend::BackendError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GpuCpuFence {
    id: u32,
}

impl GpuCpuFence {
    pub fn new(id: u32) -> GpuCpuFence { GpuCpuFence { id } }

    pub fn id(&self) -> u32 { self.id }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum GpuCpuFenceError {
    #[error(transparent)]
    Backend(#[from] BackendError),
}
