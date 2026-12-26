//! Shadow rendering resources.
//!
//! This module defines [`RendererShadows`], which owns the renderpass, shaders,
//! material, depth shadow texture, texture resource, and framebuffer used to
//! render shadow maps.

use parsec_engine_macros::embed_shader;

use crate::{
    graphics::{
        ActiveGraphicsBackend,
        framebuffer::{Framebuffer, FramebufferBuilder},
        image::{ImageAspect, ImageFormat, ImageSize, ImageUsage},
        pipeline::{
            PipelineBindingType, PipelineOptions, PipelineResource, PipelineResourceBindingLayout,
            PipelineResourceLayout, PipelineResourceLayoutBuilder, PipelineShaderStage,
        },
        renderpass::{
            Renderpass, RenderpassAttachment, RenderpassAttachmentLoadOp,
            RenderpassAttachmentStoreOp, RenderpassAttachmentType, RenderpassBuilder,
            RenderpassClearValue,
        },
        shader_module::{ShaderModule, ShaderModuleBuilder, ShaderType},
    },
    math::uvec::Vec2u,
    renderer::{
        RendererError,
        integrated_image::{IntegratedImage, IntegratedImageBuilder},
        material_data::{MaterialBase, MaterialData, MaterialPipelineBinding},
    },
};

/// Holds the GPU resources used to render shadows.
pub struct RendererShadows {
    vertex_shader: ShaderModule,
    fragment_shader: ShaderModule,
    material_base: MaterialBase,
    material: MaterialData,
    /// The renderpass used for shadow map rendering.
    pub renderpass: Renderpass,
    /// The framebuffer targeting the shadow texture.
    pub framebuffer: Framebuffer,
    shadow_texture: IntegratedImage,
    texture_resource_layout: PipelineResourceLayout,
    /// The resource binding the shadow texture sampler for sampling shadows.
    pub texture_resource: PipelineResource,
}

const SHADOW_VERT: &[u32] = embed_shader!(
    "vert",
    "
#version 450

struct DirLightData {
    mat4 world_to_light;
	vec4 atlas_clip;
    vec3 direction;
    vec3 color;
};

layout(set = 0, binding = 0) uniform Translation {
    mat4 matrix;
} translation;
layout(set = 0, binding = 1) uniform Scale {
    mat4 matrix;
} scale;
layout(set = 0, binding = 2) uniform Rotation {
    mat4 matrix;
} rotation;
layout(std140, set = 1, binding = 0) readonly buffer LightData {
    uint light_count;
    DirLightData data[32];
} lightData;

layout(location = 0) in vec3 inPosition;
layout(location = 1) in vec3 inNormal;
layout(location = 2) in vec3 inTangent;
layout(location = 3) in vec2 inUV;

out gl_PerVertex {
	vec4 gl_Position;
	float gl_ClipDistance[4];
};

void main() {
    vec4 pos =
        lightData.data[gl_InstanceIndex].world_to_light *
            translation.matrix *
            scale.matrix *
            rotation.matrix *
            vec4(inPosition, 1.0);
	vec2 lo = lightData.data[gl_InstanceIndex].atlas_clip.xy * 2.0 - 1.0;
	vec2 hi = lightData.data[gl_InstanceIndex].atlas_clip.zw * 2.0 - 1.0;
	pos.xy = lo + (pos.xy + 1.0) * (hi - lo) * 0.5;
    gl_ClipDistance[0] = pos.x - lo.x * pos.w;
    gl_ClipDistance[1] = hi.x * pos.w - pos.x;
    gl_ClipDistance[2] = pos.y - lo.y * pos.w;
    gl_ClipDistance[3] = hi.y * pos.w - pos.y;
	gl_Position = pos;
}
"
);

const SHADOW_FRAG: &[u32] = embed_shader!(
    "frag",
    "
#version 450

void main() {}
"
);

impl RendererShadows {
    /// Creates all shadow rendering resources on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Renderpass`] if the shadow renderpass cannot be
    ///   built, wrapping [`crate::graphics::renderpass::RenderpassError::Backend`].
    /// - [`RendererError::Shader`] if the vertex shader module cannot be built,
    ///   wrapping [`crate::graphics::shader_module::ShaderError::Backend`].
    /// - [`RendererError::Shader`] if the fragment shader module cannot be
    ///   built, wrapping [`crate::graphics::shader_module::ShaderError::Backend`].
    /// - [`RendererError::Pipeline`] if the material base resource layouts or
    ///   pipeline cannot be created, wrapping
    ///   [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Image`] if the shadow texture [`ImageSize`] has a zero
    ///   dimension, wrapping [`crate::graphics::image::ImageError::InvalidImageSize`].
    /// - [`RendererError::IntegratedImage`] if the shadow texture image or image
    ///   view cannot be created, wrapping
    ///   [`crate::renderer::integrated_image::IntegratedImageError::Image`]
    ///   (from [`crate::graphics::image::ImageError::Backend`]).
    /// - [`RendererError::IntegratedImage`] if the shadow texture sampler cannot
    ///   be created, wrapping
    ///   [`crate::renderer::integrated_image::IntegratedImageError::Sampler`]
    ///   (from [`crate::graphics::sampler::SamplerError::Backend`]).
    /// - [`RendererError::Pipeline`] if the texture resource layout cannot be
    ///   built, wrapping [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Pipeline`] if the texture resource cannot be created,
    ///   wrapping [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Pipeline`] if binding the shadow texture sampler
    ///   fails, wrapping [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Framebuffer`] if the framebuffer cannot be built,
    ///   wrapping [`crate::graphics::framebuffer::FramebufferError::Backend`].
    pub fn new(backend: &mut ActiveGraphicsBackend) -> Result<RendererShadows, RendererError> {
        let renderpass = RenderpassBuilder::new()
            .attachment(RenderpassAttachment {
                attachment_type: RenderpassAttachmentType::Depth,
                image_format: ImageFormat::D32,
                clear_value: RenderpassClearValue::Depth(1.0),
                load_op: RenderpassAttachmentLoadOp::Clear,
                store_op: RenderpassAttachmentStoreOp::Store,
            })
            .build(backend)?;
        let vertex_shader = ShaderModuleBuilder::new()
            .code(SHADOW_VERT)
            .shader_type(ShaderType::Vertex)
            .build(backend)?;
        let fragment_shader = ShaderModuleBuilder::new()
            .code(SHADOW_FRAG)
            .shader_type(ShaderType::Fragment)
            .build(backend)?;
        let material_base = MaterialBase::new(
            &mut *backend,
            vertex_shader.handle(),
            fragment_shader.handle(),
            renderpass.handle(),
            vec![
                vec![
                    PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                        PipelineShaderStage::Vertex,
                    ]),
                    PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                        PipelineShaderStage::Vertex,
                    ]),
                    PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                        PipelineShaderStage::Vertex,
                    ]),
                ],
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::StorageBuffer, &[
                    PipelineShaderStage::Vertex,
                    PipelineShaderStage::Fragment,
                ])],
            ],
            PipelineOptions::default(),
        )?;

        let texture_size = 1 << 12;

        let material = MaterialData::new(&material_base, vec![
            MaterialPipelineBinding::Model,
            MaterialPipelineBinding::Light,
        ]);

        let shadow_texture = IntegratedImageBuilder::default()
            .size(ImageSize::new(Vec2u::new(texture_size << 1, texture_size))?)
            .format(ImageFormat::D32)
            .aspect(ImageAspect::Depth)
            .usage(&[ImageUsage::DepthAttachment, ImageUsage::Sampled])
            .build(backend)?;

        let texture_resource_layout = PipelineResourceLayoutBuilder::new()
            .bindings(&[PipelineResourceBindingLayout {
                binding_type: PipelineBindingType::TextureSampler,
                shader_stages: vec![PipelineShaderStage::Fragment],
            }])
            .build(backend)?;

        let texture_resource = texture_resource_layout.create_resource(backend)?;

        texture_resource.bind_sampler(
            backend,
            shadow_texture.sampler().handle(),
            shadow_texture.view().handle(),
            0,
        )?;

        let framebuffer = FramebufferBuilder::new()
            .attachment(shadow_texture.view().handle())
            .size(Vec2u::new(texture_size << 1, texture_size))
            .renderpass(renderpass.handle())
            .build(backend)?;

        Ok(RendererShadows {
            shadow_texture,
            renderpass,
            material,
            material_base,
            vertex_shader,
            fragment_shader,
            texture_resource_layout,
            texture_resource,
            framebuffer,
        })
    }

    /// Destroys all resources owned by this value on the given graphics
    /// backend. Destruction stops at the first failure, leaving later resources
    /// undestroyed.
    ///
    /// # Errors
    ///
    /// - [`RendererError::Pipeline`] if destroying the texture resource fails,
    ///   wrapping [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Pipeline`] if destroying the texture resource layout
    ///   fails, wrapping [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::IntegratedImage`] if destroying the shadow texture
    ///   image or image view fails, wrapping
    ///   [`crate::renderer::integrated_image::IntegratedImageError::Image`]
    ///   (from [`crate::graphics::image::ImageError::Backend`]).
    /// - [`RendererError::IntegratedImage`] if destroying the shadow texture
    ///   sampler fails, wrapping
    ///   [`crate::renderer::integrated_image::IntegratedImageError::Sampler`]
    ///   (from [`crate::graphics::sampler::SamplerError::Backend`]).
    /// - [`RendererError::Framebuffer`] if destroying the framebuffer fails,
    ///   wrapping [`crate::graphics::framebuffer::FramebufferError::Backend`].
    /// - [`RendererError::Renderpass`] if destroying the renderpass fails,
    ///   wrapping [`crate::graphics::renderpass::RenderpassError::Backend`].
    /// - [`RendererError::Pipeline`] if destroying the material base pipeline
    ///   or its resource layouts fails, wrapping
    ///   [`crate::graphics::pipeline::PipelineError::Backend`].
    /// - [`RendererError::Shader`] if destroying the fragment shader module
    ///   fails, wrapping [`crate::graphics::shader_module::ShaderError::Backend`].
    /// - [`RendererError::Shader`] if destroying the vertex shader module
    ///   fails, wrapping [`crate::graphics::shader_module::ShaderError::Backend`].
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), RendererError> {
        self.texture_resource.destroy(backend)?;
        self.texture_resource_layout.destroy(backend)?;
        self.shadow_texture.destroy(backend)?;
        self.framebuffer.destroy(backend)?;
        self.renderpass.destroy(backend)?;
        // TODO maybe cleanup shadow material
        self.material_base.destroy(backend)?;
        self.fragment_shader.destroy(backend)?;
        self.vertex_shader.destroy(backend)?;
        Ok(())
    }

    /// Returns the material data used for shadow rendering.
    pub(crate) fn material(&self) -> &MaterialData { &self.material }

    /// Returns the material base used for shadow rendering.
    pub(crate) fn material_base(&self) -> &MaterialBase { &self.material_base }
}
