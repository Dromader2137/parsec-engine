use std::{path::Path, time::SystemTime};

use crate::assets::{
    Asset,
    description::AssetDescription,
    library::{AssetCookError, CookedAssetBundle},
};

pub struct AssetExtractContext<'a> {
    asset_description: &'a AssetDescription,
}

pub struct UsedAssetExtractContext {
    pub(super) bytes: Vec<u8>,
}

impl<'a> AssetExtractContext<'a> {
    pub(super) fn new(desc: &'a AssetDescription) -> Self { Self { asset_description: desc } }

    pub fn source_path(&self) -> &Path { &self.asset_description.source_file }
    pub fn subresource(&self) -> &str { &self.asset_description.subresource }
    pub fn asset_type(&self) -> &str { &self.asset_description.asset_type }

    pub fn cook_asset<T: Asset>(
        self,
        input: T::Input,
    ) -> Result<UsedAssetExtractContext, AssetCookError> {
        if T::ASSET_TYPE != self.asset_description.asset_type {
            return Err(AssetCookError::TypeMismatch);
        }
        let source_file_metadata = std::fs::metadata(&self.asset_description.source_file)?;
        let source_modified_time = source_file_metadata.modified()?;
        let source_modified_timestamp =
            source_modified_time.duration_since(SystemTime::UNIX_EPOCH)?.as_millis();
        let bytes = postcard::to_stdvec(&CookedAssetBundle::<T>::new(
            source_modified_timestamp,
            T::cook(input).map_err(|err| AssetCookError::Other(Box::new(err)))?,
        ))?;
        Ok(UsedAssetExtractContext { bytes })
    }
}

pub trait AssetSourceFileHandler {
    const EXTENSION: &'static str;

    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError>;
}
