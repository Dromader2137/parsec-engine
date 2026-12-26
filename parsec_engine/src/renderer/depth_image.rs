//! Depth image resource for renderer depth attachments.
//!
//! Provides a [`DepthImage`] wrapper that owns a D32 depth image and its
//! matching image view, along with helpers to create and recreate the
//! underlying GPU resources.

use crate::graphics::{
    ActiveGraphicsBackend,
    image::{
        Image, ImageAspect, ImageBuilder, ImageError, ImageFormat, ImageHandle, ImageSize,
        ImageUsage, ImageView, ImageViewBuilder, ImageViewHandle,
    },
};

/// A D32 depth image paired with an image view for depth attachments.
#[derive(Debug)]
pub struct DepthImage {
    image: Image,
    image_view: ImageView,
}

fn create_depth_image(
    backend: &mut ActiveGraphicsBackend,
    size: ImageSize,
) -> Result<(Image, ImageView), ImageError> {
    let image = ImageBuilder::new()
        .size(size)
        .format(ImageFormat::D32)
        .aspect(ImageAspect::Depth)
        .usage(&[ImageUsage::DepthAttachment])
        .build(backend)?;
    let image_view = ImageViewBuilder::new().image(image.handle()).build(backend)?;
    Ok((image, image_view))
}

impl DepthImage {
    /// Creates a new depth image of the given `size` and its image view.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to create the depth image.
    /// - [`ImageError::Backend`] if the backend fails to create the image view.
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        size: ImageSize,
    ) -> Result<DepthImage, ImageError> {
        let (image, image_view) = create_depth_image(backend, size)?;
        Ok(DepthImage { image, image_view })
    }

    /// Recreates the depth image and its image view at the given `size`.
    ///
    /// The new resources are created before the old ones are destroyed. If
    /// creating the new resources fails, the existing resources are left
    /// untouched.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to create the new depth image.
    /// - [`ImageError::Backend`] if the backend fails to create the new image view.
    /// - [`ImageError::Backend`] if the backend fails to destroy the previous image view.
    /// - [`ImageError::Backend`] if the backend fails to destroy the previous image.
    pub fn recreate(
        &mut self,
        backend: &mut ActiveGraphicsBackend,
        size: ImageSize,
    ) -> Result<(), ImageError> {
        let (image, image_view) = create_depth_image(backend, size)?;
        std::mem::replace(&mut self.image_view, image_view).destroy(backend)?;
        std::mem::replace(&mut self.image, image).destroy(backend)?;
        Ok(())
    }

    /// Returns the handle of the underlying depth image.
    pub fn image_handle(&self) -> ImageHandle { self.image.handle() }

    /// Returns the handle of the underlying depth image view.
    pub fn image_view_handle(&self) -> ImageViewHandle { self.image_view.handle() }
}
