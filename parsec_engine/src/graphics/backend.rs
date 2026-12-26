//! Module responsible for defining the graphics backend interface.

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
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct BackendError(Box<dyn std::error::Error + Send + Sync>);

impl BackendError {
    /// Creates a new [`BackendError`] by boxing the given underlying error.
    pub fn new(err: impl std::error::Error + Send + Sync + 'static) -> Self { Self(Box::new(err)) }
}

/// Interface implemented by graphics backends.
pub trait GraphicsBackend: Send + Sync + 'static {
    /// Initializes the backend for the given window.
    fn init(window: &Window) -> Result<Self, BackendError>
    where
        Self: Sized;

    /// Blocks until all GPU operations submitted to the backend have completed.
    fn wait_idle(&self);

    /// Returns the image format used by the window surface.
    fn get_surface_format(&self) -> ImageFormat;

    /// Creates a buffer initialized with `data` and the requested usages.
    fn create_buffer(
        &mut self,
        data: BufferContent<'_>,
        buffer_usage: &[BufferUsage],
    ) -> Result<BufferHandle, BackendError>;
    /// Replaces the contents of an existing buffer with `data`.
    fn update_buffer(
        &mut self,
        buffer: BufferHandle,
        data: BufferContent<'_>,
    ) -> Result<(), BackendError>;
    /// Destroys a buffer and releases its backend resources.
    fn delete_buffer(&mut self, buffer: Buffer) -> Result<(), BackendError>;

    /// Creates a shader module from SPIR-V code for the given stage.
    fn create_shader(
        &mut self,
        code: &[u32],
        shader_type: ShaderType,
    ) -> Result<ShaderHandle, BackendError>;
    /// Destroys a shader module and releases its backend resources.
    fn delete_shader(&mut self, shader: ShaderModule) -> Result<(), BackendError>;

    /// Creates a render pass from the given attachment descriptions.
    fn create_renderpass(
        &mut self,
        attachments: &[RenderpassAttachment],
    ) -> Result<RenderpassHandle, BackendError>;
    /// Destroys a render pass and releases its backend resources.
    fn delete_renderpass(&mut self, renderpass: Renderpass) -> Result<(), BackendError>;

    /// Creates a graphics pipeline from the given shaders, render pass, binding
    /// layouts, and pipeline options.
    fn create_pipeline(
        &mut self,
        vertex_shader: ShaderHandle,
        fragment_shader: ShaderHandle,
        renderpass: RenderpassHandle,
        binding_layouts: &[PipelineResourceLayoutHandle],
        options: PipelineOptions,
    ) -> Result<PipelineHandle, BackendError>;
    /// Destroys a pipeline and releases its backend resources.
    fn delete_pipeline(&mut self, pipeline: Pipeline) -> Result<(), BackendError>;

    /// Creates a pipeline resource layout from the given sub-bindings.
    fn create_pipeline_resource_layout(
        &mut self,
        subbindings: &[PipelineResourceBindingLayout],
    ) -> Result<PipelineResourceLayoutHandle, BackendError>;
    /// Destroys a pipeline resource layout and releases its backend resources.
    fn delete_pipeline_resource_layout(
        &mut self,
        layout: PipelineResourceLayout,
    ) -> Result<(), BackendError>;

    /// Creates a pipeline resource (descriptor set) for the given layout.
    fn create_pipeline_resource(
        &mut self,
        pipeline_layout: PipelineResourceLayoutHandle,
    ) -> Result<PipelineResourceHandle, BackendError>;
    /// Destroys a pipeline resource and frees its backend descriptor set.
    fn delete_pipeline_resource(&mut self, resrouce: PipelineResource) -> Result<(), BackendError>;
    /// Binds a buffer to a pipeline resource at the given binding index.
    fn bind_buffer(
        &mut self,
        pipeline_resource: PipelineResourceHandle,
        buffer: BufferHandle,
        index: u32,
    ) -> Result<(), BackendError>;
    /// Binds a combined sampler and image view to a pipeline resource at the
    /// given binding index.
    fn bind_sampler(
        &mut self,
        pipeline_binding: PipelineResourceHandle,
        sampler: SamplerHandle,
        image_view: ImageViewHandle,
        index: u32,
    ) -> Result<(), BackendError>;

    // Commands

    /// Creates an empty command list for recording GPU commands.
    fn create_command_list(&mut self) -> Result<CommandList, BackendError>;
    /// Submits a recorded command list for execution, waiting on the given
    /// semaphores and signaling the given semaphores and CPU fence.
    fn submit_commands(
        &mut self,
        command_list: &CommandList,
        wait_fence: &[GpuSemaphore],
        signal_semaphore: &[GpuSemaphore],
        signal_fence: GpuCpuFence,
    ) -> Result<(), BackendError>;

    /// Reconfigures the backend and swapchain after the window has been resized.
    fn handle_resize(&mut self, window: &Window) -> Result<(), BackendError>;
    /// Returns the handles of images to be presented for the current frame.
    fn present_images(&mut self) -> Vec<ImageHandle>;
    /// Begins a frame, optionally signaling `signal_fence`, and returns the
    /// index of the acquired present image.
    fn start_frame(&mut self, signal_fence: GpuSemaphore) -> Result<u32, BackendError>;
    /// Ends the current frame, waiting on `wait_fence` and queuing the image at
    /// `present_image_index` for presentation.
    fn end_frame(
        &mut self,
        wait_fence: &[GpuSemaphore],
        present_image_index: u32,
    ) -> Result<(), BackendError>;

    /// Creates an image with the given size, format, aspect, and usages.
    fn create_image(
        &mut self,
        size: Vec2u,
        format: ImageFormat,
        aspect: ImageAspect,
        usage: &[ImageUsage],
    ) -> Result<ImageHandle, BackendError>;
    /// Copies pixel data from `buffer` into `image` at the given size and offset.
    fn load_image_from_buffer(
        &mut self,
        buffer: BufferHandle,
        image: ImageHandle,
        image_size: Vec2u,
        image_offset: Vec2u,
    ) -> Result<(), BackendError>;
    /// Destroys an image and releases its backend resources.
    fn delete_image(&mut self, image: Image) -> Result<(), BackendError>;

    /// Creates an image view for the given image.
    fn create_image_view(&mut self, image: ImageHandle) -> Result<ImageViewHandle, BackendError>;
    /// Destroys an image view and releases its backend resources.
    ///
    /// # Errors
    ///
    /// - [`BackendError`] if the image view is not found or cannot be destroyed.
    fn delete_image_view(&mut self, image_view: ImageView) -> Result<(), BackendError>;

    /// Creates a texture sampler.
    fn create_image_sampler(&mut self) -> Result<SamplerHandle, BackendError>;
    /// Destroys a sampler and releases its backend resources.
    fn delete_image_sampler(&mut self, sampler: Sampler) -> Result<(), BackendError>;

    /// Creates a framebuffer of the given size with the given attachment image
    /// views and render pass.
    fn create_framebuffer(
        &mut self,
        size: Vec2u,
        attachments: &[ImageViewHandle],
        renderpass: RenderpassHandle,
    ) -> Result<FramebufferHandle, BackendError>;
    /// Destroys a framebuffer and releases its backend resources.
    fn delete_framebuffer(&mut self, framebuffer: Framebuffer) -> Result<(), BackendError>;

    /// Creates a GPU-to-CPU fence, initially signaled if `signaled` is true.
    fn create_gpu_to_cpu_fence(&mut self, signaled: bool) -> Result<GpuCpuFence, BackendError>;
    /// Blocks the CPU until the given GPU-to-CPU fence is signaled.
    fn wait_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;
    /// Resets the given GPU-to-CPU fence to the unsignaled state.
    fn reset_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;
    /// Destroys a GPU-to-CPU fence and releases its backend resources.
    fn delete_gpu_to_cpu_fence(&mut self, fence: GpuCpuFence) -> Result<(), BackendError>;

    /// Creates a GPU-to-GPU semaphore for ordering GPU work.
    fn create_gpu_to_gpu_fence(&mut self) -> Result<GpuSemaphore, BackendError>;
    /// Destroys a GPU-to-GPU semaphore and releases its backend resources.
    fn delete_gpu_to_gpu_fence(&mut self, fence: GpuSemaphore) -> Result<(), BackendError>;
}
