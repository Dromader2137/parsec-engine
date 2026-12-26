//! Asset library for registering, cooking, and loading assets.
//!
//! Assets are registered by name, cooked from source files into cached cooked
//! files, and loaded into typed [`AssetHandle`]s.

#[cfg(debug_assertions)]
use std::path::Path;
use std::{any::Any, collections::HashMap, marker::PhantomData};

use crate::{
    assets::{
        Asset, AssetError, AssetId,
        description::{AssetDescription, cooked_path},
        source_file::{AssetExtractContext, AssetSourceFileHandler, UsedAssetExtractContext},
    },
    ecs::resources::Resources,
};

/// A typed handle identifying an asset of type `T` registered in an [`AssetLibrary`].
#[derive(Debug, PartialEq, Eq)]
pub struct AssetHandle<T: Asset> {
    asset_id: AssetId,
    _marker: PhantomData<T>,
}

impl<T: Asset> Clone for AssetHandle<T> {
    fn clone(&self) -> Self { *self }
}
impl<T: Asset> Copy for AssetHandle<T> {}
impl<T: Asset> AssetHandle<T> {
    pub(super) fn new(asset_id: AssetId) -> Self { Self { asset_id, _marker: PhantomData } }

    /// Resolves this handle to a reference to the loaded asset in `library`.
    ///
    /// Returns `None` if the asset is not registered, is not loaded yet, or is
    /// not of type `T`.
    pub fn resolve<'lib>(&self, library: &'lib AssetLibrary) -> Option<&'lib T> {
        match library.assets.get(&self.asset_id)? {
            (_, AssetSlot::Loaded(asset_any)) => asset_any.downcast_ref::<T>(),
            _ => None,
        }
    }
}

#[derive(Debug, Default)]
pub(super) enum AssetSlot {
    #[default]
    Unloaded,
    Loaded(Box<dyn Any>),
}

/// Errors that can occur while loading a cooked asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetLoadError {
    /// The requested asset is not registered in the library.
    #[error("asset not found")]
    NotFound,
    /// The cooked asset path doesn't exists or is not a regular file.
    #[error("cooked asset file not found")]
    CookedFileNotFound,
    /// The registered asset has a different type than the one requested.
    #[error("asset is of a different type than requested")]
    TypeMismatch,
    /// An I/O error occurred while reading or writing asset files.
    #[error(transparent)]
    IO(#[from] std::io::Error),
    /// The system clock failed while checking source file modification times.
    #[error(transparent)]
    Time(#[from] std::time::SystemTimeError),
    /// The cooked asset data could not be deserialized.
    #[error(transparent)]
    Parse(#[from] postcard::Error),
    /// The asset specific loader returned an error.
    #[error("internal loader error: {0}")]
    Other(Box<dyn std::error::Error + Send + Sync + 'static>),
}

/// Errors that can occur while cooking an asset from its source file.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetCookError {
    /// The source file name has no valid extension.
    #[error("source file has no valid extension")]
    InvalidExtension,
    /// No source file handler is registered for the file's extension.
    #[error("source file handler not found")]
    HandlerNotFound,
    /// The source file does not exist.
    #[error("source file not found")]
    FileNotFound,
    /// The asset name is invalid.
    #[error("invalid name")]
    InvalidName,
    /// A requested subresource could not be found in the source file.
    #[error("unable to find  subresource in source file ")]
    SubresourceNotFound,
    /// The asset is of a different type than requested.
    #[error("asset is of a different type than requested")]
    TypeMismatch,
    /// An I/O error occurred while writing the cooked asset.
    #[error(transparent)]
    IO(#[from] std::io::Error),
    /// The system clock failed while checking modification times.
    #[error(transparent)]
    Time(#[from] std::time::SystemTimeError),
    /// Cooked asset data could not be serialized.
    #[error(transparent)]
    Parse(#[from] postcard::Error),
    /// The source file handler returned an error.
    #[error("internal source file handler error: {0}")]
    Other(Box<dyn std::error::Error + Send + Sync + 'static>),
}

/// Errors that can occur while adding an asset to an [`AssetLibrary`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetAddError {
    /// An asset with the same name is already registered.
    #[error("duplicate asset")]
    Duplicate,
    /// The asset name is invalid.
    #[error("invalid name")]
    InvalidName,
}

type SourceFileHandlerFn =
    fn(AssetExtractContext) -> Result<UsedAssetExtractContext, AssetCookError>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct CookedAssetBundle<T: Asset> {
    timestamp: u128,
    data: T::Cooked,
}

impl<T: Asset> CookedAssetBundle<T> {
    pub(super) fn new(timestamp: u128, data: T::Cooked) -> Self {
        Self { timestamp, data }
    }
}

/// Registry of assets, their cooked/loaded state, and source file handlers.
#[derive(Debug)]
pub struct AssetLibrary {
    assets: HashMap<AssetId, (AssetDescription, AssetSlot)>,
    names: HashMap<String, AssetId>,
    source_file_handlers: HashMap<&'static str, SourceFileHandlerFn>,
}

impl AssetLibrary {
    pub(crate) fn new() -> AssetLibrary {
        AssetLibrary {
            assets: HashMap::new(),
            names: HashMap::new(),
            source_file_handlers: HashMap::new(),
        }
    }

    /// Registers a new unloaded asset under `asset_name`.
    ///
    /// # Errors
    ///
    /// - [`AssetError::Add`] wrapping [`AssetAddError::Duplicate`] if an asset
    ///   with the same name is already registered.
    /// - [`AssetError::Add`] wrapping [`AssetAddError::InvalidName`] if
    ///   `asset_name` is not a valid asset name.
    pub fn add_asset(&mut self, asset_name: &str) -> Result<(), AssetError> {
        if self.names.contains_key(asset_name) {
            return Err(AssetError::Add(asset_name.to_owned(), AssetAddError::Duplicate));
        }
        let description = AssetDescription::from_name(asset_name)
            .ok_or(AssetAddError::InvalidName)
            .map_err(|err| AssetError::Add(asset_name.to_owned(), err))?;
        let id = AssetId(self.assets.len() as u64);
        let slot = AssetSlot::Unloaded;
        self.assets.insert(id, (description, slot));
        self.names.insert(asset_name.to_owned(), id);
        Ok(())
    }

    /// Registers the source file handler `H` for its declared file extension.
    ///
    /// Replaces any previously registered handler for the same extension.
    pub fn add_source_file_handler<H: AssetSourceFileHandler>(&mut self) {
        self.source_file_handlers.insert(H::EXTENSION, H::extract_asset);
    }

    fn asset_by_name(&self, asset_name: &str) -> Option<AssetId> {
        self.names.get(asset_name).cloned()
    }

    fn cook_asset(&self, desc: &AssetDescription) -> Result<(), AssetError> {
        let path = &desc.source_file;
        let (_, extension) = path
            .file_name()
            .and_then(|x| x.to_str())
            .and_then(|x| x.split_once("."))
            .ok_or(AssetCookError::InvalidExtension)
            .map_err(|err| AssetError::Cook(desc.get_name(), err))?;
        let handler = self
            .source_file_handlers
            .get(extension)
            .ok_or(AssetCookError::HandlerNotFound)
            .map_err(|err| AssetError::Cook(desc.get_name(), err))?;
        if !path.is_file() {
            Err(AssetCookError::FileNotFound)
                .map_err(|err| AssetError::Cook(desc.get_name(), err))?;
        }
        let extracted = handler(AssetExtractContext::new(desc))
            .map_err(|err| AssetError::Cook(desc.get_name(), err))?;
        let cooked_path = cooked_path(&desc.get_name());
        if let Some(dir) = cooked_path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err.into()))?;
        }
        std::fs::write(cooked_path, extracted.bytes)
            .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err.into()))?;
        Ok(())
    }

    /// Cooks every registered asset from its source file, stopping at the first
    /// failure.
    ///
    /// # Errors
    ///
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::InvalidExtension`] if
    ///   an asset's source file name has no valid extension.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::HandlerNotFound`] if
    ///   no source file handler is registered for an asset's extension.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::FileNotFound`] if an
    ///   asset's source file does not exist.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::TypeMismatch`] if a
    ///   handler reports that the asset type does not match.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::SubresourceNotFound`]
    ///   if a handler cannot find the requested subresource.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::IO`] if a handler
    ///   fails an I/O operation, or if creating the cooked directory or writing
    ///   the cooked file fails.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Time`] if a handler
    ///   fails to convert a modification time.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Parse`] if a handler
    ///   fails to serialize the cooked asset.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Other`] if a handler
    ///   returns an internal error.
    pub fn cook_all(&self) -> Result<(), AssetError> {
        for (desc, _) in self.assets.values() {
            self.cook_asset(desc)?;
        }
        Ok(())
    }

    #[cfg(debug_assertions)]
    fn check_last_modification(&self, source_file: &Path) -> Result<u128, AssetLoadError> {
        let source_file_meta = std::fs::metadata(source_file)?;
        let source_modified = source_file_meta.modified()?;
        let source_modified_duration =
            source_modified.duration_since(std::time::SystemTime::UNIX_EPOCH)?.as_millis();
        Ok(source_modified_duration)
    }

    #[cfg(debug_assertions)]
    fn read_cooked_asset<T: Asset>(
        &self,
        desc: &AssetDescription,
    ) -> Result<CookedAssetBundle<T>, AssetError> {
        let asset_name = &desc.get_name();
        let source_file = &desc.source_file;
        let cooked_path = cooked_path(asset_name);
        let last_modification = self
            .check_last_modification(source_file)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        let mut newly_cooked = false;
        if !cooked_path.exists() {
            self.cook_asset(desc)?;
            newly_cooked = true;
        }
        if !cooked_path.is_file() {
            return Err(AssetError::Load(
                asset_name.to_owned(),
                AssetLoadError::CookedFileNotFound,
            ));
        }
        let bytes = std::fs::read(&cooked_path)
            .map_err(AssetLoadError::IO)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        let mut deserialized: CookedAssetBundle<T> = postcard::from_bytes(&bytes)
            .map_err(AssetLoadError::Parse)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        if !newly_cooked && deserialized.timestamp != last_modification {
            self.cook_asset(desc)?;
            let bytes = std::fs::read(&cooked_path)
                .map_err(AssetLoadError::IO)
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
            deserialized = postcard::from_bytes(&bytes)
                .map_err(AssetLoadError::Parse)
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        }
        Ok(deserialized)
    }

    #[cfg(not(debug_assertions))]
    fn read_cooked_asset<T: Asset>(
        &self,
        desc: &AssetDescription,
    ) -> Result<CookedAssetBundle<T>, AssetError> {
        let asset_name = &desc.get_name();
        let cooked_path = cooked_path(asset_name);
        let bytes = std::fs::read(&cooked_path)
            .map_err(AssetLoadError::IO)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        let deserialized = postcard::from_bytes(&bytes)
            .map_err(AssetLoadError::Parse)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
        Ok(deserialized)
    }

    /// Loads the asset named `asset_name` as type `T`, returning a handle to it.
    ///
    /// If the asset is already loaded, its existing handle is returned without
    /// reloading. In debug builds, the cooked file is re-cooked when the source
    /// file's modification time has changed.
    ///
    /// # Errors
    ///
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::NotFound`] if
    ///   `asset_name` is not registered or its entry is missing.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::TypeMismatch`] if the
    ///   registered asset type differs from `T`.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::CookedFileNotFound`]
    ///   in debug builds if the cooked path is not a regular file.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::IO`] if reading
    ///   source metadata or the cooked file fails, including when the cooked
    ///   file is missing in non-debug builds.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::Time`] in debug
    ///   builds if a modification time cannot be converted.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::Parse`] if the cooked
    ///   bytes cannot be deserialized.
    /// - [`AssetError::Load`] wrapping [`AssetLoadError::Other`] if
    ///   [`Asset::load`] fails, boxing its `LoadError`.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::InvalidExtension`] in
    ///   debug builds if re-cooking finds no valid source extension.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::HandlerNotFound`] in
    ///   debug builds if re-cooking finds no source file handler.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::FileNotFound`] in
    ///   debug builds if re-cooking finds no source file.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::TypeMismatch`] in
    ///   debug builds if a handler reports a type mismatch.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::SubresourceNotFound`]
    ///   in debug builds if a handler cannot find the subresource.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::IO`] in debug builds
    ///   if a handler or cooked file write fails with an I/O error.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Time`] in debug
    ///   builds if a handler fails to convert a modification time.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Parse`] in debug
    ///   builds if a handler fails to serialize the cooked asset.
    /// - [`AssetError::Cook`] wrapping [`AssetCookError::Other`] in debug
    ///   builds if a handler returns an internal error.
    pub fn load<T: Asset>(
        &mut self,
        asset_name: &str,
        resources: &mut Resources,
    ) -> Result<AssetHandle<T>, AssetError> {
        let asset_id = self
            .asset_by_name(asset_name)
            .ok_or(AssetLoadError::NotFound)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;

        let (desc, slot) = self
            .assets
            .get(&asset_id)
            .ok_or(AssetLoadError::NotFound)
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;

        if desc.asset_type != T::ASSET_TYPE {
            return Err(AssetLoadError::TypeMismatch)
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err));
        }

        if let AssetSlot::Loaded(_) = slot {
            Ok(AssetHandle::new(asset_id))
        } else {
            let cooked = self.read_cooked_asset::<T>(desc)?;
            let loaded = T::load(cooked.data, self, resources)
                .map_err(|err| AssetLoadError::Other(Box::new(err)))
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
            let (_, slot) = self
                .assets
                .get_mut(&asset_id)
                .ok_or(AssetLoadError::NotFound)
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
            *slot = AssetSlot::Loaded(Box::new(loaded));
            Ok(AssetHandle::new(asset_id))
        }
    }
}

impl Default for AssetLibrary {
    fn default() -> Self { Self::new() }
}
