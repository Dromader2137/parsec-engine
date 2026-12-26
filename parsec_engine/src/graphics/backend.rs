//! Graphics backend abstraction.
//!
//! Defines the [`GraphicsBackend`] trait implemented by concrete rendering
//! backends, along with [`BackendError`] for reporting backend failures. The
//! trait covers initialization, resource lifetime management (buffers, shaders,
//! render passes, pipelines, images, samplers, framebuffers), command recording
//! and submission, frame lifecycle handling, and GPU synchronization objects.

use crate::{
    graphics::{
        buffer::{Buffer, BufferContent, BufferHandle, BufferUsage},
        command_list::CommandList,
        framebuffer::{Framebuffer, FramebufferHandle},
        gpu_cpu_fence::GpuCpuFence,
        gpu_semaphore::GpuSemaphore,
        image::{
            Image, ImageAspect, ImageFormat, ImageHandle, ImageUsage, ImageView, ImageViewHandle,
        },
        pipeline::{
            Pipeline, PipelineHandle, PipelineOptions, PipelineResource,
            PipelineResourceBindingLayout, PipelineResourceHandle, PipelineResourceLayout,
            PipelineResourceLayoutHandle,
        },
        renderpass::{Renderpass, RenderpassAttachment, RenderpassHandle},
        sampler::{Sampler, SamplerHandle},
        shader_module::{ShaderHandle, ShaderModule, ShaderType},
        window::Window,
    },
    math::uvec::Vec2u,
};

/// Error returned by graphics backend operations.
///
/// Wraps an arbitrary backend-specific error and displays its message.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct BackendError(Box<dyn std::error::Error + Send + Sync>);

impl BackendError {
    /// Creates a new [`BackendError`] by boxing the given underlying error.
    pub fn new(err: impl std::error::Error + Send + Sync + 'static) -> Self { Self(Box::new(err)) }
}

/// Interface implemented by graphics backends.
///
/// A backend owns GPU resources such as buffers, images, shaders, pipelines,
/// framebuffers, command lists, and synchronization objects, and exposes their
/// creation, use, and destruction through this trait.
pub trait GraphicsBackend: Send + Sync + 'static {
    /// Initializes the backend for the given window.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the backend instance cannot be created.
    /// - [`BackendError`] if the physical device cannot be created.
    /// - [`BackendError`] if the surface cannot be created.
    /// - [`BackendError`] if the device cannot be created.
    /// - [`BackendError`] if the queues cannot be created.
    /// - [`BackendError`] if the swapchain cannot be created.
    fn init(window: &Window) -> Result<Self, BackendError>
    where
        Self: Sized;
    /// Blocks until all GPU operations submitted to the backend have completed.
    fn wait_idle(&self);

    /// Returns the image format used by the window surface.
    fn get_surface_format(&self) -> ImageFormat;

    /// Creates a buffer initialized with `data` and the requested usages.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if backend memory allocation fails.
    /// - [`BackendError`] if buffer creation fails.
    /// - [`BackendError`] if transferring the initial data fails.
    fn create_buffer(
        &mut self,
        data: BufferContent<'_>,
        buffer_usage: &[BufferUsage],
    ) -> Result<BufferHandle, BackendError>;
    /// Replaces the contents of an existing buffer with `data`.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `buffer` is unknown.
    /// - [`BackendError`] if updating the buffer memory fails.
    /// - [`BackendError`] if uploading the new contents fails.
    fn update_buffer(
        &mut self,
        buffer: BufferHandle,
        data: BufferContent<'_>,
    ) -> Result<(), BackendError>;
    /// Destroys a buffer and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `buffer` is not found.
    /// - [`BackendError`] if `buffer` cannot be destroyed.
    fn delete_buffer(&mut self, buffer: Buffer) -> Result<(), BackendError>;

    /// Creates a shader module from SPIR-V code for the given stage.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the shader code is invalid.
    /// - [`BackendError`] if shader module creation fails in the backend.
    fn create_shader(
        &mut self,
        code: &[u32],
        shader_type: ShaderType,
    ) -> Result<ShaderHandle, BackendError>;
    /// Destroys a shader module and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `shader` is not found.
    /// - [`BackendError`] if `shader` cannot be destroyed.
    fn delete_shader(&mut self, shader: ShaderModule) -> Result<(), BackendError>;

    /// Creates a render pass from the given attachment descriptions.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if render pass creation fails in the backend.
    fn create_renderpass(
        &mut self,
        attachments: &[RenderpassAttachment],
    ) -> Result<RenderpassHandle, BackendError>;
    /// Destroys a render pass and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `renderpass` is not found.
    /// - [`BackendError`] if `renderpass` cannot be destroyed.
    fn delete_renderpass(&mut self, renderpass: Renderpass) -> Result<(), BackendError>;

    // Pipeline

    /// Creates a graphics pipeline from the given shaders, render pass, binding
    /// layouts, and pipeline options.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the vertex shader is not found.
    /// - [`BackendError`] if the fragment shader is not found.
    /// - [`BackendError`] if the render pass is not found.
    /// - [`BackendError`] if any binding layout is not found.
    /// - [`BackendError`] if pipeline creation fails in the backend.
    fn create_pipeline(
        &mut self,
        vertex_shader: ShaderHandle,
        fragment_shader: ShaderHandle,
        renderpass: RenderpassHandle,
        binding_layouts: &[PipelineResourceLayoutHandle],
        options: PipelineOptions,
    ) -> Result<PipelineHandle, BackendError>;
    /// Destroys a pipeline and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `pipeline` is not found.
    /// - [`BackendError`] if `pipeline` cannot be destroyed.
    fn delete_pipeline(&mut self, pipeline: Pipeline) -> Result<(), BackendError>;

    // Pipeline resource layout

    /// Creates a pipeline resource layout from the given sub-bindings.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if descriptor set layout creation fails in the backend.
    fn create_pipeline_resource_layout(
        &mut self,
        subbindings: &[PipelineResourceBindingLayout],
    ) -> Result<PipelineResourceLayoutHandle, BackendError>;
    /// Destroys a pipeline resource layout and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `layout` is not found.
    /// - [`BackendError`] if `layout` cannot be destroyed.
    fn delete_pipeline_resource_layout(
        &mut self,
        layout: PipelineResourceLayout,
    ) -> Result<(), BackendError>;

    // Pipeline resource

    /// Creates a pipeline resource (descriptor set) for the given layout.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `pipeline_layout` is not found.
    /// - [`BackendError`] if descriptor set allocation fails in the backend.
    fn create_pipeline_resource(
        &mut self,
        pipeline_layout: PipelineResourceLayoutHandle,
    ) -> Result<PipelineResourceHandle, BackendError>;
    /// Destroys a pipeline resource and frees its backend descriptor set.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the resource is not found.
    /// - [`BackendError`] if freeing the resource fails.
    fn delete_pipeline_resource(&mut self, resrouce: PipelineResource) -> Result<(), BackendError>;
    /// Binds a buffer to a pipeline resource at the given binding index.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the pipeline resource is not found.
    /// - [`BackendError`] if the pipeline resource layout is not found.
    /// - [`BackendError`] if the buffer is not found.
    /// - [`BackendError`] if binding the buffer fails in the backend.
    fn bind_buffer(
        &mut self,
        pipeline_resource: PipelineResourceHandle,
        buffer: BufferHandle,
        index: u32,
    ) -> Result<(), BackendError>;
    /// Binds a combined sampler and image view to a pipeline resource at the
    /// given binding index.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the pipeline resource is not found.
    /// - [`BackendError`] if the pipeline resource layout is not found.
    /// - [`BackendError`] if the sampler is not found.
    /// - [`BackendError`] if the image view is not found.
    /// - [`BackendError`] if binding the sampler fails in the backend.
    fn bind_sampler(
        &mut self,
        pipeline_binding: PipelineResourceHandle,
        sampler: SamplerHandle,
        image_view: ImageViewHandle,
        index: u32,
    ) -> Result<(), BackendError>;

    // Commands

    /// Creates an empty command list for recording GPU commands.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if command buffer creation fails in the backend.
    fn create_command_list(&mut self) -> Result<CommandList, BackendError>;
    /// Submits a recorded command list for execution, waiting on the given
    /// semaphores and signaling the given semaphores and CPU fence.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the command list is not found.
    /// - [`BackendError`] if any semaphore is not found.
    /// - [`BackendError`] if the fence is not found.
    /// - [`BackendError`] if command submission fails in the backend.
    fn submit_commands(
        &mut self,
        command_list: &CommandList,
        wait_fence: &[GpuSemaphore],
        signal_semaphore: &[GpuSemaphore],
        signal_fence: GpuCpuFence,
    ) -> Result<(), BackendError>;

    // Frame handling

    /// Reconfigures the backend and swapchain after the window has been resized.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the swapchain cannot be recreated for the new window size.
    /// - [`BackendError`] if associated surface resources cannot be recreated
    ///   for the new window size.
    fn handle_resize(&mut self, window: &Window) -> Result<(), BackendError>;
    /// Returns the handles of images to be presented for the current frame.
    fn present_images(&mut self) -> Vec<ImageHandle>;
    /// Begins a frame, optionally signaling `signal_fence`, and returns the
    /// index of the acquired present image.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the next swapchain image cannot be acquired.
    fn start_frame(&mut self, signal_fence: GpuSemaphore) -> Result<u32, BackendError>;
    /// Ends the current frame, waiting on `wait_fence` and queuing the image at
    /// `present_image_index` for presentation.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `present_image_index` is invalid.
    /// - [`BackendError`] if presentation setup fails in the backend.
    fn end_frame(
        &mut self,
        wait_fence: &[GpuSemaphore],
        present_image_index: u32,
    ) -> Result<(), BackendError>;

    // Image

    /// Creates an image with the given size, format, aspect, and usages.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if image allocation fails in the backend.
    /// - [`BackendError`] if memory allocation fails in the backend.
    fn create_image(
        &mut self,
        size: Vec2u,
        format: ImageFormat,
        aspect: ImageAspect,
        usage: &[ImageUsage],
    ) -> Result<ImageHandle, BackendError>;
    /// Copies pixel data from `buffer` into `image` at the given size and offset.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the buffer is not found.
    /// - [`BackendError`] if the image is not found.
    /// - [`BackendError`] if the copy operation fails in the backend.
    fn load_image_from_buffer(
        &mut self,
        buffer: BufferHandle,
        image: ImageHandle,
        image_size: Vec2u,
        image_offset: Vec2u,
    ) -> Result<(), BackendError>;
    /// Destroys an image and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `image` is not found.
    /// - [`BackendError`] if `image` cannot be destroyed.
    fn delete_image(&mut self, image: Image) -> Result<(), BackendError>;

    // Image view

    /// Creates an image view for the given image.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `image` is not found.
    /// - [`BackendError`] if image view creation fails in the backend.
    fn create_image_view(&mut self, image: ImageHandle) -> Result<ImageViewHandle, BackendError>;
    /// Destroys an image view and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `image_view` is not found.
    /// - [`BackendError`] if `image_view` cannot be destroyed.
    fn delete_image_view(&mut self, image_view: ImageView) -> Result<(), BackendError>;

    // Sampler

    /// Creates a texture sampler.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if sampler creation fails in the backend.
    fn create_image_sampler(&mut self) -> Result<SamplerHandle, BackendError>;
    /// Destroys a sampler and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `sampler` is not found.
    /// - [`BackendError`] if `sampler` cannot be destroyed.
    fn delete_image_sampler(&mut self, sampler: Sampler) -> Result<(), BackendError>;

    // Framebuffer

    /// Creates a framebuffer of the given size with the given attachment image
    /// views and render pass.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if any attachment image view is not found.
    /// - [`BackendError`] if the render pass is not found.
    /// - [`BackendError`] if framebuffer creation fails in the backend.
    fn create_framebuffer(
        &mut self,
        size: Vec2u,
        attachments: &[ImageViewHandle],
        renderpass: RenderpassHandle,
    ) -> Result<FramebufferHandle, BackendError>;
    /// Destroys a framebuffer and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `framebuffer` is not found.
    /// - [`BackendError`] if `framebuffer` cannot be destroyed.
    fn delete_framebuffer(&mut self, framebuffer: Framebuffer) -> Result<(), BackendError>;

    // Sync

    /// Creates a GPU-to-CPU fence, initially signaled if `signaled` is true.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if fence creation fails in the backend.
    fn create_gpu_to_cpu_fence(&mut self, signaled: bool) -> Result<GpuCpuFence, BackendError>;
    /// Blocks the CPU until the given GPU-to-CPU fence is signaled.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `fence` is not found.
    /// - [`BackendError`] if waiting on the fence fails in the backend.
    fn wait_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;
    /// Resets the given GPU-to-CPU fence to the unsignaled state.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `fence` is not found.
    /// - [`BackendError`] if resetting the fence fails in the backend.
    fn reset_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;
    /// Destroys a GPU-to-CPU fence and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `fence` is not found.
    /// - [`BackendError`] if `fence` cannot be destroyed.
    fn delete_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;

    /// Creates a GPU-to-GPU semaphore for ordering GPU work.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if semaphore creation fails in the backend.
    fn create_gpu_to_gpu_fence(&mut self) -> Result<GpuSemaphore, BackendError>;
    /// Destroys a GPU-to-GPU semaphore and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if `fence` is not found.
    /// - [`BackendError`] if `fence` cannot be destroyed.
    fn delete_gpu_to_gpu_fence(&mut self, fence: GpuSemaphore) -> Result<(), BackendError>;
}
