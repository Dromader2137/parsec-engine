//! Graphics pipeline definitions, builders, resource layouts, and vertex layouts.
//!
//! This module provides handles and wrappers for pipelines and pipeline resource
//! layouts backed by the active graphics backend, along with the configuration
//! types used to describe culling, shader stages, and vertex fields.

use crate::{
    graphics::{
        ActiveGraphicsBackend, backend::BackendError, buffer::BufferHandle, image::ImageViewHandle,
        renderpass::RenderpassHandle, sampler::SamplerHandle, shader_module::ShaderHandle,
    },
    math::vec::{Vec2f, Vec3f},
};

/// An opaque identifier for a graphics pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PipelineHandle {
    id: u32,
}

impl PipelineHandle {
    /// Creates a pipeline handle with the given identifier.
    pub fn new(id: u32) -> Self { Self { id } }
    /// Returns the underlying identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A graphics pipeline and its associated configuration and resource layouts.
#[derive(Debug)]
pub struct Pipeline {
    handle: PipelineHandle,
    resource_layouts: Vec<PipelineResourceLayoutHandle>,
    vertex_shader: ShaderHandle,
    fragment_shader: ShaderHandle,
    renderpass: RenderpassHandle,
    options: PipelineOptions,
}

impl Pipeline {
    fn new(
        handle: PipelineHandle,
        resource_layouts: Vec<PipelineResourceLayoutHandle>,
        vertex_shader: ShaderHandle,
        fragment_shader: ShaderHandle,
        renderpass: RenderpassHandle,
        options: PipelineOptions,
    ) -> Self {
        Self { handle, resource_layouts, vertex_shader, fragment_shader, renderpass, options }
    }

    /// Returns the handle identifying this pipeline.
    pub fn handle(&self) -> PipelineHandle { self.handle }
    /// Returns the underlying identifier of this pipeline.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Destroys this pipeline on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to delete the pipeline.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), PipelineError> {
        Ok(backend.delete_pipeline(self)?)
    }

    /// Returns the resource layout handles associated with this pipeline.
    pub fn layouts(&self) -> &[PipelineResourceLayoutHandle] { &self.resource_layouts }
    /// Returns the vertex shader handle used by this pipeline.
    pub fn vertex_shader(&self) -> ShaderHandle { self.vertex_shader }
    /// Returns the fragment shader handle used by this pipeline.
    pub fn fragment_shader(&self) -> ShaderHandle { self.fragment_shader }
    /// Returns the renderpass handle used by this pipeline.
    pub fn renderpass(&self) -> RenderpassHandle { self.renderpass }
    /// Returns the options used to configure this pipeline.
    pub fn options(&self) -> &PipelineOptions { &self.options }
}

/// A builder for configuring and creating a [`Pipeline`].
pub struct PipelineBuilder {
    resource_layouts: Vec<PipelineResourceLayoutHandle>,
    vertex_shader: Option<ShaderHandle>,
    fragment_shader: Option<ShaderHandle>,
    renderpass: Option<RenderpassHandle>,
    options: PipelineOptions,
}

impl Default for PipelineBuilder {
    fn default() -> Self { Self::new() }
}

impl PipelineBuilder {
    /// Creates a new pipeline builder with no shaders, renderpass, or layouts set.
    pub fn new() -> Self {
        Self {
            resource_layouts: Vec::new(),
            vertex_shader: None,
            fragment_shader: None,
            renderpass: None,
            options: PipelineOptions::default(),
        }
    }

    /// Appends a resource layout handle to this builder and returns it.
    pub fn resource_layout(mut self, resource_layout: PipelineResourceLayoutHandle) -> Self {
        self.resource_layouts.push(resource_layout);
        self
    }

    /// Appends all given resource layout handles to this builder and returns it.
    pub fn resource_layouts(mut self, resource_layouts: &[PipelineResourceLayoutHandle]) -> Self {
        self.resource_layouts.extend_from_slice(resource_layouts);
        self
    }

    /// Sets the vertex shader for this builder and returns it.
    pub fn vertex_shader(mut self, shader: ShaderHandle) -> Self {
        self.vertex_shader = Some(shader);
        self
    }

    /// Sets the fragment shader for this builder and returns it.
    pub fn fragment_shader(mut self, shader: ShaderHandle) -> Self {
        self.fragment_shader = Some(shader);
        self
    }

    /// Sets the renderpass for this builder and returns it.
    pub fn renderpass(mut self, renderpass: RenderpassHandle) -> Self {
        self.renderpass = Some(renderpass);
        self
    }

    /// Sets the culling mode in this builder's pipeline options and returns it.
    pub fn cull_mode(mut self, cull_mode: PipelineCullingMode) -> Self {
        self.options.culling_mode = cull_mode;
        self
    }

    /// Builds the pipeline on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::VertexShaderNotSet`] if no vertex shader was set.
    /// - Returns [`PipelineError::FragmentShaderNotSet`] if no fragment shader was set.
    /// - Returns [`PipelineError::RenderpassNotSet`] if no renderpass was set.
    /// - Returns [`PipelineError::Backend`] if the backend fails to create the pipeline.
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Pipeline, PipelineError> {
        let vs = self.vertex_shader.ok_or(PipelineError::VertexShaderNotSet)?;
        let fs = self.fragment_shader.ok_or(PipelineError::FragmentShaderNotSet)?;
        let renderpass = self.renderpass.ok_or(PipelineError::RenderpassNotSet)?;
        let handle = backend.create_pipeline(
            vs,
            fs,
            renderpass,
            &self.resource_layouts,
            self.options.clone(),
        )?;
        Ok(Pipeline::new(handle, self.resource_layouts, vs, fs, renderpass, self.options))
    }
}

/// An opaque identifier for a pipeline resource layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PipelineResourceLayoutHandle {
    id: u32,
}

impl PipelineResourceLayoutHandle {
    /// Creates a resource layout handle with the given identifier.
    pub fn new(id: u32) -> Self { Self { id } }
    /// Returns the underlying identifier of this handle.
    pub fn id(&self) -> u32 { self.id }

    /// Creates a pipeline resource instance for this layout on the given backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to create the pipeline
    ///   resource.
    pub fn create_resource(
        &self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<PipelineResource, PipelineError> {
        let handle = backend.create_pipeline_resource(*self)?;
        Ok(PipelineResource::new(handle, *self))
    }
}

/// A pipeline resource layout together with its binding descriptions.
#[derive(Debug)]
pub struct PipelineResourceLayout {
    handle: PipelineResourceLayoutHandle,
    bindings: Vec<PipelineResourceBindingLayout>,
}

impl PipelineResourceLayout {
    fn new(
        handle: PipelineResourceLayoutHandle,
        bindings: Vec<PipelineResourceBindingLayout>,
    ) -> Self {
        Self { handle, bindings }
    }

    /// Returns the handle identifying this resource layout.
    pub fn handle(&self) -> PipelineResourceLayoutHandle { self.handle }
    /// Returns the underlying identifier of this resource layout.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Destroys this resource layout on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to delete the pipeline
    ///   resource layout.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), PipelineError> {
        Ok(backend.delete_pipeline_resource_layout(self)?)
    }

    /// Returns the binding layouts described by this resource layout.
    pub fn bindings(&self) -> &[PipelineResourceBindingLayout] { &self.bindings }

    /// Creates a pipeline resource instance for this layout on the given backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to create the pipeline
    ///   resource.
    pub fn create_resource(
        &self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<PipelineResource, PipelineError> {
        self.handle.create_resource(backend)
    }
}

/// A builder for configuring and creating a [`PipelineResourceLayout`].
pub struct PipelineResourceLayoutBuilder {
    bindings: Vec<PipelineResourceBindingLayout>,
}

impl Default for PipelineResourceLayoutBuilder {
    fn default() -> Self { Self::new() }
}

impl PipelineResourceLayoutBuilder {
    /// Creates a new resource layout builder with no bindings.
    pub fn new() -> Self { Self { bindings: Vec::new() } }

    /// Appends a binding layout to this builder and returns it.
    pub fn binding(mut self, binding: PipelineResourceBindingLayout) -> Self {
        self.bindings.push(binding);
        self
    }

    /// Appends all given binding layouts to this builder and returns it.
    pub fn bindings(mut self, bindings: &[PipelineResourceBindingLayout]) -> Self {
        self.bindings.extend_from_slice(bindings);
        self
    }

    /// Builds the resource layout on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to create the pipeline
    ///   resource layout.
    pub fn build(
        self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<PipelineResourceLayout, PipelineError> {
        let handle = backend.create_pipeline_resource_layout(&self.bindings)?;
        Ok(PipelineResourceLayout::new(handle, self.bindings))
    }
}

/// An opaque identifier for a pipeline resource instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PipelineResourceHandle {
    id: u32,
}

impl PipelineResourceHandle {
    /// Creates a pipeline resource handle with the given identifier.
    pub fn new(id: u32) -> Self { Self { id } }
    /// Returns the underlying identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A pipeline resource instance associated with a resource layout.
#[derive(Debug)]
pub struct PipelineResource {
    handle: PipelineResourceHandle,
    layout: PipelineResourceLayoutHandle,
}

impl PipelineResource {
    fn new(handle: PipelineResourceHandle, layout: PipelineResourceLayoutHandle) -> Self {
        Self { handle, layout }
    }
    /// Returns the handle identifying this resource.
    pub fn handle(&self) -> PipelineResourceHandle { self.handle }
    /// Returns the layout handle this resource was created from.
    pub fn layout(&self) -> PipelineResourceLayoutHandle { self.layout }
    /// Returns the underlying identifier of this resource.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Destroys this pipeline resource on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to delete the pipeline
    ///   resource.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), PipelineError> {
        Ok(backend.delete_pipeline_resource(self)?)
    }

    /// Binds a buffer to the given binding index on the backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to bind the buffer.
    pub fn bind_buffer(
        &self,
        backend: &mut ActiveGraphicsBackend,
        buffer: BufferHandle,
        binding_idx: u32,
    ) -> Result<(), PipelineError> {
        Ok(backend.bind_buffer(self.handle, buffer, binding_idx)?)
    }

    /// Binds a sampler and image view to the given binding index on the backend.
    ///
    /// # Errors
    ///
    /// - Returns [`PipelineError::Backend`] if the backend fails to bind the sampler.
    pub fn bind_sampler(
        &self,
        backend: &mut ActiveGraphicsBackend,
        sampler: SamplerHandle,
        image_view: ImageViewHandle,
        binding_idx: u32,
    ) -> Result<(), PipelineError> {
        Ok(backend.bind_sampler(self.handle, sampler, image_view, binding_idx)?)
    }
}

/// Description of a resource binding and the shader stages that use it.
#[derive(Debug, Clone)]
pub struct PipelineResourceBindingLayout {
    /// The type of resource bound at this binding.
    pub binding_type: PipelineBindingType,
    /// The shader stages in which this binding is accessible.
    pub shader_stages: Vec<PipelineShaderStage>,
}

impl PipelineResourceBindingLayout {
    /// Creates a binding layout with the given type and shader stages.
    pub fn new(
        binding_type: PipelineBindingType,
        shader_stages: &[PipelineShaderStage],
    ) -> PipelineResourceBindingLayout {
        PipelineResourceBindingLayout { binding_type, shader_stages: shader_stages.to_vec() }
    }
}

/// The type of resource referenced by a pipeline binding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineBindingType {
    /// A uniform buffer binding.
    UniformBuffer,
    /// A texture sampler binding.
    TextureSampler,
    /// A storage buffer binding.
    StorageBuffer,
}

/// A programmable shader stage in a pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineShaderStage {
    /// The vertex shader stage.
    Vertex,
    /// The fragment shader stage.
    Fragment,
}

/// The face culling mode used during rasterization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineCullingMode {
    /// Disable face culling.
    None,
    /// Cull back-facing primitives.
    CullBack,
    /// Cull front-facing primitives.
    CullFront,
}

/// The format of an individual vertex field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VertexFieldFormat {
    /// A single 32-bit floating-point value.
    Float,
    /// A two-component floating-point vector.
    Vec2,
    /// A three-component floating-point vector.
    Vec3,
    /// A four-component floating-point vector.
    Vec4,
}

/// Description of a single field in a vertex layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VertexField {
    /// The format of this vertex field.
    pub format: VertexFieldFormat,
}

/// A vertex type that can describe its layout as a list of vertex fields.
pub trait Vertex: Clone + Copy {
    /// Returns the vertex fields describing this vertex type.
    fn fields() -> Vec<VertexField>;
}

/// The default vertex type containing position, normal, tangent, and texture coordinates.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct DefaultVertex {
    position: [f32; 3],
    normal: [f32; 3],
    tangent: [f32; 3],
    uv: [f32; 2],
}

impl Vertex for DefaultVertex {
    fn fields() -> Vec<VertexField> {
        vec![
            VertexField { format: VertexFieldFormat::Vec3 },
            VertexField { format: VertexFieldFormat::Vec3 },
            VertexField { format: VertexFieldFormat::Vec3 },
            VertexField { format: VertexFieldFormat::Vec2 },
        ]
    }
}

impl DefaultVertex {
    /// Creates a default vertex from a position, normal, and texture coordinate.
    ///
    /// The tangent is initialized to `(0.0, 1.0, 0.0)`.
    pub fn new(pos: Vec3f, nor: Vec3f, uv: Vec2f) -> DefaultVertex {
        DefaultVertex {
            position: [pos.x, pos.y, pos.z],
            normal: [nor.x, nor.y, nor.z],
            tangent: [0.0, 1.0, 0.0],
            uv: [uv.x, uv.y],
        }
    }
}

/// A vertex layout described by an ordered list of vertex fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineVertexLayout {
    /// The fields that make up the vertex layout.
    pub fields: Vec<VertexField>,
}

/// Options configuring a graphics pipeline's vertex layout and culling mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PipelineOptions {
    /// The vertex layout used by the pipeline.
    pub vertex_layout: PipelineVertexLayout,
    /// The face culling mode used by the pipeline.
    pub culling_mode: PipelineCullingMode,
}

impl Default for PipelineOptions {
    fn default() -> Self {
        PipelineOptions {
            vertex_layout: PipelineVertexLayout { fields: DefaultVertex::fields() },
            culling_mode: PipelineCullingMode::None,
        }
    }
}

impl PipelineOptions {
    /// Creates pipeline options using the vertex layout of `V` and the given culling mode.
    pub fn new<V: Vertex>(culling_mode: PipelineCullingMode) -> Self {
        Self { vertex_layout: PipelineVertexLayout { fields: V::fields() }, culling_mode }
    }
}

/// Errors that can occur while creating or using pipeline resources.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PipelineError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// The pipeline builder was missing a vertex shader.
    #[error("vertex shader not set")]
    VertexShaderNotSet,
    /// The pipeline builder was missing a fragment shader.
    #[error("fragment shader not set")]
    FragmentShaderNotSet,
    /// The pipeline builder was missing a renderpass.
    #[error("renderpass not set")]
    RenderpassNotSet,
}
