//! Module responsible for handling PNG texture source files.

use image::EncodableLayout;

use crate::assets::{
    core::texture::{Texture, TextureInput},
    library::AssetCookError,
    source_file::{AssetExtractContext, AssetSourceFileHandler, UsedAssetExtractContext},
};

/// Asset source file handler for `.png` files.
pub struct PngFileHandler;

impl AssetSourceFileHandler for PngFileHandler {
    const EXTENSION: &'static str = "png";

    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError> {
        if !ctx.subresource().is_empty() {
            return Err(AssetCookError::SubresourceNotFound);
        }
        let image =
            image::open(ctx.source_path()).map_err(|err| AssetCookError::Other(Box::new(err)))?;
        let texture_input = TextureInput {
            width: image.width(),
            height: image.height(),
            pixel_data: image.into_rgba8().as_raw().as_bytes().to_vec(),
        };
        ctx.cook_asset::<Texture>(texture_input)
    }
}
