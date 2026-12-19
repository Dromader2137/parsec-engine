#[cfg(debug_assertions)]
use std::path::Path;
use std::{any::Any, collections::HashMap, marker::PhantomData, path::PathBuf};

use crate::{
    assets::{
        Asset, AssetError, AssetId,
        description::{AssetDescription, cooked_path},
        source_file::{
            AssetCookContext, AssetSourceFile, AssetSourceFileHandler, AssetSourceId,
            UsedAssetCookContext,
        },
    },
    ecs::resources::Resources,
};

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

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetLoadError {
    #[error("asset '{0}' not found")]
    NotFound(String),
    #[error("cooked asset file for '{0}' not found")]
    CookedFileNotFound(String),
    #[error("asset is of a different type than requested")]
    TypeMismatch(String),
    #[error(transparent)]
    IO(#[from] std::io::Error),
    #[error(transparent)]
    Time(#[from] std::time::SystemTimeError),
    #[error("deserialization error: {0}")]
    Parse(#[from] postcard::Error),
    #[error("internal loader error: {0}")]
    Other(Box<dyn std::error::Error + Send + Sync + 'static>),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetCookError {
    #[error("source file '{0}' has no valid extension")]
    InvalidExtension(PathBuf),
    #[error("source file handler '{0}' not found")]
    HandlerNotFound(String),
    #[error("source file '{0}' not found")]
    FileNotFound(PathBuf),
    #[error(transparent)]
    IO(#[from] std::io::Error),
    #[error(transparent)]
    Time(#[from] std::time::SystemTimeError),
    #[error(transparent)]
    Parse(#[from] postcard::Error),
    #[error(transparent)]
    Other(Box<dyn std::error::Error + Send + Sync + 'static>),
    #[error("expected to cook asset of type '{0}', but got '{1}' in cook_asset")]
    MismatchedAssetType(String, &'static str),
    #[error("unable to find  subresource '{0}' in source file '{1}'")]
    SubresourceNotFound(String, std::path::PathBuf),
    #[error("invalid name '{0}'")]
    InvalidName(String),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetAddError {
    #[error("duplicate name '{0}'")]
    Duplicate(String),
    #[error("invalid name '{0}'")]
    InvalidName(String),
}

type SourceFileHandlerFn = fn(AssetCookContext) -> Result<UsedAssetCookContext, AssetCookError>;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct CookedAssetBundle<T: Asset> {
    timestamp: u128,
    hash: u128,
    data: T::Cooked,
}

impl<T: Asset> CookedAssetBundle<T> {
    pub(super) fn new(timestamp: u128, hash: u128, data: T::Cooked) -> Self {
        Self { timestamp, hash, data }
    }
}

#[derive(Debug)]
pub struct AssetLibrary {
    assets: HashMap<AssetId, (AssetDescription, AssetSlot)>,
    names: HashMap<String, AssetId>,
    #[allow(unused)] // TODO: Hot reloading assets on feature
    files: HashMap<AssetSourceId, AssetSourceFile>,
    source_file_handlers: HashMap<&'static str, SourceFileHandlerFn>,
}

pub(super) fn add_asset(
    asset_name: &str,
    names: &mut HashMap<String, AssetId>,
    assets: &mut HashMap<AssetId, (AssetDescription, AssetSlot)>,
) -> Result<(), AssetAddError> {
    if names.contains_key(asset_name) {
        return Err(AssetAddError::Duplicate(asset_name.to_owned()));
    }
    let description = AssetDescription::from_name(asset_name)
        .ok_or(AssetAddError::InvalidName(asset_name.to_owned()))?;
    let id = AssetId(assets.len() as u64);
    let slot = AssetSlot::Unloaded;
    assets.insert(id, (description, slot));
    names.insert(asset_name.to_owned(), id);
    Ok(())
}

pub(super) fn try_add_asset(
    asset_name: &str,
    names: &mut HashMap<String, AssetId>,
    assets: &mut HashMap<AssetId, (AssetDescription, AssetSlot)>,
) -> Result<(), AssetAddError> {
    if names.contains_key(asset_name) {
        return Ok(());
    }
    let description = AssetDescription::from_name(asset_name)
        .ok_or(AssetAddError::InvalidName(asset_name.to_owned()))?;
    let id = AssetId(assets.len() as u64);
    let slot = AssetSlot::Unloaded;
    assets.insert(id, (description, slot));
    names.insert(asset_name.to_owned(), id);
    Ok(())
}

impl AssetLibrary {
    pub(crate) fn new() -> AssetLibrary {
        AssetLibrary {
            assets: HashMap::new(),
            names: HashMap::new(),
            files: HashMap::new(),
            source_file_handlers: HashMap::new(),
        }
    }

    pub fn add_asset(&mut self, asset_name: &str) -> Result<(), AssetError> {
        add_asset(asset_name, &mut self.names, &mut self.assets)
            .map_err(|err| AssetError::Add(asset_name.to_owned(), err))
    }

    pub fn add_source_file_handler<H: AssetSourceFileHandler>(&mut self) {
        self.source_file_handlers.insert(H::EXTENSION, H::extract_asset);
    }

    fn asset_by_name(&self, asset_name: &str) -> Option<AssetId> {
        self.names.get(asset_name).cloned()
    }

    fn cook_asset(&mut self, desc: &AssetDescription) -> Result<(), AssetError> {
        let path = &desc.source_file;
        let extension = path
            .file_name()
            .and_then(|x| x.to_str())
            .and_then(|x| x.split_once("."))
            .ok_or(AssetCookError::InvalidExtension(path.to_owned()))
            .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err))?
            .1;
        let handler = self
            .source_file_handlers
            .get(extension)
            .ok_or(AssetCookError::HandlerNotFound(extension.to_owned()))
            .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err))?;
        if !path.is_file() {
            Err(AssetCookError::FileNotFound(path.to_owned()))
                .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err))?;
        }
        let out = handler(AssetCookContext::new(desc))
            .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err))?;
        for dep in out.dependencies {
            try_add_asset(&dep.get_name(), &mut self.names, &mut self.assets)
                .map_err(|err| AssetError::Add(dep.get_name().to_owned(), err))?;
            self.cook_asset(&dep)?;
        }
        let cooked_path = cooked_path(&desc.get_name());
        if let Some(dir) = cooked_path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err.into()))?;
        }
        std::fs::write(cooked_path, out.bytes)
            .map_err(|err| AssetError::Cook(desc.get_name().to_owned(), err.into()))?;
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
        &mut self,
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
                AssetLoadError::CookedFileNotFound(asset_name.to_owned()),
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
        &mut self,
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

    pub fn load<T: Asset>(
        &mut self,
        asset_name: &str,
        resources: &mut Resources,
    ) -> Result<AssetHandle<T>, AssetError> {
        let asset_id = self
            .asset_by_name(asset_name)
            .ok_or(AssetLoadError::NotFound(asset_name.to_owned()))
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;

        let (desc, slot) = self
            .assets
            .get_mut(&asset_id)
            .ok_or(AssetLoadError::NotFound(asset_name.to_owned()))
            .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;

        if desc.asset_type != T::ASSET_TYPE {
            return Err(AssetLoadError::TypeMismatch(asset_name.to_owned()))
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err));
        }

        if let AssetSlot::Loaded(_) = slot {
            Ok(AssetHandle::new(asset_id))
        } else {
            let desc = desc.clone();
            let cooked = self.read_cooked_asset::<T>(&desc)?;
            let loaded = T::load(cooked.data, self, resources)
                .map_err(|err| AssetLoadError::Other(Box::new(err)))
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
            let (_, slot) = self
                .assets
                .get_mut(&asset_id)
                .ok_or(AssetLoadError::NotFound(asset_name.to_owned()))
                .map_err(|err| AssetError::Load(asset_name.to_owned(), err))?;
            *slot = AssetSlot::Loaded(Box::new(loaded));
            Ok(AssetHandle::new(asset_id))
        }
    }

    pub fn cook_all(&mut self) -> Result<(), AssetError> {
        let base_assets = self.assets.iter().map(|(_, (x, _))| x.clone()).collect::<Vec<_>>();
        for desc in base_assets {
            self.cook_asset(&desc)?;
        }
        Ok(())
    }
}

impl Default for AssetLibrary {
    fn default() -> Self { Self::new() }
}
