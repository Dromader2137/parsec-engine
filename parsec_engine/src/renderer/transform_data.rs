//! Module responsible for managing per-transform GPU data.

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
    },
    math::{mat::Matrix4f, quat::Quat, vec::Vec3f},
    renderer::{
        Renderer, RendererError,
        components::{camera::Camera, transform::Transform},
    },
    utils::{IdType, identifiable::Identifiable},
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

create_counter! {ID_COUNTER}
impl TransformData {
    /// Creates transform data and its GPU buffers and pipeline resources.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] if creating a uniform buffer fails.
    /// - [`RendererError::Pipeline`] if creating or binding a pipeline resource fails.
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

    fn update(&mut self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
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

    /// Destroys this transform data's buffers, pipeline resources, and resource layouts.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Buffer`] if destroying a uniform buffer fails.
    /// - [`RendererError::Pipeline`] if destroying a pipeline resource or layout fails.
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

/// Creates [`TransformData`] for transform components that do not have it yet.
///
/// # Errors
///
/// - [`RendererError::ResourceNotFound`] if a required ECS resource is missing or already borrowed.
/// - [`RendererError::World`] if querying transform components fails.
/// - [`RendererError::Buffer`] or [`RendererError::Pipeline`] if creating transform data fails.
pub fn add_transform_data(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let camera_position = {
        let mut camera = ctx.world.query::<(Camera, Transform)>().map_err(RendererError::from)?;
        let mut camera_iter = camera.iter();
        let (_, (_, camera_transform)) = camera_iter.next().to_err()?;
        camera_transform.position
    };
    let mut transforms = ctx.world.query::<Mut<Transform>>().map_err(RendererError::from)?;

    for (_, transform) in transforms.iter() {
        if let Entry::Vacant(e) = renderer.transforms.entry(transform.id()) {
            let transform_data = TransformData::new(
                &mut backend,
                (transform.position - camera_position).to_vec().to_vec3f(),
                transform.scale,
                transform.rotation,
            )?;
            e.insert(transform_data);
        }
    }
    Ok(())
}

/// Updates the matrices and buffers of each managed transform.
///
/// # Errors
///
/// - [`RendererError::ResourceNotFound`] if a required ECS resource is missing or already borrowed.
/// - [`RendererError::World`] if querying transform components fails.
/// - [`RendererError::TransformDataNotFound`] if a mapped transform data ID is not found.
/// - [`RendererError::Backend`] if updating a uniform buffer fails.
pub fn update_transform_data(ctx: Ctx) -> Result<(), SystemError> {
    let mut backend = ctx.resources.get_mut::<ActiveGraphicsBackend>().to_err()?;
    let mut renderer = ctx.resources.get_mut::<Renderer>().to_err()?;
    let camera_position = {
        let mut camera = ctx.world.query::<(Camera, Transform)>().map_err(RendererError::from)?;
        let mut camera_iter = camera.iter();
        let (_, (_, camera_transform)) = camera_iter.next().to_err()?;
        camera_transform.position
    };
    let mut transforms = ctx.world.query::<Mut<Transform>>().map_err(RendererError::from)?;

    for (_, transform) in transforms.iter() {
        if let Some(transform_data) = renderer.transforms.get_mut(transform.id()) {
            transform_data.translation_matrix =
                Matrix4f::translation((transform.position - camera_position).to_vec().to_vec3f());
            transform_data.scale_matrix = Matrix4f::scale(transform.scale);
            transform_data.rotation_matrix = transform.rotation.into_matrix();
            transform_data.look_at_matrix = Matrix4f::look_at(
                (transform.position - camera_position).to_vec().to_vec3f(),
                Vec3f::FORWARD * transform.rotation,
                Vec3f::UP * transform.rotation,
            );
            transform_data.update(&mut backend)?;
        }
    }
    Ok(())
}
