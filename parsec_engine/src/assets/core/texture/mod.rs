//! Texture type, source file handler and asset definitions.
//!
//! Defines the texture asset type, its raw/cooked representations, and the
//! errors that can occur while cooking or loading a texture.

pub mod png;

use crate::{
    assets::{Asset, library::AssetLibrary},
    ecs::resources::Resources,
    graphics::{
        ActiveGraphicsBackend,
        buffer::{BufferBuilder, BufferContent, BufferError, BufferUsage},
        image::{
            ImageAspect, ImageError, ImageFormat, ImageHandle, ImageSize, ImageUsage,
            ImageViewHandle,
        },
        sampler::SamplerHandle,
    },
    math::uvec::Vec2u,
    renderer::integrated_image::{IntegratedImage, IntegratedImageBuilder, IntegratedImageError},
};

/// Raw input data used to cook a texture asset.
pub struct TextureInput {
    width: u32,
    height: u32,
    pixel_data: Vec<u8>,
}

/// Serialized cooked representation of a texture asset.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct TextureCooked {
    width: u32,
    height: u32,
    pixel_data: Vec<u8>,
}

/// A loaded texture asset backed by an integrated graphics image.
pub struct Texture {
    integrated_image: IntegratedImage,
}

impl Texture {
    /// Returns the handle of the underlying GPU image.
    pub fn image_handle(&self) -> ImageHandle { self.integrated_image.image().handle() }
    /// Returns the handle of the underlying image view.
    pub fn view_handle(&self) -> ImageViewHandle { self.integrated_image.view().handle() }
    /// Returns the handle of the underlying image sampler.
    pub fn sampler_handle(&self) -> SamplerHandle { self.integrated_image.sampler().handle() }
}

/// Errors that can occur while cooking a texture asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TextureCookError {}

/// Errors that can occur while loading a texture asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TextureLoadError {
    /// The active graphics backend was not available in resources.
    #[error("graphics backend not found in resources")]
    GraphicsBackendNotFound,
    /// A buffer operation failed.
    #[error(transparent)]
    Buffer(#[from] BufferError),
    /// An integrated image operation failed.
    #[error(transparent)]
    IntegratedImage(#[from] IntegratedImageError),
    /// An image operation failed.
    #[error(transparent)]
    Image(#[from] ImageError),
}

impl Asset for Texture {
    type Input = TextureInput;
    type Cooked = TextureCooked;
    type CookError = TextureCookError;
    type LoadError = TextureLoadError;

    const ASSET_TYPE: &'static str = "texture";

    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        let TextureInput { width, height, pixel_data } = input_data;
        Ok(TextureCooked { width, height, pixel_data })
    }

    fn load(
        cooked: Self::Cooked,
        _assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError> {
        let mut backend = resources
            .get_mut::<ActiveGraphicsBackend>()
            .ok_or(TextureLoadError::GraphicsBackendNotFound)?;
        let buffer = BufferBuilder::new()
            .usage(&[BufferUsage::TransferSrc])
            .data(BufferContent::from_slice(&cooked.pixel_data))
            .build(&mut backend)?;
        let integrated_image = IntegratedImageBuilder::default()
            .size(ImageSize::new(Vec2u::new(cooked.width, cooked.height))?)
            .format(ImageFormat::RGBA8SRGB)
            .aspect(ImageAspect::Color)
            .usage(&[ImageUsage::Sampled, ImageUsage::TransferDst])
            .build(&mut backend)?;
        integrated_image.image().load_from_buffer(
            &mut backend,
            buffer.handle(),
            Vec2u::new(cooked.height, cooked.height),
            Vec2u::ZERO,
        )?;
        Ok(Self { integrated_image })
    }
}
