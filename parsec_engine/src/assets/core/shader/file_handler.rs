use crate::assets::{
    core::shader::{InputShader, Shader}, library::AssetCookError, source_file::{AssetCookContext, AssetSourceFileHandler, UsedAssetCookContext},
};

fn cook_shader(extension: &str, ctx: AssetCookContext) -> Result<UsedAssetCookContext, AssetCookError> {
    let shader_code = std::fs::read_to_string(ctx.source_path())?;
    ctx.cook_asset::<Shader>(InputShader {
        shader_extension: extension.to_string(),
        shader_code,
    })
}

pub struct VertexShaderFileHandler;

impl AssetSourceFileHandler for VertexShaderFileHandler {
    const EXTENSION: &'static str = "vert";

    fn extract_asset(ctx: AssetCookContext) -> Result<UsedAssetCookContext, AssetCookError> {
        cook_shader(Self::EXTENSION, ctx)
    }
}

pub struct FragmentShaderFileHandler;

impl AssetSourceFileHandler for FragmentShaderFileHandler {
    const EXTENSION: &'static str = "frag";

    fn extract_asset(ctx: AssetCookContext) -> Result<UsedAssetCookContext, AssetCookError> {
        cook_shader(Self::EXTENSION, ctx)
    }
}
