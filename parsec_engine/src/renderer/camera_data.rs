use std::collections::hash_map::Entry;

use crate::{
    create_counter,
    ctx::Ctx,
    ecs::world::query::Mut,
    error::{NoneToErr, SystemError},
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
    renderer::{Renderer, RendererError, components::camera::Camera},
    utils::{IdType, identifiable::Identifiable},
};

pub struct CameraData {
    camera_data_id: IdType,
    pub projection_matrix: Matrix4f,
    pub projection_buffer: Buffer,
    projection_layout: PipelineResourceLayout,
    pub projection_resource: PipelineResource,
}

create_counter! {ID_COUNTER}
impl CameraData {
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

pub fn add_camera_data(ctx: Ctx) -> Result<(), SystemError> {
    let window = ctx.resources.get::<Window>().to_err()?;
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let mut cameras = ctx.world.query::<Mut<Camera>>()?;

    for (_, camera) in cameras.iter() {
        if let Entry::Vacant(e) = renderer.cameras.entry(camera.id()) {
            let camera_data = CameraData::new(
                &mut backend,
                &window,
                camera.vertical_fov,
                camera.near_clipping_plane,
                camera.far_clipping_plane,
            )?;
            e.insert(camera_data);
        }
    }

    Ok(())
}

pub fn update_camera_data(ctx: Ctx) -> Result<(), SystemError> {
    let window = ctx.resources.get::<Window>().to_err()?;
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let mut cameras = ctx.world.query::<Mut<Camera>>()?;

    let aspect_ratio = window.aspect_ratio();
    for (_, camera) in cameras.iter() {
        if let Some(camera_data) = renderer.cameras.get_mut(camera.id()) {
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
