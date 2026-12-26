//! Module responsible for image samplers.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// An opaque identifier for a texture sampler.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SamplerHandle {
    id: u32,
}

impl SamplerHandle {
    /// Creates a sampler handle with a backend-assigned identifier.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the backend-assigned identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// An owned graphics sampler resource.
#[derive(Debug)]
pub struct Sampler {
    handle: SamplerHandle,
}

impl Sampler {
    fn new(handle: SamplerHandle) -> Self { Self { handle } }

    /// Returns the handle identifying this sampler.
    pub fn handle(&self) -> SamplerHandle { self.handle }

    /// Returns the underlying identifier of this sampler.
    pub fn id(&self) -> u32 { self.handle.id }

    /// Destroys this sampler on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`SamplerError::Backend`] if the backend fails to delete the sampler.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), SamplerError> {
        Ok(backend.delete_image_sampler(self)?)
    }
}

/// Builder for creating a [`Sampler`].
pub struct SamplerBuilder;

impl Default for SamplerBuilder {
    fn default() -> Self { Self::new() }
}

impl SamplerBuilder {
    /// Creates a new sampler builder.
    pub fn new() -> Self { Self }

    /// Builds the sampler on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`SamplerError::Backend`] if the backend fails to create the sampler.
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Sampler, SamplerError> {
        let handle = backend.create_image_sampler()?;
        Ok(Sampler::new(handle))
    }
}

/// Error that can occur when operating on a sampler.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SamplerError {
    /// Error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
