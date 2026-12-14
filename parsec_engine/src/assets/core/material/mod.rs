use crate::{
    assets::{
        Asset, AssetError,
        core::shader::Shader,
        library::{AssetHandle, AssetLibrary, AssetLoadError},
    }, ecs::resources::Resources, renderer::material_data::{MaterialBase, MaterialData}, utils::{IdType, identifiable::IdStore},
};

#[derive(Debug)]
pub struct MaterialInput {
    vertex_shader_asset: String,
    fragment_shader_asset: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct MaterialCooked {
    vertex_shader_asset: String,
    fragment_shader_asset: String,
}

#[derive(Debug)]
pub struct Material {
    vertex_shader: AssetHandle<Shader>,
    fragment_shader: AssetHandle<Shader>,
    material_base_id: IdType,
    material_id: IdType,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialCookError {}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialLoadError {
    #[error("shader asset not found: {0}")]
    ShaderNotFound(AssetError),
}

impl Asset for Material {
    type Input = MaterialInput;
    type Cooked = MaterialCooked;
    type CookError = MaterialCookError;
    type LoadError = MaterialLoadError;

    const ASSET_TYPE: &'static str = "material";

    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        let MaterialInput { vertex_shader_asset, fragment_shader_asset } = input_data;
        Ok(MaterialCooked { vertex_shader_asset, fragment_shader_asset })
    }

    fn load(
        cooked: Self::Cooked,
        assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError> {
        let mut materials = resources.get_add::<IdStore<MaterialData>>(IdStore::default());
        let mut material_bases = resources.get_add::<IdStore<MaterialBase>>(IdStore::default());
        let vertex_shader = assets
            .load::<Shader>(&cooked.vertex_shader_asset, resources)
            .map_err(MaterialLoadError::ShaderNotFound)?;
        let fragment_shader = assets
            .load::<Shader>(&cooked.fragment_shader_asset, resources)
            .map_err(MaterialLoadError::ShaderNotFound)?;
    let material_base = MaterialBase::new(
        &mut backend,
        vertex_shader.resolve(assets).to_err()?.module.handle(),
        fragment_shader.resolve(assets).to_err()?.module.handle(),
        renderpass.0.handle(),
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
            vec![PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                PipelineShaderStage::Vertex,
            ])],
            vec![PipelineResourceBindingLayout::new(PipelineBindingType::UniformBuffer, &[
                PipelineShaderStage::Vertex,
            ])],
            vec![PipelineResourceBindingLayout::new(PipelineBindingType::StorageBuffer, &[
                PipelineShaderStage::Fragment,
                PipelineShaderStage::Vertex,
            ])],
            vec![PipelineResourceBindingLayout::new(PipelineBindingType::TextureSampler, &[
                PipelineShaderStage::Fragment,
            ])],
            vec![PipelineResourceBindingLayout::new(PipelineBindingType::TextureSampler, &[
                PipelineShaderStage::Fragment,
            ])],
        ],
        PipelineOptions::new::<DefaultVertex>(PipelineCullingMode::CullBack),
    )?;
        material_bases.push(mat)
        Ok(Material { vertex_shader, fragment_shader, material_base_id: (), material_id: () })
    }
}
