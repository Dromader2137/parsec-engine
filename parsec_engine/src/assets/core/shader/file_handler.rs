use std::path::Path;

use crate::assets::{
    core::shader::{InputShader, Shader},
    library::AssetCookError,
    source_file::{AssetCookContext, AssetSourceFileHandler},
};

fn cook_shader(path: &Path, extension: &str, ctx: AssetCookContext) -> Result<(), AssetCookError> {
    let shader_code = std::fs::read_to_string(path)?;
    ctx.cook_asset::<Shader>("main", InputShader {
        shader_extension: extension.to_string(),
        shader_code,
    })
}

pub struct VertexShaderFileHandler;

impl AssetSourceFileHandler for VertexShaderFileHandler {
    const EXTENSION: &'static str = "vert";

    fn cook(asset_source_path: &Path, ctx: AssetCookContext) -> Result<(), AssetCookError> {
        cook_shader(asset_source_path, Self::EXTENSION, ctx)
    }
}

pub struct FragmentShaderFileHandler;

impl AssetSourceFileHandler for FragmentShaderFileHandler {
    const EXTENSION: &'static str = "frag";

    fn cook(asset_source_path: &Path, ctx: AssetCookContext) -> Result<(), AssetCookError> {
        cook_shader(asset_source_path, Self::EXTENSION, ctx)
    }
}
