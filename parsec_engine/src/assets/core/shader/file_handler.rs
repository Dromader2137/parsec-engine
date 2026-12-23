//! Asset source file handlers for shader files.
//!
//! Provides handlers that cook vertex shader (`.vert`) and fragment shader (`.frag`)
//! source files into `Shader` assets.

use crate::assets::{
    core::shader::{InputShader, Shader},
    library::AssetCookError,
    source_file::{AssetExtractContext, AssetSourceFileHandler, UsedAssetExtractContext},
};

fn cook_shader(
    extension: &str,
    ctx: AssetExtractContext,
) -> Result<UsedAssetExtractContext, AssetCookError> {
    if ctx.subresource() != "main" {
        return Err(AssetCookError::SubresourceNotFound);
    }
    let shader_code = std::fs::read_to_string(ctx.source_path())?;
    ctx.cook_asset::<Shader>(InputShader { shader_extension: extension.to_string(), shader_code })
}

/// Handles extraction and cooking of vertex shader source files with the `.vert` extension.
pub struct VertexShaderFileHandler;

impl AssetSourceFileHandler for VertexShaderFileHandler {
    const EXTENSION: &'static str = "vert";

    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError> {
        cook_shader(Self::EXTENSION, ctx)
    }
}

/// Handles extraction and cooking of fragment shader source files with the `.frag` extension.
pub struct FragmentShaderFileHandler;

impl AssetSourceFileHandler for FragmentShaderFileHandler {
    const EXTENSION: &'static str = "frag";

    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError> {
        cook_shader(Self::EXTENSION, ctx)
    }
}
