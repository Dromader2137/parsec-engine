//! Module responsible for defining and managing assets.

use crate::{
    assets::library::{AssetAddError, AssetCookError, AssetLibrary, AssetLoadError},
    ecs::resources::Resources,
};

pub mod core;
mod description;
pub mod library;
pub mod source_file;

/// Error that can occur when operating on an asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AssetError {
    /// Failed to load an asset.
    #[error("failed to load asset '{0}': {1}")]
    Load(String, AssetLoadError),
    /// Failed to cook an asset.
    #[error("failed to cook asset '{0}': {1}")]
    Cook(String, AssetCookError),
    /// Failed to add an asset to an asset library.
    #[error("failed to add asset '{0}': {1}")]
    Add(String, AssetAddError),
}

/// Represents an asset that is cooked offline and loaded at runtime.
pub trait Asset: Sized + 'static {
    /// Raw input data type consumed when cooking this asset.
    type Input: 'static;
    /// Serializable cooked representation stored on disk and loaded at runtime.
    type Cooked: serde::Serialize + serde::de::DeserializeOwned + 'static;
    /// Error type returned when cooking this asset fails.
    type CookError: std::error::Error + Send + Sync + 'static;
    /// Error type returned when loading this asset fails.
    type LoadError: std::error::Error + Send + Sync + 'static;

    /// Stable name identifying this asset type.
    const ASSET_TYPE: &'static str;

    /// Cooks raw input data into the cooked representation of this asset.
    ///
    /// # Errors
    ///
    /// - `Self::CookError` if the input data cannot be cooked.
    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError>;
    /// Loads this asset from its cooked representation.
    ///
    /// # Errors
    ///
    /// - `Self::LoadError` if the asset cannot be loaded.
    fn load(
        cooked: Self::Cooked,
        assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError>;
}

/// Unique identifier for a registered asset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetId(pub(super) u64);
