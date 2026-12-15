use crate::graphics::{
    ActiveGraphicsBackend, backend::BackendError, gpu_cpu_fence::GpuCpuFence,
    gpu_semaphore::GpuSemaphore,
};

pub struct RendererFrameSync {
    pub command_buffer_fence: GpuCpuFence,
    pub image_available_semaphore: GpuSemaphore,
}

pub struct RendererImageSync {
    pub rendering_complete_semaphore: GpuSemaphore,
}

impl RendererFrameSync {
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererFrameSync, BackendError> {
        Ok(RendererFrameSync {
            command_buffer_fence: backend.create_gpu_to_cpu_fence(true)?,
            image_available_semaphore: backend.create_gpu_to_gpu_fence()?,
        })
    }
}

impl RendererImageSync {
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererImageSync, BackendError> {
        Ok(RendererImageSync { rendering_complete_semaphore: backend.create_gpu_to_gpu_fence()? })
    }
}
