//! Module responsible for parsing `.material.ron` source files.

use crate::assets::{
    core::material::{Material, MaterialInput},
    library::AssetCookError,
    source_file::{AssetExtractContext, AssetSourceFileHandler, UsedAssetExtractContext},
};

/// Asset source file handler for `.material.ron` files.
pub struct MaterialRonFileHandler;

impl AssetSourceFileHandler for MaterialRonFileHandler {
    const EXTENSION: &'static str = "material.ron";

    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError> {
        if !ctx.subresource().is_empty() {
            return Err(AssetCookError::SubresourceNotFound);
        }
        let source = std::fs::read_to_string(ctx.source_path())?;
        let deserialized = ron::from_str::<MaterialInput>(&source)
            .map_err(|err| AssetCookError::Other(Box::new(err)))?;
        ctx.cook_asset::<Material>(deserialized)
    }
}
