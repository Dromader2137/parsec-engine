//! Per-camera GPU projection data and the systems that maintain it.
//!
//! Each camera is associated with a [`CameraData`] instance holding its
//! projection matrix, uniform buffer, and pipeline resource. The
//! [`CameraDataManager`] maps camera component IDs to stored [`CameraData`]
//! identifiers, while [`add_camera_data`] and [`update_camera_data`] create and
//! refresh that data as cameras are added or modified.

use std::collections::HashMap;

use crate::{
    create_counter,
    ctx::Ctx,
    ecs::world::query::Mut,
    error::SystemError,
    graphics::{
        ActiveGraphicsBackend,
        buffer::{Buffer, BufferBuilder, BufferContent, BufferUsage},
        pipeline::{
            PipelineBindingType, PipelineResource, PipelineResourceBindingLayout,
            PipelineResourceLayout, PipelineResourceLayoutBuilder, PipelineShaderStage,
        },
        window::Window,
    },
    math::mat::Matrix4f,
    renderer::{RendererError, components::camera::Camera, get_resource, get_resource_mut},
    utils::{
        IdType,
        identifiable::{IdStore, Identifiable},
    },
};

/// Graphics data associated with a single camera.
///
/// Holds the camera's current projection matrix together with the uniform
/// buffer and pipeline resource used to expose it to shaders.
pub struct CameraData {
    camera_data_id: IdType,
    /// The camera's current perspective projection matrix.
    pub projection_matrix: Matrix4f,
    /// GPU uniform buffer containing the projection matrix.
    pub projection_buffer: Buffer,
    projection_layout: PipelineResourceLayout,
    /// Pipeline resource binding the projection buffer to the vertex stage.
    pub projection_resource: PipelineResource,
}

/// Maps camera component identifiers to their stored camera data identifiers.
pub struct CameraDataManager {
    /// Lookup from a camera's component ID to its index in the camera data store.
    pub component_to_data: HashMap<u32, u32>,
}

create_counter! {ID_COUNTER}
impl CameraData {
    /// Creates the GPU resources and projection matrix for a camera.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] if creating the projection buffer fails,
    ///   wrapping [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend).
    /// - [`RendererError::Pipeline`] if creating the projection resource
    ///   layout fails, wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
    /// - [`RendererError::Pipeline`] if creating the projection resource
    ///   fails, wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
    /// - [`RendererError::Pipeline`] if binding the projection resource to
    ///   the projection buffer fails, wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        window: &Window,
        vfov: f32,
        near: f32,
        far: f32,
    ) -> Result<CameraData, RendererError> {
        let projection_matrix = Matrix4f::perspective(vfov, window.aspect_ratio(), near, far);
        let projection_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Uniform])
            .data(BufferContent::from_slice(&[projection_matrix]))
            .build(backend)?;
        let projection_layout = PipelineResourceLayoutBuilder::new()
            .binding(PipelineResourceBindingLayout {
                binding_type: PipelineBindingType::UniformBuffer,
                shader_stages: vec![PipelineShaderStage::Vertex],
            })
            .build(backend)?;
        let projection_binding = projection_layout.create_resource(backend)?;
        projection_binding.bind_buffer(backend, projection_buffer.handle(), 0)?;
        Ok(CameraData {
            camera_data_id: ID_COUNTER.next(),
            projection_matrix,
            projection_buffer,
            projection_layout,
            projection_resource: projection_binding,
        })
    }

    /// Destroys the camera's GPU resources.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] if destroying the projection buffer fails,
    ///   wrapping [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend).
    /// - [`RendererError::Pipeline`] if destroying the projection resource
    ///   fails, wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
    /// - [`RendererError::Pipeline`] if destroying the projection layout
    ///   fails, wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        self.projection_buffer.destroy(backend)?;
        self.projection_resource.destroy(backend)?;
        self.projection_layout.destroy(backend)?;
        Ok(())
    }
}

impl Identifiable for CameraData {
    fn id(&self) -> IdType { self.camera_data_id }
}

/// System that creates [`CameraData`] for cameras that do not have it yet.
///
/// Iterates over all [`Camera`] components and, for each camera lacking an
/// entry in [`CameraDataManager::component_to_data`], creates its GPU data and
/// records the new mapping.
///
/// # Errors
///
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `Window` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `ActiveGraphicsBackend` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `IdStore<CameraData>` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `CameraDataManager` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::World`] if querying [`Camera`]
///   components fails.
/// - [`SystemError`] wrapping [`RendererError::Buffer`] if creating new
///   camera data fails to create the projection buffer, wrapping
///   [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend).
/// - [`SystemError`] wrapping [`RendererError::Pipeline`] if creating new
///   camera data fails to create or bind the projection resources, wrapping
///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend).
pub fn add_camera_data(ctx: Ctx) -> Result<(), SystemError> {
    let window = get_resource::<Window>(ctx.resources)?;
    let mut backend = get_resource_mut::<ActiveGraphicsBackend>(ctx.resources)?;
    let mut cameras_data = get_resource_mut::<IdStore<CameraData>>(ctx.resources)?;
    let mut camera_data_manager = get_resource_mut::<CameraDataManager>(ctx.resources)?;
    let mut cameras = ctx.world.query::<Mut<Camera>>().map_err(RendererError::from)?;

    for (_, camera) in cameras.iter() {
        if let std::collections::hash_map::Entry::Vacant(e) =
            camera_data_manager.component_to_data.entry(camera.camera_id())
        {
            let camera_data = CameraData::new(
                &mut backend,
                &window,
                camera.vertical_fov,
                camera.near_clipping_plane,
                camera.far_clipping_plane,
            )?;
            let data_id = cameras_data.push(camera_data);
            e.insert(data_id);
        }
    }

    Ok(())
}

/// System that refreshes the projection matrices of existing camera data.
///
/// For every [`Camera`] with an entry in
/// [`CameraDataManager::component_to_data`], recomputes its perspective
/// projection matrix using the current window aspect ratio and uploads it to
/// the camera's projection buffer.
///
/// # Errors
///
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `Window` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `ActiveGraphicsBackend` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `IdStore<CameraData>` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `CameraDataManager` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::World`] if querying [`Camera`]
///   components fails.
/// - [`SystemError`] wrapping [`RendererError::CameraDataNotFound`] if a
///   mapped camera data ID cannot be found in the `IdStore<CameraData>`.
/// - [`SystemError`] wrapping [`RendererError::Backend`] if uploading the
///   projection buffer fails in the graphics backend, wrapping
///   [`BackendError`](crate::graphics::backend::BackendError).
pub fn update_camera_data(ctx: Ctx) -> Result<(), SystemError> {
    let window = get_resource::<Window>(ctx.resources)?;
    let mut backend = get_resource_mut::<ActiveGraphicsBackend>(ctx.resources)?;
    let mut cameras_data = get_resource_mut::<IdStore<CameraData>>(ctx.resources)?;
    let camera_data_manager = get_resource::<CameraDataManager>(ctx.resources)?;
    let mut cameras = ctx.world.query::<Camera>().map_err(RendererError::from)?;

    let aspect_ratio = window.aspect_ratio();
    for (_, camera) in cameras.iter() {
        if let Some(data_id) = camera_data_manager.component_to_data.get(&camera.camera_id()) {
            let camera_data = cameras_data
                .get_mut(*data_id)
                .ok_or(RendererError::CameraDataNotFound(*data_id))?;
            camera_data.projection_matrix = Matrix4f::perspective(
                camera.vertical_fov,
                aspect_ratio,
                camera.near_clipping_plane,
                camera.far_clipping_plane,
            );
            backend
                .update_buffer(
                    camera_data.projection_buffer.handle(),
                    BufferContent::from_slice(&[camera_data.projection_matrix]),
                )
                .map_err(RendererError::from)?;
        }
    }

    Ok(())
}
