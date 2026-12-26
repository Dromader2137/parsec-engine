//! Module responsible for renderer frame and image synchronization.

use crate::graphics::{
    ActiveGraphicsBackend, backend::BackendError, gpu_cpu_fence::GpuCpuFence,
    gpu_semaphore::GpuSemaphore,
};

/// Synchronization objects associated with a single rendered frame.
pub struct RendererFrameSync {
    /// GPU-to-CPU fence signaled when the frame's command buffer finishes execution.
    pub command_buffer_fence: GpuCpuFence,
    /// GPU-to-GPU semaphore signaled when the frame's swapchain image is available.
    pub image_available_semaphore: GpuSemaphore,
}

/// Synchronization objects associated with rendering a single image.
pub struct RendererImageSync {
    /// GPU-to-GPU semaphore signaled when rendering of the image is complete.
    pub rendering_complete_semaphore: GpuSemaphore,
}

impl RendererFrameSync {
    /// Creates the synchronization objects for a frame on `backend`.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if creating the fence or semaphore fails.
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererFrameSync, BackendError> {
        Ok(RendererFrameSync {
            command_buffer_fence: backend.create_gpu_to_cpu_fence(true)?,
            image_available_semaphore: backend.create_gpu_to_gpu_fence()?,
        })
    }
}

impl RendererImageSync {
    /// Creates the synchronization objects for rendering an image on `backend`.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if creating the rendering complete semaphore fails.
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererImageSync, BackendError> {
        Ok(RendererImageSync { rendering_complete_semaphore: backend.create_gpu_to_gpu_fence()? })
    }
}
