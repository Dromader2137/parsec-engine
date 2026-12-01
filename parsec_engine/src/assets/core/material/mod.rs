use crate::assets::Asset;

#[derive(Debug)]
pub struct MaterialInput {

}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct MaterialCooked {

}

#[derive(Debug)]
pub struct Material {

}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialCookError {

}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MaterialLoadError {

}

impl Asset for Material {
    type Input = MaterialInput;
    type Cooked = MaterialCooked;
    type CookError = MaterialCookError;
    type LoadError = MaterialLoadError;

    const ASSET_TYPE: &'static str = "material";

    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        
    }

    fn load(cooked: Self::Cooked, resources: &mut crate::ecs::resources::Resources) -> Result<Self, Self::LoadError> {
        
    }
}
