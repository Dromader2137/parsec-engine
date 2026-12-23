//! Image atlas storage and rendering-region helpers.
//!
//! This module provides [`ImageAtlas`], an image-backed atlas that tracks
//! rectangular sub-regions for rendering or for uploading data from buffers,
//! along with [`ImageAtlasBuilder`] for configuring the backing image and
//! [`ImageAtlasRegion`] for describing a sub-region of the atlas.

use parsec_engine_math::uvec::Vec2u;

use crate::{
    graphics::{
        ActiveGraphicsBackend,
        backend::BackendError,
        buffer::BufferHandle,
        command_list::{Command, CommandList},
        image::{ImageAspect, ImageFormat, ImageSize, ImageUsage},
    },
    renderer::integrated_image::{IntegratedImage, IntegratedImageBuilder, IntegratedImageError},
};

/// A rectangular sub-region of an [`ImageAtlas`].
pub struct ImageAtlasRegion {
    offset: Vec2u,
    size: Vec2u,
}

/// An image-backed atlas that tracks sub-regions for rendering or updates.
pub struct ImageAtlas {
    size: Vec2u,
    image: IntegratedImage,
    elements: Vec<ImageAtlasRegion>,
}

/// Builder for configuring and creating an [`ImageAtlas`] and its backing
/// image.
#[derive(Debug, Default)]
pub struct ImageAtlasBuilder<'a> {
    size: ImageSize,
    format: ImageFormat,
    aspect: ImageAspect,
    usage: &'a [ImageUsage],
}

impl<'a> ImageAtlasBuilder<'a> {
    /// Sets the size of the atlas image.
    pub fn size(mut self, size: ImageSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the pixel format of the atlas image.
    pub fn format(mut self, format: ImageFormat) -> Self {
        self.format = format;
        self
    }

    /// Sets the aspect of the atlas image.
    pub fn aspect(mut self, aspect: ImageAspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Sets the usage flags of the atlas image.
    pub fn usage(mut self, usage: &'a [ImageUsage]) -> Self {
        self.usage = usage;
        self
    }

    /// Builds the atlas and creates its backing image, view, and sampler.
    ///
    /// # Errors
    ///
    /// Returns [`IntegratedImageError::Image`] if the backing image or its
    /// image view cannot be created, or [`IntegratedImageError::Sampler`] if
    /// the sampler cannot be created.
    pub fn build(
        self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<ImageAtlas, IntegratedImageError> {
        let image = IntegratedImageBuilder::default()
            .size(self.size)
            .format(self.format)
            .aspect(self.aspect)
            .usage(self.usage)
            .build(backend)?;

        Ok(ImageAtlas {
            size: self.size.get_size(),
            image,
            elements: Vec::new(),
        })
    }
}

impl ImageAtlas {
    /// Copies data from `buffer` into the atlas image within `region`.
    ///
    /// # Errors
    ///
    /// Returns a [`BackendError`] if the backend fails to load the buffer
    /// contents into the atlas image at the specified offset and size.
    pub fn copy_to_region(
        &self,
        backend: &mut ActiveGraphicsBackend,
        buffer: BufferHandle,
        region: ImageAtlasRegion,
    ) -> Result<(), BackendError> {
        backend.load_image_from_buffer(
            buffer,
            self.image.image().handle(),
            region.size,
            region.offset,
        )
    }

    /// Configures `command_list` to render into `region` by setting the
    /// scissor rectangle and viewport to match the region.
    pub fn set_rendering_region(mut command_list: CommandList, region: ImageAtlasRegion) {
        command_list
            .cmd(Command::SetScissor(region.offset, region.size.signed()));
        command_list.cmd(Command::SetViewport(region.size));
    }

    /// Destroys the atlas and releases its backing image, view, and sampler.
    ///
    /// # Errors
    ///
    /// Returns [`IntegratedImageError::Image`] if the backing image or image
    /// view cannot be deleted, or [`IntegratedImageError::Sampler`] if the
    /// sampler cannot be deleted.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), IntegratedImageError> {
        self.image.destroy(backend)
    }

    /// Returns the size of the atlas in pixels.
    pub fn size(&self) -> Vec2u { self.size }

    /// Returns the atlas's backing integrated image.
    pub fn image(&self) -> &IntegratedImage { &self.image }

    /// Returns the regions currently registered in the atlas.
    pub fn elements(&self) -> &[ImageAtlasRegion] { &self.elements }
}
