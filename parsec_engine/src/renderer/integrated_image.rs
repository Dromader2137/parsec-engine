//! Integrated image resource combining an image, its view, and a sampler.
//!
//! This module provides [`IntegratedImageBuilder`] for creating an image,
//! an image view, and a sampler together on an [`ActiveGraphicsBackend`],
//! [`IntegratedImage`] for owning and accessing those resources, and
//! [`IntegratedImageError`] for reporting creation or destruction failures.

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
///
/// Defaults match [`ImageSize`], [`ImageFormat`], and [`ImageAspect`] defaults,
/// with no usage flags set.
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
    /// - [`IntegratedImageError::Image`] wrapping [`ImageError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to create
    ///   the image.
    /// - [`IntegratedImageError::Image`] wrapping [`ImageError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to create
    ///   the image view.
    /// - [`IntegratedImageError::Sampler`] wrapping [`SamplerError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to create
    ///   the sampler.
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
    /// Creates an integrated image from an existing image, image view, and
    /// sampler.
    pub fn new(image: Image, view: ImageView, sampler: Sampler) -> Self {
        Self { image, view, sampler }
    }

    /// Destroys the image, image view, and sampler on `backend`.
    ///
    /// Destruction stops at the first failure, so later resources may remain
    /// allocated if an earlier deletion fails.
    ///
    /// # Errors
    ///
    /// - [`IntegratedImageError::Image`] wrapping [`ImageError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to delete
    ///   the image.
    /// - [`IntegratedImageError::Image`] wrapping [`ImageError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to delete
    ///   the image view.
    /// - [`IntegratedImageError::Sampler`] wrapping [`SamplerError::Backend`] and the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError) if the backend fails to delete
    ///   the sampler.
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
