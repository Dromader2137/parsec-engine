//! Source file asset extraction and cooking support.
//!
//! This module provides the context passed to source file handlers while
//! extracting a subresource, the resulting cooked bytes wrapper, and the trait
//! implemented by source file format handlers.

use std::{path::Path, time::SystemTime};

use crate::assets::{
    Asset,
    description::AssetDescription,
    library::{AssetCookError, CookedAssetBundle},
};

/// Context describing the asset being extracted from a source file.
pub struct AssetExtractContext<'a> {
    asset_description: &'a AssetDescription,
}

/// Cooked asset bytes produced by extracting a subresource from a source file.
pub struct UsedAssetExtractContext {
    pub(super) bytes: Vec<u8>,
}

impl<'a> AssetExtractContext<'a> {
    pub(super) fn new(desc: &'a AssetDescription) -> Self { Self { asset_description: desc } }

    /// Returns the path of the source file being extracted.
    pub fn source_path(&self) -> &Path { &self.asset_description.source_file }
    /// Returns the subresource identifier within the source file.
    pub fn subresource(&self) -> &str { &self.asset_description.subresource }
    /// Returns the asset type name declared for the asset being extracted.
    pub fn asset_type(&self) -> &str { &self.asset_description.asset_type }

    /// Cooks an asset of type `T` from the provided input and serializes it
    /// together with the source file's modified timestamp.
    ///
    /// # Errors
    ///
    /// - [`AssetCookError::TypeMismatch`] if `T::ASSET_TYPE` does not match
    ///   this context's asset type.
    /// - [`AssetCookError::IO`] if reading the source file's metadata or
    ///   modification time fails, wrapping [`std::io::Error`].
    /// - [`AssetCookError::Time`] if the source file's modification time is
    ///   before the Unix epoch, wrapping [`std::time::SystemTimeError`].
    /// - [`AssetCookError::Other`] if [`Asset::cook`] fails, wrapping the
    ///   boxed underlying error.
    /// - [`AssetCookError::Parse`] if serializing the cooked asset bundle with
    ///   `postcard` fails, wrapping [`postcard::Error`].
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

/// Handler for extracting assets from source files of a specific format.
pub trait AssetSourceFileHandler {
    /// The file extension supported by this handler.
    const EXTENSION: &'static str;

    /// Extracts the requested asset from the source file described by `ctx`.
    ///
    /// # Errors
    ///
    /// - [`AssetCookError::SubresourceNotFound`] if the requested subresource
    ///   cannot be found or is invalid.
    /// - [`AssetCookError::IO`] if reading the source file fails or cooking
    ///   fails to read the source file's metadata or modification time,
    ///   wrapping [`std::io::Error`].
    /// - [`AssetCookError::Other`] if parsing the source file or calling
    ///   [`Asset::cook`] fails, wrapping the boxed underlying error.
    /// - [`AssetCookError::TypeMismatch`] if the extracted asset's type does
    ///   not match this context's asset type.
    /// - [`AssetCookError::Time`] if the source file's modification time is
    ///   before the Unix epoch, wrapping [`std::time::SystemTimeError`].
    /// - [`AssetCookError::Parse`] if serializing the cooked asset bundle
    ///   fails, wrapping [`postcard::Error`].
    fn extract_asset(ctx: AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError>;
}
