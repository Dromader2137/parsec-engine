//! Things that don't fit anywhere else / are used everywhere.

use crate::utils::borrowing::AccessError;

/// The integer type used for identifiers throughout the engine.
pub type IdType = u32;

pub mod borrowing;
pub mod id_counter;
pub mod identifiable;
pub mod small_vec;

/// Errors returned by utility operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum UtilsError {
    /// Failed to access a value through a borrowing container.
    #[error("failed to access value: {0}")]
    Access(#[from] AccessError),
}
