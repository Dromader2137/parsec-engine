//! GPU image and image view abstractions.
//!
//! This module provides handle-based images, image views, their descriptions,
//! builders, and the associated error type. Images are created and destroyed
//! through an [`ActiveGraphicsBackend`].

use crate::{
    graphics::{ActiveGraphicsBackend, backend::BackendError, buffer::BufferHandle},
    math::uvec::Vec2u,
};

/// Opaque handle identifying a GPU image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageHandle {
    id: u32,
}

impl ImageHandle {
    /// Creates an image handle from a raw backend identifier.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the raw backend identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// Opaque handle identifying a GPU image view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageViewHandle {
    id: u32,
}

impl ImageViewHandle {
    /// Creates an image view handle from a raw backend identifier.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the raw backend identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A GPU image together with its creation parameters.
#[derive(Debug)]
pub struct Image {
    handle: ImageHandle,
    size: Vec2u,
    format: ImageFormat,
    aspect: ImageAspect,
    usage: Vec<ImageUsage>,
}

impl Image {
    fn new(
        handle: ImageHandle,
        size: Vec2u,
        format: ImageFormat,
        aspect: ImageAspect,
        usage: Vec<ImageUsage>,
    ) -> Image {
        Image { handle, size, format, aspect, usage }
    }

    /// Returns the handle of this image.
    pub fn handle(&self) -> ImageHandle { self.handle }
    /// Returns the raw backend identifier of this image.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Returns the size of this image in pixels.
    pub fn size(&self) -> Vec2u { self.size }
    /// Returns the texel format of this image.
    pub fn format(&self) -> ImageFormat { self.format }
    /// Returns the aspect of this image.
    pub fn aspect(&self) -> ImageAspect { self.aspect }
    /// Returns the usages this image was created with.
    pub fn usage(&self) -> &[ImageUsage] { &self.usage }

    /// Creates an image view referencing this image.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to create the image view,
    ///   wrapping the underlying [`BackendError`].
    pub fn create_view(
        &self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<ImageView, ImageError> {
        let handle = backend.create_image_view(self.handle)?;
        Ok(ImageView::new(handle))
    }

    /// Uploads pixel data from `buffer` into this image.
    ///
    /// `image_size` and `image_offset` describe the region of the image to
    /// update.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to copy the buffer
    ///   contents into the image, wrapping the underlying [`BackendError`].
    pub fn load_from_buffer(
        &self,
        backend: &mut ActiveGraphicsBackend,
        buffer: BufferHandle,
        image_size: Vec2u,
        image_offset: Vec2u,
    ) -> Result<(), ImageError> {
        Ok(backend.load_image_from_buffer(buffer, self.handle, image_size, image_offset)?)
    }

    /// Destroys this image on the backend.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to delete the image,
    ///   wrapping the underlying [`BackendError`].
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), ImageError> {
        Ok(backend.delete_image(self)?)
    }
}

/// A view into an existing [`Image`].
#[derive(Debug)]
pub struct ImageView {
    handle: ImageViewHandle,
}

impl ImageView {
    fn new(handle: ImageViewHandle) -> ImageView { ImageView { handle } }

    /// Returns the handle of this image view.
    pub fn handle(&self) -> ImageViewHandle { self.handle }
    /// Returns the raw backend identifier of this image view.
    pub fn id(&self) -> u32 { self.handle.id }

    /// Destroys this image view on the backend.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to delete the image view,
    ///   wrapping the underlying [`BackendError`].
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), ImageError> {
        Ok(backend.delete_image_view(self)?)
    }
}

/// Texel format of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ImageFormat {
    /// 8-bit-per-channel RGBA in sRGB color space.
    #[default]
    RGBA8SRGB,
    /// 8-bit-per-channel RGB in sRGB color space.
    RGB8SRGB,
    /// 8-bit-per-channel RG in sRGB color space.
    RG8SRGB,
    /// 8-bit single-channel R in sRGB color space.
    R8SRGB,
    /// 32-bit depth format.
    D32,
    /// 8-bit-per-channel RGBA, unsigned normalized.
    RGBA8UNORM,
    /// 8-bit-per-channel BGRA in sRGB color space.
    BGRA8SRGB,
    /// 8-bit single-channel R, unsigned normalized.
    R8UNORM,
    /// 8-bit-per-channel RG, unsigned normalized.
    RG8UNORM,
    /// 8-bit-per-channel RGB, unsigned normalized.
    RGB8UNORM,
    /// 8-bit-per-channel BGRA, unsigned normalized.
    BGRA8UNORM,
    /// 16-bit single-channel R, unsigned normalized.
    R16UNORM,
    /// 16-bit-per-channel RG, unsigned normalized.
    RG16UNORM,
    /// 16-bit-per-channel RGB, unsigned normalized.
    RGB16UNORM,
    /// 16-bit-per-channel RGBA, unsigned normalized.
    RGBA16UNORM,
    /// 16-bit single-channel R, signed normalized.
    R16SNORM,
    /// 16-bit-per-channel RG, signed normalized.
    RG16SNORM,
    /// 16-bit-per-channel RGB, signed normalized.
    RGB16SNORM,
    /// 16-bit-per-channel RGBA, signed normalized.
    RGBA16SNORM,
}

/// Intended usage of an image.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ImageUsage {
    /// Used as a depth attachment.
    DepthAttachment,
    /// Used as a color attachment.
    ColorAttachment,
    /// Used as a sampled texture.
    #[default]
    Sampled,
    /// Used as a transfer source.
    TransferSrc,
    /// Used as a transfer destination.
    TransferDst,
}

/// Aspect of an image, selecting color or depth data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ImageAspect {
    /// Color data.
    #[default]
    Color,
    /// Depth data.
    Depth,
}

/// Builder for creating an [`Image`].
pub struct ImageBuilder<'a> {
    size: Option<ImageSize>,
    format: ImageFormat,
    aspect: ImageAspect,
    usage: &'a [ImageUsage],
}

impl<'a> Default for ImageBuilder<'a> {
    fn default() -> Self { Self::new() }
}

impl<'a> ImageBuilder<'a> {
    /// Creates a builder with default format and aspect and no size or usage
    /// set.
    pub fn new() -> Self {
        Self {
            size: None,
            format: ImageFormat::default(),
            aspect: ImageAspect::default(),
            usage: &[],
        }
    }

    /// Sets the image size.
    pub fn size(mut self, size: ImageSize) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the image texel format.
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = format;
        self
    }

    /// Sets the image aspect.
    pub fn aspect(mut self, aspect: ImageAspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Sets the image usages.
    pub fn usage(mut self, usage: &'a [ImageUsage]) -> Self {
        self.usage = usage;
        self
    }

    /// Builds and creates the image on the backend.
    ///
    /// # Errors
    ///
    /// - [`ImageError::InvalidImageSize`] if no size was set.
    /// - [`ImageError::Backend`] if the backend fails to create the image,
    ///   wrapping the underlying [`BackendError`].
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Image, ImageError> {
        let size = self.size.ok_or(ImageError::InvalidImageSize)?;
        let handle = backend.create_image(size.get_size(), self.format, self.aspect, self.usage)?;
        Ok(Image::new(handle, size.get_size(), self.format, self.aspect, self.usage.to_vec()))
    }
}

/// Builder for creating an [`ImageView`].
pub struct ImageViewBuilder {
    image: Option<ImageHandle>,
}

impl Default for ImageViewBuilder {
    fn default() -> Self { Self::new() }
}

impl ImageViewBuilder {
    /// Creates a builder with no image set.
    pub fn new() -> Self { Self { image: None } }

    /// Sets the image the view will reference.
    pub fn image(mut self, image: ImageHandle) -> Self {
        self.image = Some(image);
        self
    }

    /// Builds and creates the image view on the backend.
    ///
    /// # Errors
    ///
    /// - [`ImageError::ImageNotFound`] if no image was set.
    /// - [`ImageError::Backend`] if the backend fails to create the image view,
    ///   wrapping the underlying [`BackendError`].
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<ImageView, ImageError> {
        let image = self.image.ok_or(ImageError::ImageNotFound)?;
        let handle = backend.create_image_view(image)?;
        Ok(ImageView::new(handle))
    }
}

/// Errors returned by image and image view operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ImageError {
    /// A backend operation failed.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// No image was provided to an image view builder.
    #[error("image not set")]
    ImageNotFound,
    /// The image size has a zero width or height.
    #[error("invalid image size (expected width > 0 and height > 0)")]
    InvalidImageSize,
}

/// A validated, non-zero image size in pixels.
#[derive(Debug, Clone, Copy)]
pub struct ImageSize {
    size: Vec2u,
}

impl Default for ImageSize {
    fn default() -> Self { Self { size: Vec2u::ONE } }
}

impl ImageSize {
    /// Creates a new image size.
    ///
    /// # Errors
    ///
    /// - [`ImageError::InvalidImageSize`] if `size.x` or `size.y` is zero.
    pub fn new(size: Vec2u) -> Result<ImageSize, ImageError> {
        if size.x == 0 || size.y == 0 {
            return Err(ImageError::InvalidImageSize);
        }

        Ok(ImageSize { size })
    }

    /// Returns the underlying image size in pixels.
    pub fn get_size(&self) -> Vec2u { self.size }
}
