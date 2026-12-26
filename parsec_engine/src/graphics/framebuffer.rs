//! Framebuffer handles, objects, and builder for managing render targets and their attachments.

use crate::{
    graphics::{
        ActiveGraphicsBackend, backend::BackendError, image::ImageViewHandle,
        renderpass::RenderpassHandle,
    },
    math::uvec::Vec2u,
};

/// A lightweight identifier for a framebuffer managed by the graphics backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FramebufferHandle {
    id: u32,
}

impl FramebufferHandle {
    /// Creates a framebuffer handle from a raw backend identifier.
    pub fn new(id: u32) -> Self { Self { id } }
    /// Returns the raw backend identifier for this framebuffer handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A framebuffer together with its attachments, renderpass, and dimensions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Framebuffer {
    handle: FramebufferHandle,
    attachments: Vec<ImageViewHandle>,
    renderpass: RenderpassHandle,
    size: Vec2u,
}

impl Framebuffer {
    fn new(
        handle: FramebufferHandle,
        attachments: Vec<ImageViewHandle>,
        renderpass: RenderpassHandle,
        size: Vec2u,
    ) -> Self {
        Self { handle, attachments, renderpass, size }
    }

    /// Returns the handle identifying this framebuffer.
    pub fn handle(&self) -> FramebufferHandle { self.handle }
    /// Returns the raw backend identifier for this framebuffer.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Returns the image views attached to this framebuffer.
    pub fn attachments(&self) -> &[ImageViewHandle] { &self.attachments }
    /// Returns the dimensions of this framebuffer.
    pub fn size(&self) -> Vec2u { self.size }
    /// Returns the renderpass associated with this framebuffer.
    pub fn renderpass(&self) -> RenderpassHandle { self.renderpass }

    /// Destroys the framebuffer through the active graphics backend.
    ///
    /// # Errors
    ///
    /// - [`FramebufferError::Backend`] if the graphics backend fails to delete the
    ///   framebuffer.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), FramebufferError> {
        Ok(backend.delete_framebuffer(self)?)
    }
}

/// A builder for configuring and creating a [`Framebuffer`].
pub struct FramebufferBuilder {
    attachments: Vec<ImageViewHandle>,
    size: Option<Vec2u>,
    renderpass: Option<RenderpassHandle>,
}

impl Default for FramebufferBuilder {
    fn default() -> Self { Self::new() }
}

impl FramebufferBuilder {
    /// Creates an empty framebuffer builder with no attachments, size, or renderpass.
    pub fn new() -> Self { Self { attachments: Vec::new(), size: None, renderpass: None } }

    /// Adds an image view attachment to the framebuffer being built.
    pub fn attachment(mut self, view: ImageViewHandle) -> Self {
        self.attachments.push(view);
        self
    }

    /// Sets the dimensions of the framebuffer being built.
    pub fn size(mut self, size: Vec2u) -> Self {
        self.size = Some(size);
        self
    }

    /// Sets the renderpass for the framebuffer being built.
    pub fn renderpass(mut self, renderpass: RenderpassHandle) -> Self {
        self.renderpass = Some(renderpass);
        self
    }

    /// Builds the framebuffer and creates it through the active graphics backend.
    ///
    /// # Errors
    ///
    /// - [`FramebufferError::RenderpassSizeNotSet`] if no size was set.
    /// - [`FramebufferError::RenderpassNotSet`] if no renderpass was set.
    /// - [`FramebufferError::Backend`] if the graphics backend fails to create the
    ///   framebuffer.
    pub fn build(
        self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<Framebuffer, FramebufferError> {
        let size = self.size.ok_or(FramebufferError::RenderpassSizeNotSet)?;
        let renderpass = self.renderpass.ok_or(FramebufferError::RenderpassNotSet)?;
        let handle = backend.create_framebuffer(size, &self.attachments, renderpass)?;
        Ok(Framebuffer::new(handle, self.attachments, renderpass, size))
    }
}

/// Errors that can occur while building or destroying a framebuffer.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum FramebufferError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// The framebuffer size was not set before building.
    #[error("framebuffer size not set")]
    RenderpassSizeNotSet,
    /// The renderpass was not set before building.
    #[error("renderpass not set")]
    RenderpassNotSet,
}
