use crate::assets::{
    core::material::{Material, MaterialAttachment, MaterialInput}, library::AssetCookError, source_file::{AssetCookContext, AssetSourceFileHandler, UsedAssetCookContext},
};

pub struct MaterialRonFileHandler;

impl AssetSourceFileHandler for MaterialRonFileHandler {
    const EXTENSION: &'static str = "material.ron";

    fn extract_asset(mut ctx: AssetCookContext) -> Result<UsedAssetCookContext, AssetCookError> {
        let source = std::fs::read_to_string(ctx.source_path())?;
        let deserialized = ron::from_str::<MaterialInput>(&source).map_err(|err| AssetCookError::Other(Box::new(err)))?;
        ctx.add_dependency_by_name(&deserialized.vertex_shader_asset)?;
        ctx.add_dependency_by_name(&deserialized.fragment_shader_asset)?;
        for att in deserialized.attachments.iter() {
            if let MaterialAttachment::Texture(tex) = att { ctx.add_dependency_by_name(tex)?; }
        }
        ctx.cook_asset::<Material>(deserialized)
    }
}
