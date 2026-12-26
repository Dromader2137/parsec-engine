//! GPU transform data management for renderer entities.
//!
//! This module defines [`TransformData`], which stores per-transform matrices
//! and their GPU uniform buffers and pipeline resources, along with
//! [`TransformDataManager`] for mapping transform components to stored data.
//! It also provides systems to create and synchronize transform data from the
//! ECS world.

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
    },
    math::{mat::Matrix4f, quat::Quat, vec::Vec3f},
    renderer::{RendererError, components::transform::Transform, get_resource, get_resource_mut},
    utils::{
        IdType,
        identifiable::{IdStore, Identifiable},
    },
};

/// GPU-backed transform matrices, buffers, and resources for a single transform.
pub struct TransformData {
    transform_data_id: IdType,
    /// The translation matrix derived from the transform position.
    pub translation_matrix: Matrix4f,
    /// The scale matrix derived from the transform scale.
    pub scale_matrix: Matrix4f,
    /// The rotation matrix derived from the transform rotation.
    pub rotation_matrix: Matrix4f,
    /// Uniform buffer holding [`Self::translation_matrix`].
    pub translation_buffer: Buffer,
    /// Uniform buffer holding [`Self::scale_matrix`].
    pub scale_buffer: Buffer,
    /// Uniform buffer holding [`Self::rotation_matrix`].
    pub rotation_buffer: Buffer,
    model_layout: PipelineResourceLayout,
    /// Pipeline resource binding the model transform buffers.
    pub model_resource: PipelineResource,
    /// The look-at matrix derived from the transform position and rotation.
    pub look_at_matrix: Matrix4f,
    /// Uniform buffer holding [`Self::look_at_matrix`].
    pub look_at_buffer: Buffer,
    look_at_layout: PipelineResourceLayout,
    /// Pipeline resource binding the look-at buffer.
    pub look_at_resource: PipelineResource,
}

/// Maps transform component IDs to the IDs of their stored [`TransformData`].
pub struct TransformDataManager {
    /// Mapping from transform component ID to [`TransformData`] ID.
    pub component_to_data: HashMap<u32, u32>,
}

create_counter! {ID_COUNTER}
impl TransformData {
    /// Creates transform data and its GPU buffers and pipeline resources from
    /// the given position, scale, and rotation.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] wrapping
    ///   [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend) if creating the
    ///   translation, scale, rotation, or look-at uniform buffer fails.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if creating
    ///   the model or look-at pipeline resource layout or pipeline resource, or binding a buffer
    ///   to either resource, fails.
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        position: Vec3f,
        scale: Vec3f,
        rotation: Quat,
    ) -> Result<TransformData, RendererError> {
        let translation_matrix = Matrix4f::translation(position);
        let translation_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Uniform])
            .data(BufferContent::from_slice(&[translation_matrix]))
            .build(backend)?;
        let scale_matrix = Matrix4f::scale(scale);
        let scale_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Uniform])
            .data(BufferContent::from_slice(&[scale_matrix]))
            .build(backend)?;
        let rotation_matrix = rotation.into_matrix();
        let rotation_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Uniform])
            .data(BufferContent::from_slice(&[scale_matrix]))
            .build(backend)?;
        let look_at_matrix =
            Matrix4f::look_at(position, Vec3f::FORWARD * rotation, Vec3f::UP * rotation);
        let look_at_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Uniform])
            .data(BufferContent::from_slice(&[scale_matrix]))
            .build(backend)?;
        let model_layout = PipelineResourceLayoutBuilder::new()
            .bindings(&[
                PipelineResourceBindingLayout {
                    binding_type: PipelineBindingType::UniformBuffer,
                    shader_stages: vec![PipelineShaderStage::Vertex],
                },
                PipelineResourceBindingLayout {
                    binding_type: PipelineBindingType::UniformBuffer,
                    shader_stages: vec![PipelineShaderStage::Vertex],
                },
                PipelineResourceBindingLayout {
                    binding_type: PipelineBindingType::UniformBuffer,
                    shader_stages: vec![PipelineShaderStage::Vertex],
                },
            ])
            .build(backend)?;
        let look_at_layout = PipelineResourceLayoutBuilder::new()
            .bindings(&[PipelineResourceBindingLayout {
                binding_type: PipelineBindingType::UniformBuffer,
                shader_stages: vec![PipelineShaderStage::Vertex],
            }])
            .build(backend)?;
        let model_resource = model_layout.create_resource(backend)?;
        let look_at_resource = look_at_layout.create_resource(backend)?;
        model_resource.bind_buffer(backend, translation_buffer.handle(), 0)?;
        model_resource.bind_buffer(backend, scale_buffer.handle(), 1)?;
        model_resource.bind_buffer(backend, rotation_buffer.handle(), 2)?;
        look_at_resource.bind_buffer(backend, look_at_buffer.handle(), 0)?;
        Ok(TransformData {
            transform_data_id: ID_COUNTER.next(),
            translation_matrix,
            scale_matrix,
            rotation_matrix,
            translation_buffer,
            scale_buffer,
            rotation_buffer,
            model_layout,
            model_resource,
            look_at_matrix,
            look_at_buffer,
            look_at_layout,
            look_at_resource,
        })
    }

    fn update_buffers_from_data(
        &mut self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<(), RendererError> {
        backend.update_buffer(
            self.translation_buffer.handle(),
            BufferContent::from_slice(&[self.translation_matrix]),
        )?;
        backend.update_buffer(
            self.scale_buffer.handle(),
            BufferContent::from_slice(&[self.scale_matrix]),
        )?;
        backend.update_buffer(
            self.rotation_buffer.handle(),
            BufferContent::from_slice(&[self.rotation_matrix]),
        )?;
        backend.update_buffer(
            self.look_at_buffer.handle(),
            BufferContent::from_slice(&[self.look_at_matrix]),
        )?;
        Ok(())
    }

    /// Destroys this transform data's buffers, pipeline resources, and resource
    /// layouts on the given backend.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] wrapping
    ///   [`BufferError::Backend`](crate::graphics::buffer::BufferError::Backend) if destroying any
    ///   of the transform's uniform buffers fails.
    /// - [`RendererError::Pipeline`] wrapping
    ///   [`PipelineError::Backend`](crate::graphics::pipeline::PipelineError::Backend) if
    ///   destroying the model or look-at pipeline resource or pipeline resource layout fails.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        self.translation_buffer.destroy(backend)?;
        self.scale_buffer.destroy(backend)?;
        self.rotation_buffer.destroy(backend)?;
        self.look_at_buffer.destroy(backend)?;
        self.model_resource.destroy(backend)?;
        self.look_at_resource.destroy(backend)?;
        self.model_layout.destroy(backend)?;
        self.look_at_layout.destroy(backend)?;
        Ok(())
    }
}

impl Identifiable for TransformData {
    fn id(&self) -> IdType { self.transform_data_id }
}

/// Creates [`TransformData`] for each transform component that does not yet
/// have an associated entry and records the mapping in [`TransformDataManager`].
///
/// # Errors
///
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if accessing the graphics
///   backend, transform data store, or transform data manager resource fails because it is
///   missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::World`] if querying transform components fails.
/// - [`SystemError`] wrapping [`RendererError::Buffer`] if creating a uniform buffer fails.
/// - [`SystemError`] wrapping [`RendererError::Pipeline`] if creating a pipeline resource layout
///   or pipeline resource, or binding a buffer, fails.
pub fn add_transform_data(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = get_resource_mut::<ActiveGraphicsBackend>(ctx.resources)?;
    let mut transforms_data = get_resource_mut::<IdStore<TransformData>>(ctx.resources)?;
    let mut transforms_data_manager = get_resource_mut::<TransformDataManager>(ctx.resources)?;
    let mut transforms = ctx.world.query::<Mut<Transform>>().map_err(RendererError::from)?;

    for (_, transform) in transforms.iter() {
        if let std::collections::hash_map::Entry::Vacant(e) =
            transforms_data_manager.component_to_data.entry(transform.transform_id())
        {
            let transform_data = TransformData::new(
                &mut backend,
                transform.position,
                transform.scale,
                transform.rotation,
            )?;
            let data_id = transforms_data.push(transform_data);
            e.insert(data_id);
        }
    }
    Ok(())
}

/// Updates the matrices, buffers, and resources of each managed transform
/// from the current transform component values.
///
/// # Errors
///
/// - [`SystemError`] wrapping [`RendererError::ResourceNotFound`] if accessing the graphics
///   backend, transform data store, or transform data manager resource fails because it is
///   missing or already borrowed.
/// - [`SystemError`] wrapping [`RendererError::World`] if querying transform components fails.
/// - [`SystemError`] wrapping [`RendererError::TransformDataNotFound`] if a transform's mapped
///   transform data ID is not found in the transform data store.
/// - [`SystemError`] wrapping [`RendererError::Backend`] if updating any uniform buffer fails.
pub fn update_transform_data(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = get_resource_mut::<ActiveGraphicsBackend>(ctx.resources)?;
    let mut transforms_data = get_resource_mut::<IdStore<TransformData>>(ctx.resources)?;
    let transforms_data_manager = get_resource::<TransformDataManager>(ctx.resources)?;
    let mut transforms = ctx.world.query::<Transform>().map_err(RendererError::from)?;

    for (_, transform) in transforms.iter() {
        if let Some(data_id) =
            transforms_data_manager.component_to_data.get(&transform.transform_id())
        {
            let data = transforms_data
                .get_mut(*data_id)
                .ok_or(RendererError::TransformDataNotFound(*data_id))?;
            data.translation_matrix = Matrix4f::translation(transform.position);
            data.scale_matrix = Matrix4f::scale(transform.scale);
            data.rotation_matrix = transform.rotation.into_matrix();
            data.look_at_matrix = Matrix4f::look_at(
                transform.position,
                Vec3f::FORWARD * transform.rotation,
                Vec3f::UP * transform.rotation,
            );
            data.update_buffers_from_data(&mut backend)?;
        }
    }
    Ok(())
}
