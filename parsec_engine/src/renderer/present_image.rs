//! Presentation image wrapper and its image view lifecycle.
//!
//! Provides [`PresentImage`], which pairs an [`ImageHandle`] with an
//! [`ImageView`] used to present the image, and supports recreating that view
//! when the underlying image changes.

use crate::graphics::{
    ActiveGraphicsBackend,
    image::{ImageError, ImageHandle, ImageView, ImageViewBuilder, ImageViewHandle},
};

/// Pairs an image with the image view used to present it.
#[derive(Debug)]
pub struct PresentImage {
    image_handle: ImageHandle,
    image_view: ImageView,
}

impl PresentImage {
    /// Creates a new present image and its image view on the backend.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to create the image view
    ///   for `image_handle`.
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        image_handle: ImageHandle,
    ) -> Result<PresentImage, ImageError> {
        let image_view = ImageViewBuilder::new().image(image_handle).build(backend)?;
        Ok(PresentImage { image_handle, image_view })
    }

    /// Recreates the image view for a new image and destroys the previous view.
    ///
    /// The new view is created before the previous view is destroyed. If
    /// destroying the previous view fails, the handle has already been swapped
    /// on `self` but `image_handle` is not stored, so the image handle remains
    /// the previous one.
    ///
    /// # Errors
    ///
    /// - [`ImageError::Backend`] if the backend fails to create the new image
    ///   view.
    /// - [`ImageError::Backend`] if the backend fails to destroy the previous
    ///   image view.
    pub fn recreate(
        &mut self,
        backend: &mut ActiveGraphicsBackend,
        image_handle: ImageHandle,
    ) -> Result<(), ImageError> {
        let image_view = ImageViewBuilder::new().image(image_handle).build(backend)?;
        std::mem::replace(&mut self.image_view, image_view).destroy(backend)?;
        self.image_handle = image_handle;
        Ok(())
    }

    /// Returns the handle of the image used for presentation.
    pub fn image_handle(&self) -> ImageHandle { self.image_handle }

    /// Returns the handle of the image view used for presentation.
    pub fn image_view_handle(&self) -> ImageViewHandle { self.image_view.handle() }
}
