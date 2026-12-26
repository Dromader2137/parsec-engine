//! Renderpass configuration and lifecycle types.
//!
//! A renderpass describes the sequence of attachments used during rendering,
//! including their load/store behavior and clear values. This module provides
//! [`RenderpassBuilder`] for constructing renderpasses and [`Renderpass`] for
//! managing their backend lifecycle.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError, image::ImageFormat};

/// An opaque identifier for a GPU renderpass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RenderpassHandle {
    id: u32,
}

impl RenderpassHandle {
    /// Creates a new handle from the given raw identifier.
    pub fn new(id: u32) -> Self { Self { id } }
    /// Returns the raw identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A GPU renderpass and its configured attachments.
#[derive(Debug, Clone, PartialEq)]
pub struct Renderpass {
    handle: RenderpassHandle,
    attachments: Vec<RenderpassAttachment>,
}

impl Renderpass {
    fn new(handle: RenderpassHandle, attachments: Vec<RenderpassAttachment>) -> Self {
        Self { handle, attachments }
    }

    /// Returns the opaque handle of this renderpass.
    pub fn handle(&self) -> RenderpassHandle { self.handle }
    /// Returns the raw identifier of this renderpass.
    pub fn id(&self) -> u32 { self.handle.id }
    /// Returns the slice of attachments configured for this renderpass.
    pub fn attachments(&self) -> &[RenderpassAttachment] { &self.attachments }

    /// Destroys this renderpass, releasing its backend resources.
    ///
    /// # Errors
    ///
    /// - [`RenderpassError::Backend`] if the backend fails to delete the
    ///   renderpass, wrapping a [`BackendError`] when the renderpass is not
    ///   found or cannot be destroyed.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), RenderpassError> {
        Ok(backend.delete_renderpass(self)?)
    }
}

/// A builder for configuring and creating a [`Renderpass`].
pub struct RenderpassBuilder {
    attachments: Vec<RenderpassAttachment>,
}

impl Default for RenderpassBuilder {
    fn default() -> Self { Self::new() }
}

impl RenderpassBuilder {
    /// Creates an empty renderpass builder with no attachments.
    pub fn new() -> Self { Self { attachments: Vec::new() } }

    /// Appends an attachment to the renderpass configuration and returns the
    /// builder.
    pub fn attachment(mut self, attachment: RenderpassAttachment) -> Self {
        self.attachments.push(attachment);
        self
    }

    /// Builds the renderpass with the configured attachments on the given
    /// backend.
    ///
    /// # Errors
    ///
    /// - [`RenderpassError::Backend`] if the backend fails to create the
    ///   renderpass, wrapping a [`BackendError`] when renderpass creation fails
    ///   in the backend.
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Renderpass, RenderpassError> {
        let handle = backend.create_renderpass(&self.attachments)?;
        Ok(Renderpass::new(handle, self.attachments))
    }
}

/// The role of a renderpass attachment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderpassAttachmentType {
    /// A color attachment.
    Color,
    /// A depth attachment.
    Depth,
}

/// The operation performed on an attachment when loading its contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderpassAttachmentLoadOp {
    /// Preserves the existing contents of the attachment.
    Load,
    /// Clears the attachment to its configured clear value.
    Clear,
    /// Does not preserve the existing contents; the attachment is treated as
    /// undefined after loading.
    DontCare,
}

/// The operation performed on an attachment when storing its contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RenderpassAttachmentStoreOp {
    /// Stores the attachment contents for later use.
    Store,
    /// Does not store the attachment contents; the result is undefined.
    DontCare,
}

/// A value used to clear a renderpass attachment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RenderpassClearValue {
    /// A clear color consisting of red, green, blue, and alpha components.
    Color(f32, f32, f32, f32),
    /// A depth clear value.
    Depth(f32),
}

/// A single configured attachment of a renderpass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderpassAttachment {
    /// The role of the attachment in the renderpass.
    pub attachment_type: RenderpassAttachmentType,
    /// The operation applied when loading the attachment.
    pub load_op: RenderpassAttachmentLoadOp,
    /// The operation applied when storing the attachment.
    pub store_op: RenderpassAttachmentStoreOp,
    /// The image format of the attachment.
    pub image_format: ImageFormat,
    /// The value used to clear the attachment.
    pub clear_value: RenderpassClearValue,
}

/// An error that can occur during renderpass operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RenderpassError {
    /// An error returned by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
