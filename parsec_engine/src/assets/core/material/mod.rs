//! Material type, source file handler and asset definitions.
//!
//! A material references vertex and fragment shaders together with a list of
//! [`MaterialAttachment`]s that describe the pipeline resource bindings
//! exposed to those shaders.

pub mod ron;

use crate::{
    assets::{
        Asset, AssetError,
        core::{shader::Shader, texture::Texture},
        library::{AssetHandle, AssetLibrary},
    },
    ecs::resources::Resources,
    error::{NoneErr, NoneToErr},
    graphics::{
        ActiveGraphicsBackend,
        pipeline::{
            DefaultVertex, PipelineBindingType, PipelineCullingMode, PipelineError,
            PipelineOptions, PipelineResourceBindingLayout, PipelineResourceLayoutBuilder,
            PipelineShaderStage,
        },
    },
    renderer::{
        RendererError, RendererMainRenderpass,
        material_data::{MaterialBase, MaterialData, MaterialPipelineBinding},
    },
    utils::{IdType, identifiable::IdStore},
};

/// Deserialized input definition of a material asset before cooking.
#[derive(Debug, serde::Deserialize)]
pub struct MaterialInput {
    /// Asset name of the vertex shader used by the material.
    vertex_shader_asset: String,
    /// Asset name of the fragment shader used by the material.
    fragment_shader_asset: String,
    /// Resource attachments bound to the material pipeline.
    attachments: Vec<MaterialAttachment>,
}

/// Cooked representation of a material asset, ready to be loaded.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct MaterialCooked {
    /// Asset name of the vertex shader used by the material.
    vertex_shader_asset: String,
    /// Asset name of the fragment shader used by the material.
    fragment_shader_asset: String,
    /// Resource attachments bound to the material pipeline.
    attachments: Vec<MaterialAttachment>,
}

/// Pipeline resource binding attached to a material.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum MaterialAttachment {
    /// Per-model uniform data.
    ModelData,
    /// Per-view uniform data.
    ViewData,
    /// Projection uniform data.
    ProjectionData,
    /// Scene lights storage buffer.
    LightsData,
    /// Texture sampler identified by its asset name.
    Texture(String),
    /// Shadow map texture sampler.
    ShadowMap,
}

impl MaterialAttachment {
    fn get_layout(&self) -> Vec<PipelineResourceBindingLayout> {
        match self {
            MaterialAttachment::ModelData => vec![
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
            MaterialAttachment::ViewData => {
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                    PipelineShaderStage::Vertex,
                ])]
            },
            MaterialAttachment::ProjectionData => {
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                    PipelineShaderStage::Vertex,
                ])]
            },
            MaterialAttachment::LightsData => {
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::StorageBuffer, &[
                    PipelineShaderStage::Fragment,
                    PipelineShaderStage::Vertex,
                ])]
            },
            MaterialAttachment::Texture(_) => {
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::TextureSampler, &[
                    PipelineShaderStage::Fragment,
                ])]
            },
            MaterialAttachment::ShadowMap => {
                vec![PipelineResourceBindingLayout::new(PipelineBindingType::TextureSampler, &[
                    PipelineShaderStage::Fragment,
                ])]
            },
        }
    }

    fn get_binding(
        &self,
        assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<MaterialPipelineBinding, MaterialLoadError> {
        match self {
            MaterialAttachment::ModelData => Ok(MaterialPipelineBinding::Model),
            MaterialAttachment::ViewData => Ok(MaterialPipelineBinding::View),
            MaterialAttachment::ProjectionData => Ok(MaterialPipelineBinding::Projection),
            MaterialAttachment::LightsData => Ok(MaterialPipelineBinding::Light),
            MaterialAttachment::Texture(texture_asset_name) => {
                let texture_handle = assets
                    .load::<Texture>(texture_asset_name, resources)
                    .map_err(MaterialLoadError::TextureNotFound)?;
                let texture = texture_handle.resolve(assets).to_err()?;
                let mut backend = resources
                    .get_mut::<ActiveGraphicsBackend>()
                    .ok_or(MaterialLoadError::ResourceNotFound("ActiveGraphicsBackend"))?;
                let texture_binding = PipelineResourceLayoutBuilder::new()
                    .bindings(&[PipelineResourceBindingLayout::new(
                        PipelineBindingType::TextureSampler,
                        &[PipelineShaderStage::Fragment],
                    )])
                    .build(&mut backend)?
                    .create_resource(&mut backend)?;
                texture_binding.bind_sampler(
                    &mut backend,
                    texture.sampler_handle(),
                    texture.view_handle(),
                    0,
                )?;
                Ok(MaterialPipelineBinding::Generic(texture_binding.handle()))
            },
            MaterialAttachment::ShadowMap => Ok(MaterialPipelineBinding::ShadowMap),
        }
    }
}

/// A loaded material asset containing shader handles and store identifiers.
#[derive(Debug)]
pub struct Material {
    /// Handle to the material's vertex shader asset.
    pub vertex_shader: AssetHandle<Shader>,
    /// Handle to the material's fragment shader asset.
    pub fragment_shader: AssetHandle<Shader>,
    /// Identifier of the material base in the `IdStore<MaterialBase>` resource.
    pub material_base_id: IdType,
    /// Identifier of the material data in the `IdStore<MaterialData>` resource.
    pub material_id: IdType,
}

/// Error returned when cooking a material asset fails.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialCookError {}

/// Error returned when loading a material asset fails.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialLoadError {
    /// A referenced texture asset could not be loaded.
    #[error("texture asset not found: {0}")]
    TextureNotFound(AssetError),
    /// A referenced shader asset could not be loaded.
    #[error("shader asset not found: {0}")]
    ShaderNotFound(AssetError),
    /// A required engine resource was not present.
    #[error("resource not found: {0}")]
    ResourceNotFound(&'static str),
    /// A renderer operation failed.
    #[error(transparent)]
    RendererError(#[from] RendererError),
    /// A graphics pipeline operation failed.
    #[error(transparent)]
    PipelineError(#[from] PipelineError),
    /// A value was unexpectedly absent.
    #[error(transparent)]
    NoneErr(#[from] NoneErr),
}

impl Asset for Material {
    type Input = MaterialInput;
    type Cooked = MaterialCooked;
    type CookError = MaterialCookError;
    type LoadError = MaterialLoadError;

    const ASSET_TYPE: &'static str = "material";

    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        let MaterialInput { vertex_shader_asset, fragment_shader_asset, attachments } = input_data;
        Ok(MaterialCooked { vertex_shader_asset, fragment_shader_asset, attachments })
    }

    fn load(
        cooked: Self::Cooked,
        assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError> {
        let vertex_shader = assets
            .load::<Shader>(&cooked.vertex_shader_asset, resources)
            .map_err(MaterialLoadError::ShaderNotFound)?;
        let fragment_shader = assets
            .load::<Shader>(&cooked.fragment_shader_asset, resources)
            .map_err(MaterialLoadError::ShaderNotFound)?;
        let material_base = {
            let mut backend = resources
                .get_mut::<ActiveGraphicsBackend>()
                .ok_or(MaterialLoadError::ResourceNotFound("ActiveGraphicsBackend"))?;
            let renderpass = resources
                .get::<RendererMainRenderpass>()
                .ok_or(MaterialLoadError::ResourceNotFound("RendererMainRenderpass"))?;
            MaterialBase::new(
                &mut backend,
                vertex_shader.resolve(assets).to_err()?.module.handle(),
                fragment_shader.resolve(assets).to_err()?.module.handle(),
                renderpass.0.handle(),
                cooked.attachments.iter().map(|x| x.get_layout()).collect::<Vec<_>>(),
                PipelineOptions::new::<DefaultVertex>(PipelineCullingMode::CullBack),
            )
        }?;
        let material = MaterialData::new(
            &material_base,
            cooked
                .attachments
                .iter()
                .map(|x| x.get_binding(assets, resources))
                .collect::<Result<Vec<_>, _>>()?,
        );
        let mut materials = resources
            .get_mut::<IdStore<MaterialData>>()
            .ok_or(MaterialLoadError::ResourceNotFound("IdStore<MaterialData>"))?;
        let mut material_bases = resources
            .get_mut::<IdStore<MaterialBase>>()
            .ok_or(MaterialLoadError::ResourceNotFound("IdStore<MaterialBase>"))?;
        let material_base_id = material_bases.push(material_base);
        let material_id = materials.push(material);
        Ok(Material { vertex_shader, fragment_shader, material_base_id, material_id })
    }
}
