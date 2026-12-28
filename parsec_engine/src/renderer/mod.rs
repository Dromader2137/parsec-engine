//! Module responsible for the built-in renderer.

mod camera_data;
pub mod components;
mod depth_image;
mod draw_queue;
pub mod graphics_bundle;
pub(crate) mod integrated_image;
mod light_data;
pub(crate) mod material_data;
pub(crate) mod mesh_data;
mod present_image;
mod shadow;
mod sync;
mod transform_data;

use sync::{RendererFrameSync, RendererImageSync};

use crate::{
    ctx::Ctx, ecs::{resources::ResourceError, world::WorldError}, error::{NoneToErr, SystemError}, graphics::{
        ActiveGraphicsBackend, EventLoopAccessError,
        backend::BackendError,
        buffer::BufferError,
        command_list::{Command, CommandList},
        framebuffer::{Framebuffer, FramebufferBuilder, FramebufferError},
        gpu_cpu_fence::GpuCpuFenceError,
        gpu_semaphore::GpuSemaphoreError,
        image::{ImageError, ImageFormat, ImageSize},
        pipeline::{DefaultVertex, PipelineError},
        renderpass::{
            Renderpass, RenderpassAttachment, RenderpassAttachmentLoadOp,
            RenderpassAttachmentStoreOp, RenderpassAttachmentType, RenderpassBuilder,
            RenderpassClearValue, RenderpassError,
        },
        shader_module::ShaderError,
        window::{Window, WindowError},
    }, renderer::{
        camera_data::CameraData, components::{camera::Camera, mesh_renderer::MeshRenderer, transform::Transform}, depth_image::DepthImage, draw_queue::{Draw, MeshAndMaterial}, integrated_image::IntegratedImageError, light_data::RendererLights, material_data::{MaterialBase, MaterialData}, mesh_data::MeshData, present_image::PresentImage, shadow::RendererShadows, transform_data::TransformData,
    }, utils::identifiable::{IdStore, Identifiable},
};

pub struct Renderer {
    pub shadow: RendererShadows,
    pub light: RendererLights,
    pub renderpass: Renderpass,
    pub present_images: Vec<PresentImage>,
    pub depth_image: DepthImage,
    pub framebuffers: Vec<Framebuffer>,
    frame_sync: Vec<RendererFrameSync>,
    image_sync: Vec<RendererImageSync>,
    pub command_lists: Vec<CommandList>,
    pub current_frame: u8,
    pub frames_in_flight: u8,
    pub draw_queue: Vec<Draw>,
    pub(super) meshes: IdStore<MeshData<DefaultVertex>>,
    pub(super) material_bases: IdStore<MaterialBase>,
    pub(super) materials: IdStore<MaterialData>,
    pub(super) transforms: IdStore<TransformData>,
    pub(super) cameras: IdStore<CameraData>,
}

impl Renderer {
    #[allow(clippy::too_many_arguments)]
    fn new(
        shadow: RendererShadows,
        light: RendererLights,
        renderpass: Renderpass,
        present_images: Vec<PresentImage>,
        depth_image: DepthImage,
        framebuffers: Vec<Framebuffer>,
        frame_sync: Vec<RendererFrameSync>,
        image_sync: Vec<RendererImageSync>,
        command_lists: Vec<CommandList>,
        frames_in_flight: u8,
    ) -> Self {
        Self {
            shadow,
            light,
            renderpass,
            present_images,
            depth_image,
            framebuffers,
            frame_sync,
            image_sync,
            command_lists,
            current_frame: 0,
            frames_in_flight,
            draw_queue: Vec::new(),
            meshes: IdStore::new(),
            material_bases: IdStore::new(),
            materials: IdStore::new(),
            transforms: IdStore::new(),
            cameras: IdStore::new(),
        }
    }

    pub fn destroy(mut self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        self.shadow.destroy(backend)?;
        self.light.destroy(backend)?;
        self.renderpass.destroy(backend)?;
        self.depth_image.destroy(backend)?;
        let images = self.present_images.len();
        let frames = self.frames_in_flight as usize;
        for x in self.frame_sync.drain(0..frames) {
            x.destroy(backend)?;
        }
        for x in self.image_sync.drain(0..images) {
            x.destroy(backend)?;
        }
        for (_, x) in self.meshes.drain() {
            x.destroy(backend)?;
        }
        for (_, x) in self.material_bases.drain() {
            x.destroy(backend)?;
        }
        for (_, x) in self.transforms.drain() {
            x.destroy(backend)?;
        }
        for (_, x) in self.cameras.drain() {
            x.destroy(backend)?;
        }
        Ok(())
    }
}

fn create_frame_sync(
    backend: &mut ActiveGraphicsBackend,
    frames_in_flight: usize,
) -> Result<Vec<RendererFrameSync>, BackendError> {
    (0..frames_in_flight).map(|_| RendererFrameSync::new(backend)).collect()
}

fn create_image_sync(
    backend: &mut ActiveGraphicsBackend,
    image_count: usize,
) -> Result<Vec<RendererImageSync>, BackendError> {
    (0..image_count).map(|_| RendererImageSync::new(backend)).collect()
}

fn create_commad_lists(
    backend: &mut ActiveGraphicsBackend,
    frames_in_flight: usize,
) -> Result<Vec<CommandList>, BackendError> {
    (0..frames_in_flight).map(|_| backend.create_command_list()).collect()
}

/// ECS resource flag indicating that size-dependent renderer resources must be recreated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ResizeFlag(
    /// Whether a resize is pending.
    pub bool,
);

/// Initializes the built-in renderer and registers its ECS resources.
///
/// # Errors
///
/// - [`RendererError::ResourceNotFound`] if a required ECS resource is missing or already borrowed.
/// - [`RendererError::Renderpass`], [`RendererError::Image`], [`RendererError::Framebuffer`], [`RendererError::Shader`], [`RendererError::Pipeline`], [`RendererError::IntegratedImage`], [`RendererError::Buffer`], or [`RendererError::Backend`] if creating a renderer resource fails.
pub fn init_renderer(ctx: Ctx) -> Result<(), SystemError> {
    let renderer = {
        let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
        let window = ctx.resources.get::<Window>().to_err()?;

        let shadow = RendererShadows::new(&mut backend)?;
        let light = RendererLights::new(&mut backend)?;

        let surface_format = backend.get_surface_format();
        let renderpass = RenderpassBuilder::new()
            .attachment(RenderpassAttachment {
                attachment_type: RenderpassAttachmentType::Color,
                image_format: surface_format,
                clear_value: RenderpassClearValue::Color(0.0, 0.0, 0.0, 0.0),
                load_op: RenderpassAttachmentLoadOp::Clear,
                store_op: RenderpassAttachmentStoreOp::Store,
            })
            .attachment(RenderpassAttachment {
                attachment_type: RenderpassAttachmentType::Depth,
                image_format: ImageFormat::D32,
                clear_value: RenderpassClearValue::Depth(1.0),
                load_op: RenderpassAttachmentLoadOp::Clear,
                store_op: RenderpassAttachmentStoreOp::DontCare,
            })
            .build(&mut backend)?;
        let present_image_handles = backend.present_images();
        let present_images = present_image_handles
            .into_iter()
            .map(|img| PresentImage::new(&mut backend, img))
            .collect::<Result<Vec<_>, _>>()?;
        let depth_image = DepthImage::new(&mut backend, ImageSize::new(window.size())?)?;
        let framebuffers = present_images
            .iter()
            .map(|present_image| {
                FramebufferBuilder::new()
                    .attachment(present_image.image_view_handle())
                    .attachment(depth_image.image_view_handle())
                    .size(window.size())
                    .renderpass(renderpass.handle())
                    .build(&mut backend)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let frames_in_flight = 3;
        let frame_sync = create_frame_sync(&mut backend, frames_in_flight)?;
        let image_sync = create_image_sync(&mut backend, present_images.len())?;
        let command_lists = create_commad_lists(&mut backend, frames_in_flight)?;

        Renderer::new(
            shadow,
            light,
            renderpass,
            present_images,
            depth_image,
            framebuffers,
            frame_sync,
            image_sync,
            command_lists,
            3,
        )
    };
    ctx.resources.add(renderer);
    ctx.resources.add_dependency::<Renderer, ActiveGraphicsBackend>()?;
    Ok(())
}

fn recreate_size_dependent_components(
    backend: &mut ActiveGraphicsBackend,
    window: &Window,
    renderer: &mut Renderer,
) -> Result<(), RendererError> {
    backend.wait_idle();
    backend.handle_resize(window)?;

    let new_swapchain_image_handles = backend.present_images();
    for (new_present_image_handle, present_image) in
        new_swapchain_image_handles.into_iter().zip(renderer.present_images.iter_mut())
    {
        present_image.recreate(backend, new_present_image_handle)?;
    }
    renderer.depth_image.recreate(backend, ImageSize::new(window.size())?)?;
    let mut new_framebuffers = renderer
        .present_images
        .iter()
        .map(|present_image| {
            FramebufferBuilder::new()
                .attachment(present_image.image_view_handle())
                .attachment(renderer.depth_image.image_view_handle())
                .size(window.size())
                .renderpass(renderer.renderpass.handle())
                .build(backend)
        })
        .collect::<Result<Vec<_>, _>>()?;

    for framebuffer in renderer.framebuffers.drain(0..renderer.framebuffers.len()) {
        framebuffer.destroy(backend)?;
    }

    renderer.framebuffers.append(&mut new_framebuffers);
    Ok(())
}

/// Renders the current frame and presents it to the window.
///
/// Returns successfully without rendering if the window is minimized or a resize is being applied.
///
/// # Errors
///
/// - [`RendererError::ResourceNotFound`] if a required ECS resource is missing or already borrowed.
/// - [`RendererError::MeshDataNotFound`], [`RendererError::MaterialDataNotFound`], [`RendererError::MaterialBaseNotFound`], [`RendererError::CameraDataNotFound`], or [`RendererError::TransformDataNotFound`] if a draw references an unknown ID.
/// - [`RendererError::Backend`], [`RendererError::Image`], [`RendererError::Framebuffer`], or [`RendererError::Renderpass`] if resizing or rendering fails.
///
/// # Panics
///
/// Panics if the current frame or present index is out of range for the renderer's synchronization objects, framebuffers, or command lists.
pub fn render(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
    let window = ctx.resources.get::<Window>().to_err()?;
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let mut resize_flag = ctx.resources.get_mut::<ResizeFlag>().to_err()?;

    if window.minimized() {
        return Ok(());
    }

    if resize_flag.0 {
        recreate_size_dependent_components(&mut backend, &window, &mut renderer)?;
        resize_flag.0 = false;
        return Ok(());
    }

    let command_buffer_fence =
        renderer.frame_sync[renderer.current_frame as usize].command_buffer_fence;
    backend.wait_fence(command_buffer_fence)?;

    let present_index = backend.start_frame(
        renderer.frame_sync[renderer.current_frame as usize].image_available_semaphore,
    )?;
    backend
        .reset_fence(renderer.frame_sync[renderer.current_frame as usize].command_buffer_fence)?;
    let current_frame = renderer.current_frame;

    renderer.command_lists[current_frame as usize].reset();
    let mut command_list = renderer.command_lists[current_frame as usize].clone();

    //
    //  SHADOW PASS
    //

    let shadow = &renderer.shadow;
    let light = &renderer.light;
    command_list.cmd(Command::Begin);
    command_list
        .cmd(Command::BeginRenderpass(shadow.renderpass.handle(), shadow.framebuffer.handle()));
    for draw in renderer.draw_queue.iter() {
        match draw {
            Draw::MeshAndMaterial(MeshAndMaterial {
                mesh,
                camera,
                camera_transform,
                transform,
                ..
            }) => {
                let material = shadow.material();
                let material_base = shadow.material_base();
                let mesh =
                    renderer.meshes.get(*mesh).ok_or(RendererError::MeshDataNotFound(*mesh))?;
                let camera = renderer
                    .cameras
                    .get(*camera)
                    .ok_or(RendererError::CameraDataNotFound(*camera))?;
                let camera_transform = renderer
                    .transforms
                    .get(*camera_transform)
                    .ok_or(RendererError::TransformDataNotFound(*camera_transform))?;
                let transform = renderer
                    .transforms
                    .get(*transform)
                    .ok_or(RendererError::TransformDataNotFound(*transform))?;
                material.bind(
                    &mut command_list,
                    material_base,
                    camera,
                    camera_transform,
                    transform,
                    light,
                    shadow,
                );
                mesh.record_commands_instanced(&mut command_list, light.data.light_count);
            },
        }
    }
    command_list.cmd(Command::EndRenderpass);

    //
    //  FORWARD COLOR PASS
    //

    let framebuffer = &renderer.framebuffers[present_index as usize];
    let renderpass = &renderer.renderpass;
    command_list.cmd(Command::BeginRenderpass(renderpass.handle(), framebuffer.handle()));
    for draw in renderer.draw_queue.iter() {
        match draw {
            Draw::MeshAndMaterial(MeshAndMaterial {
                mesh,
                material,
                camera,
                camera_transform,
                transform,
            }) => {
                let material = renderer
                    .materials
                    .get(*material)
                    .ok_or(RendererError::MaterialDataNotFound(*material))?;
                let material_base = renderer
                    .material_bases
                    .get(material.material_base_id())
                    .ok_or(RendererError::MaterialBaseNotFound(material.material_base_id()))?;
                let mesh =
                    renderer.meshes.get(*mesh).ok_or(RendererError::MeshDataNotFound(*mesh))?;
                let camera = renderer
                    .cameras
                    .get(*camera)
                    .ok_or(RendererError::CameraDataNotFound(*camera))?;
                let camera_transform = renderer
                    .transforms
                    .get(*camera_transform)
                    .ok_or(RendererError::TransformDataNotFound(*camera_transform))?;
                let transform = renderer
                    .transforms
                    .get(*transform)
                    .ok_or(RendererError::TransformDataNotFound(*transform))?;
                material.bind(
                    &mut command_list,
                    material_base,
                    camera,
                    camera_transform,
                    transform,
                    light,
                    shadow,
                );
                mesh.record_commands(&mut command_list);
            },
        }
    }
    command_list.cmd(Command::EndRenderpass);

    command_list.cmd(Command::End);

    backend.submit_commands(
        &command_list,
        &[renderer.frame_sync[current_frame as usize].image_available_semaphore],
        &[renderer.image_sync[present_index as usize].rendering_complete_semaphore],
        renderer.frame_sync[current_frame as usize].command_buffer_fence,
    )?;

    backend.end_frame(
        &[renderer.image_sync[present_index as usize].rendering_complete_semaphore],
        present_index,
    )?;

    renderer.current_frame = (current_frame + 1) % renderer.frames_in_flight;
    renderer.command_lists[current_frame as usize] = command_list;
    Ok(())
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
enum EnqueueMeshDrawError {
    #[error("mesh asset not loaded")]
    MeshAssetNotLoaded,
    #[error("material asset not loaded")]
    MaterialAssetNotLoaded,
}

fn enqueue_mesh_draw(ctx: Ctx) -> Result<(), SystemError> {
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let mut cameras = ctx.world.query::<(Transform, Camera)>()?;
    let mut mesh_renderers = ctx.world.query::<(Transform, MeshRenderer)>()?;

    for (_, (camera_transform, camera)) in cameras.iter() {
        for (_, (transform, mesh_renderer)) in mesh_renderers.iter() {
            let mesh_asset = mesh_renderer
                .mesh
                .resolve(ctx.assets)
                .ok_or(EnqueueMeshDrawError::MeshAssetNotLoaded)?;
            let material_asset = mesh_renderer
                .material
                .resolve(ctx.assets)
                .ok_or(EnqueueMeshDrawError::MaterialAssetNotLoaded)?;

            renderer.draw_queue.push(Draw::MeshAndMaterial(MeshAndMaterial {
                mesh: mesh_asset.data_id,
                material: material_asset.material_id,
                camera: camera.id(),
                camera_transform: camera_transform.id(),
                transform: transform.id(),
            }));
        }
    }
    Ok(())
}

fn clear_queue(ctx: Ctx) -> Result<(), SystemError> {
    ctx.resources.get_mut::<Renderer>().to_err()?.draw_queue.clear();
    Ok(())
}

fn destroy_renderer(ctx: Ctx) -> Result<(), SystemError> {
    let renderer = ctx.resources.remove::<Renderer>()?;
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;

    backend.wait_idle();
    renderer.destroy(&mut backend)?;
    Ok(())
}

/// Errors produced by the built-in renderer.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RendererError {
    /// A required ECS resource was not found or was already borrowed.
    #[error("resource '{0}' not found or already borrowed")]
    ResourceNotFound(&'static str),
    /// Mesh data with the given ID was not found.
    #[error("mesh data {0} not found")]
    MeshDataNotFound(u32),
    /// Material data with the given ID was not found.
    #[error("material data {0} not found")]
    MaterialDataNotFound(u32),
    /// Material base with the given ID was not found.
    #[error("material base {0} not found")]
    MaterialBaseNotFound(u32),
    /// Camera data with the given ID was not found.
    #[error("camera data {0} not found")]
    CameraDataNotFound(u32),
    /// Transform data with the given ID was not found.
    #[error("transform data {0} not found")]
    TransformDataNotFound(u32),
    /// A mesh asset has not been loaded.
    #[error("mesh asset not loaded")]
    MeshAssetNotLoaded,
    /// A graphics backend error occurred.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// A buffer error occurred.
    #[error(transparent)]
    Buffer(#[from] BufferError),
    /// A pipeline error occurred.
    #[error(transparent)]
    Pipeline(#[from] PipelineError),
    /// A renderpass error occurred.
    #[error(transparent)]
    Renderpass(#[from] RenderpassError),
    /// A framebuffer error occurred.
    #[error(transparent)]
    Framebuffer(#[from] FramebufferError),
    /// An image error occurred.
    #[error(transparent)]
    Image(#[from] ImageError),
    /// A fence error occurred.
    #[error(transparent)]
    Fence(#[from] GpuCpuFenceError),
    /// A semaphore error occurred.
    #[error(transparent)]
    Semaphore(#[from] GpuSemaphoreError),
    /// An integrated image error occurred.
    #[error(transparent)]
    IntegratedImage(#[from] IntegratedImageError),
    /// A shader error occurred.
    #[error(transparent)]
    Shader(#[from] ShaderError),
    /// A window error occurred.
    #[error(transparent)]
    Window(#[from] WindowError),
    /// An event loop access error occurred.
    #[error(transparent)]
    EventLoopAccess(#[from] EventLoopAccessError),
    /// An ECS world error occurred.
    #[error(transparent)]
    World(#[from] WorldError),
    /// An ECS resource error occurred.
    #[error(transparent)]
    Resource(#[from] ResourceError),
    /// A material asset has not been loaded.
    #[error("material asset not loaded")]
    MaterialAssetNotLoaded,
}
