//! Asset system definitions, including the [`Asset`] trait, asset identifiers,
//! and common error types used while cooking, loading, and registering assets.

use crate::{
    assets::library::{AssetAddError, AssetCookError, AssetLibrary, AssetLoadError},
    ecs::resources::Resources,
};

pub mod core;
mod description;
pub mod library;
pub mod source_file;

/// Errors that can occur when cooking, loading, or registering an asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetError {
    /// An asset with the given identifier failed to load.
    #[error("failed to load asset '{0}': {1}")]
    Load(String, AssetLoadError),
    /// An asset with the given identifier failed to cook.
    #[error("failed to cook asset '{0}': {1}")]
    Cook(String, AssetCookError),
    /// An asset with the given identifier failed to be added to an asset library.
    #[error("failed to add asset '{0}': {1}")]
    Add(String, AssetAddError),
}

/// Assets get cooked offline and then loaded from cooked files on runtime.
pub trait Asset: Sized + 'static {
    /// The raw input data type consumed when cooking this asset.
    type Input: 'static;
    /// The serializable cooked representation stored on disk and loaded at runtime.
    type Cooked: serde::Serialize + serde::de::DeserializeOwned + 'static;
    /// The error type returned when cooking this asset fails.
    type CookError: std::error::Error + Send + Sync + 'static;
    /// The error type returned when loading this asset fails.
    type LoadError: std::error::Error + Send + Sync + 'static;

    /// The stable name identifying this asset type.
    const ASSET_TYPE: &'static str;

    /// Cooks raw input data into the cooked representation of this asset.
    ///
    /// # Errors
    ///
    /// Returns `Self::CookError` if the input data cannot be converted into a
    /// valid cooked asset.
    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError>;
    /// Loads and initializes this asset from its cooked representation.
    ///
    /// # Errors
    ///
    /// Returns `Self::LoadError` if the cooked data cannot be loaded into a
    /// runtime asset, including when required assets or resources are missing
    /// or invalid.
    fn load(
        cooked: Self::Cooked,
        assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError>;
}

/// A unique identifier for a registered asset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetId(pub(super) u64);
