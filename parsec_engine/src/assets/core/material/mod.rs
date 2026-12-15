pub mod ron;

use crate::{
    assets::{
        Asset, AssetError,
        core::{shader::Shader, texture::Texture},
        library::{AssetHandle, AssetLibrary},
    }, ecs::resources::Resources, error::{NoneErr, NoneToErr}, graphics::{
        ActiveGraphicsBackend, backend::BackendError, pipeline::{
            DefaultVertex, PipelineBindingType, PipelineCullingMode, PipelineError, PipelineOptions, PipelineResourceBindingLayout, PipelineResourceLayoutBuilder, PipelineShaderStage,
        },
    }, renderer::{
        RendererError, RendererMainRenderpass,
        material_data::{MaterialBase, MaterialData, MaterialPipelineBinding},
    }, utils::{IdType, identifiable::IdStore},
};

#[derive(Debug, serde::Deserialize)]
pub struct MaterialInput {
    vertex_shader_asset: String,
    fragment_shader_asset: String,
    attachments: Vec<MaterialAttachment>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct MaterialCooked {
    vertex_shader_asset: String,
    fragment_shader_asset: String,
    attachments: Vec<MaterialAttachment>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum MaterialAttachment {
    ModelData,
    ViewData,
    ProjectionData,
    LightsData,
    Texture(String),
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
                let texture_handle = assets.load::<Texture>(texture_asset_name, resources).map_err(MaterialLoadError::TextureNotFound)?;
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
                backend
                    .bind_sampler(
                        texture_binding.handle(),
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

#[derive(Debug)]
pub struct Material {
    pub vertex_shader: AssetHandle<Shader>,
    pub fragment_shader: AssetHandle<Shader>,
    pub material_base_id: IdType,
    pub material_id: IdType,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialCookError {}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialLoadError {
    #[error("texture asset not found: {0}")]
    TextureNotFound(AssetError),
    #[error("shader asset not found: {0}")]
    ShaderNotFound(AssetError),
    #[error("resource not found: {0}")]
    ResourceNotFound(&'static str),
    #[error(transparent)]
    RendererError(#[from] RendererError),
    #[error(transparent)]
    PipelineError(#[from] PipelineError),
    #[error(transparent)]
    BackendError(#[from] BackendError),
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
