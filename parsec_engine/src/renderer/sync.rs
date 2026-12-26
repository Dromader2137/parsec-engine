//! Per-frame and per-image GPU synchronization primitives used by the renderer.
//!
//! This module defines [`RendererFrameSync`], which groups the fence and
//! semaphore needed to synchronize a single rendered frame, and
//! [`RendererImageSync`], which holds the semaphore signaling that rendering of
//! an image has completed.

use crate::graphics::{
    ActiveGraphicsBackend, backend::BackendError, gpu_cpu_fence::GpuCpuFence,
    gpu_semaphore::GpuSemaphore,
};

/// Synchronization objects associated with a single rendered frame.
pub struct RendererFrameSync {
    /// GPU-to-CPU fence marked as signaled when the frame's command buffer has
    /// finished execution on the GPU.
    pub command_buffer_fence: GpuCpuFence,
    /// GPU-to-GPU semaphore signaled when the frame's swapchain image is
    /// available for rendering.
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
    /// The command buffer fence is created initially signaled, and the image
    /// available semaphore is created as a GPU-to-GPU semaphore.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the backend fails to create the command buffer
    ///   fence.
    /// - [`BackendError`] if the backend fails to create the image available
    ///   semaphore.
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
    /// - [`BackendError`] if the backend fails to create the rendering complete
    ///   semaphore.
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererImageSync, BackendError> {
        Ok(RendererImageSync { rendering_complete_semaphore: backend.create_gpu_to_gpu_fence()? })
    }
}
