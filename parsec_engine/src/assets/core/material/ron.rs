//! Source file handler for parsing `.material.ron` material assets.
//!
//! Reads and deserializes RON material definitions and cooks them into
//! [`Material`] assets.

use crate::assets::{
    core::material::{Material, MaterialInput},
    library::AssetCookError,
    source_file::{AssetExtractContext, AssetSourceFileHandler, UsedAssetExtractContext},
};

/// Asset source file handler for `.material.ron` files.
///
/// Deserializes a [`MaterialInput`] from RON source text and cooks it into a
/// [`Material`].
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
