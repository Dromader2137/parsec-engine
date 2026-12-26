//! Module responsible for combined image, image view, and sampler resources.

use std::fmt::Debug;

use crate::graphics::{
    ActiveGraphicsBackend,
    image::{
        Image, ImageAspect, ImageBuilder, ImageError, ImageFormat, ImageSize, ImageUsage,
        ImageView, ImageViewBuilder,
    },
    sampler::{Sampler, SamplerBuilder, SamplerError},
};

/// An owned image bundled with an image view and a sampler.
pub struct IntegratedImage {
    image: Image,
    view: ImageView,
    sampler: Sampler,
}

/// Builder for configuring and creating an [`IntegratedImage`].
#[derive(Debug, Default)]
pub struct IntegratedImageBuilder<'a> {
    size: ImageSize,
    format: ImageFormat,
    aspect: ImageAspect,
    usage: &'a [ImageUsage],
}

impl<'a> IntegratedImageBuilder<'a> {
    /// Sets the size of the underlying image.
    pub fn size(mut self, size: ImageSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the texel format of the underlying image.
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = format;
        self
    }

    /// Sets the aspect of the underlying image.
    pub fn aspect(mut self, aspect: ImageAspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Sets the usage flags of the underlying image.
    pub fn usage(mut self, usage: &'a [ImageUsage]) -> Self {
        self.usage = usage;
        self
    }

    /// Creates the image, an image view for it, and a sampler on `backend`.
    ///
    /// # Errors
    ///
    /// - [`IntegratedImageError::Image`] if creating the image or its image view fails.
    /// - [`IntegratedImageError::Sampler`] if creating the sampler fails.
    pub fn build(
        self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<IntegratedImage, IntegratedImageError> {
        let image = ImageBuilder::new()
            .size(self.size)
            .format(self.format)
            .aspect(self.aspect)
            .usage(self.usage)
            .build(backend)?;
        let view = ImageViewBuilder::new().image(image.handle()).build(backend)?;
        let sampler = SamplerBuilder::new().build(backend)?;
        Ok(IntegratedImage { image, view, sampler })
    }
}

impl IntegratedImage {
    /// Creates an integrated image from an existing image, image view, and sampler.
    pub fn new(image: Image, view: ImageView, sampler: Sampler) -> Self {
        Self { image, view, sampler }
    }

    /// Destroys the image, image view, and sampler on `backend`.
    ///
    /// Destruction stops at the first failure.
    ///
    /// # Errors
    ///
    /// - [`IntegratedImageError::Image`] if destroying the image or its image view fails.
    /// - [`IntegratedImageError::Sampler`] if destroying the sampler fails.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), IntegratedImageError> {
        self.image.destroy(backend)?;
        self.view.destroy(backend)?;
        self.sampler.destroy(backend)?;
        Ok(())
    }

    /// Returns a reference to the underlying image.
    pub fn image(&self) -> &Image { &self.image }

    /// Returns a reference to the view of the underlying image.
    pub fn view(&self) -> &ImageView { &self.view }

    /// Returns a reference to the sampler.
    pub fn sampler(&self) -> &Sampler { &self.sampler }
}

/// Errors returned while creating or destroying an [`IntegratedImage`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum IntegratedImageError {
    /// An image or image view operation failed.
    #[error(transparent)]
    Image(#[from] ImageError),
    /// A sampler operation failed.
    #[error(transparent)]
    Sampler(#[from] SamplerError),
}
