//! Per-frame directional light data and its GPU storage buffer.
//!
//! This module defines [`DirectionalLightData`] for a single shadow-casting
//! directional light, [`RendererLightsData`] for the packed array of lights
//! uploaded to the GPU, and [`RendererLights`] which owns the backing storage
//! buffer and pipeline resource. The [`update_light_data`] system gathers light
//! components from the ECS world and uploads them each frame.

use crate::{
    ctx::Ctx,
    error::SystemError,
    graphics::{
        ActiveGraphicsBackend,
        buffer::{Buffer, BufferBuilder, BufferContent, BufferUsage},
        pipeline::{
            PipelineBindingType, PipelineResource, PipelineResourceBindingLayout,
            PipelineResourceLayout, PipelineResourceLayoutBuilder, PipelineShaderStage,
        },
    },
    math::{
        mat::Matrix4f,
        vec::{Vec2f, Vec3f, Vec4f},
    },
    renderer::{
        RendererError,
        components::{light::Light, transform::Transform},
        get_resource_mut,
    },
};

/// Maximum number of directional lights that can be stored at once.
pub const MAX_LIGHT_COUNT: usize = 4;

/// GPU-facing data for a single directional light.
#[derive(Debug, Default, Clone, Copy)]
#[repr(C)]
pub struct DirectionalLightData {
    world_to_light: Matrix4f,
    atlas_clip: Vec4f,
    direction: Vec4f,
    color: Vec4f,
}

/// Packed light data uploaded to the GPU as a storage buffer.
#[derive(Debug, Default, Clone, Copy)]
#[repr(C)]
pub struct RendererLightsData {
    /// Number of active lights stored in `data`.
    pub light_count: u32,
    _pad: [u32; 3],
    data: [DirectionalLightData; MAX_LIGHT_COUNT],
}

/// Owns the light storage buffer and its GPU pipeline resource.
pub struct RendererLights {
    /// CPU-side light data mirrored into the GPU buffer.
    pub data: RendererLightsData,
    data_buffer: Buffer,
    data_changed: bool,
    resource_layout: PipelineResourceLayout,
    /// Pipeline resource used to bind the light buffer during rendering.
    pub resource: PipelineResource,
}

impl RendererLights {
    /// Creates the light storage buffer and its pipeline resource on `backend`.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] wrapping
    ///   [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend) if the backend
    ///   fails to create the storage buffer.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if the
    ///   backend fails to create the resource layout.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if the
    ///   backend fails to create the pipeline resource.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if the
    ///   backend fails to bind the storage buffer to the pipeline resource.
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererLights, RendererError> {
        let data = RendererLightsData {
            light_count: 0,
            _pad: [0; 3],
            data: std::array::from_fn(|_| DirectionalLightData::default()),
        };

        let data_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Storage])
            .data(BufferContent::from_slice(&[data]))
            .build(backend)?;

        let resource_layout = PipelineResourceLayoutBuilder::new()
            .binding(PipelineResourceBindingLayout::new(PipelineBindingType::StorageBuffer, &[
                PipelineShaderStage::Vertex,
                PipelineShaderStage::Fragment,
            ]))
            .build(backend)?;

        let resource = resource_layout.create_resource(backend)?;
        resource.bind_buffer(backend, data_buffer.handle(), 0)?;

        Ok(RendererLights { data, data_buffer, data_changed: false, resource_layout, resource })
    }

    /// Appends a directional light to the light data array.
    ///
    /// The light is placed into the next slot determined by
    /// [`RendererLightsData::light_count`] and marks the data as changed.
    ///
    /// # Panics
    ///
    /// Panics if more than [`MAX_LIGHT_COUNT`] (4) lights have been added
    /// without calling [`Self::clear_data`], because the light index exceeds
    /// the fixed-size `data` array and is used for unchecked indexing.
    pub fn add_light_data(
        &mut self,
        light_pos: Vec3f,
        light_dir: Vec3f,
        light_up: Vec3f,
        light_color: Vec3f,
        light_size: f32,
    ) {
        let light_idx = self.data.light_count as usize;
        let y = light_idx / 2;
        let x = light_idx % 2;
        let shadow_texture_from = Vec2f::new(x as f32, y as f32) / Vec2f::new(2.0, 1.0);
        let shadow_texture_to = Vec2f::new((x + 1) as f32, (y + 1) as f32) / Vec2f::new(2.0, 1.0);
        let world_to_light = Matrix4f::orthographic(0.0, 100.0, light_size, light_size)
            * Matrix4f::look_at(light_pos, light_dir, light_up);

        self.data.light_count += 1;
        self.data.data[light_idx].world_to_light = world_to_light;
        self.data.data[light_idx].direction =
            Vec4f::new(light_dir.x, light_dir.y, light_dir.z, 0.0);
        self.data.data[light_idx].color = light_color.into();
        self.data.data[light_idx].atlas_clip = Vec4f::new(
            shadow_texture_from.x,
            shadow_texture_from.y,
            shadow_texture_to.x,
            shadow_texture_to.y,
        );
        self.data_changed = true;
    }

    /// Resets the active light count to zero, discarding all stored lights.
    pub fn clear_data(&mut self) { self.data.light_count = 0; }

    /// Uploads the current CPU-side light data to the GPU storage buffer.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Backend`] if the backend fails to update the storage buffer.
    pub fn update_buffer(&self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        backend
            .update_buffer(self.data_buffer.handle(), BufferContent::from_slice(&[self.data]))?;
        Ok(())
    }

    /// Destroys the pipeline resource, its layout, and the storage buffer.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if the
    ///   backend fails to delete the pipeline resource.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if the
    ///   backend fails to delete the resource layout.
    /// - [`RendererError::Buffer`] wrapping
    ///   [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend) if the backend
    ///   fails to delete the storage buffer.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        self.resource.destroy(backend)?;
        self.resource_layout.destroy(backend)?;
        self.data_buffer.destroy(backend)?;
        Ok(())
    }
}

/// Gathers all `(Light, Transform)` entities and uploads their data to the GPU.
///
/// Clears the existing light data, adds each entity's light, then updates the
/// storage buffer.
///
/// # Errors
///
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   `ActiveGraphicsBackend` resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if the
///   [`RendererLights`] resource is missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::World`] if querying `(Light, Transform)`
///   entities fails with [`WorldError::Query`](crate::ecs::world::WorldError::Query).
/// - [`SystemError`] wrapping [`RendererError::Backend`] if the backend fails to
///   update the storage buffer.
///
/// # Panics
///
/// Panics if the world contains more than [`MAX_LIGHT_COUNT`] (4) lights, as
/// each light is added via [`RendererLights::add_light_data`], which performs
/// unchecked indexing beyond the fixed-size light array.
pub fn update_light_data(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = get_resource_mut::<ActiveGraphicsBackend>(ctx.resources)?;
    let mut light_data = get_resource_mut::<RendererLights>(ctx.resources)?;
    let mut lights = ctx.world.query::<(Light, Transform)>().map_err(RendererError::from)?;

    light_data.clear_data();
    for (_, (light, transfrom)) in lights.iter() {
        light_data.add_light_data(transfrom.position, light.direction, light.up, light.color, 20.0);
    }
    light_data.update_buffer(&mut backend)?;
    Ok(())
}
