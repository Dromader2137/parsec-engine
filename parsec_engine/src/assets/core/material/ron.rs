use std::path::Path;

use crate::assets::{
    core::material::{Material, MaterialInput}, library::AssetCookError, source_file::{AssetCookContext, AssetSourceFileHandler},
};

pub struct MaterialRonFileHandler;

impl AssetSourceFileHandler for MaterialRonFileHandler {
    const EXTENSION: &'static str = "material.ron";

    fn cook(asset_source_path: &Path, ctx: AssetCookContext) -> Result<(), AssetCookError> {
        let source = std::fs::read_to_string(asset_source_path)?;
        let deserialized = ron::from_str::<MaterialInput>(&source).map_err(|err| AssetCookError::Other(Box::new(err)))?;
        ctx.cook_asset::<Material>("", deserialized)?;
        Ok(())
    }
}
