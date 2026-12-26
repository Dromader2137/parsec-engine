//! Sampler resources for image sampling in the graphics subsystem.
//!
//! This module provides [`SamplerHandle`], [`Sampler`], and [`SamplerBuilder`]
//! for creating, identifying, and destroying backend image samplers.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// Opaque identifier for a graphics sampler resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SamplerHandle {
    id: u32,
}

impl SamplerHandle {
    /// Creates a new [`SamplerHandle`] from the given raw identifier.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the raw identifier of this sampler handle.
    pub fn id(&self) -> u32 { self.id }
}

/// An owned graphics sampler resource.
#[derive(Debug)]
pub struct Sampler {
    handle: SamplerHandle,
}

impl Sampler {
    fn new(handle: SamplerHandle) -> Self { Self { handle } }

    /// Returns the [`SamplerHandle`] associated with this sampler.
    pub fn handle(&self) -> SamplerHandle { self.handle }

    /// Returns the raw identifier of this sampler.
    pub fn id(&self) -> u32 { self.handle.id }

    /// Destroys this sampler, releasing its backend resource.
    ///
    /// # Errors
    ///
    /// - [`SamplerError::Backend`] if the graphics backend fails to delete the
    ///   sampler and returns a [`BackendError`].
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
    /// Creates a new [`SamplerBuilder`].
    pub fn new() -> Self { Self }

    /// Builds a [`Sampler`] using the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`SamplerError::Backend`] if the graphics backend fails to create the
    ///   sampler and returns a [`BackendError`].
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Sampler, SamplerError> {
        let handle = backend.create_image_sampler()?;
        Ok(Sampler::new(handle))
    }
}

/// Errors that can occur during sampler creation or destruction.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SamplerError {
    /// A backend error occurred while creating or deleting a sampler.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
