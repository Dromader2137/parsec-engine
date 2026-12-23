//! Module responsible for deleting components from entites.

use crate::ecs::world::archetype::{ArchetypeError, ArchetypeId};

/// Represents a type that can be used to remove components from an entity.
/// It is automatically implemented for all types implementing [`Spawn`].
pub trait RemoveComponent: Send + Sync + 'static {
    /// Returns the archetype identifier associated with removing this component.
    ///
    /// # Errors
    ///
    /// Returns an [`ArchetypeError`] if the archetype identifier cannot be resolved.
    fn archetype_id() -> Result<ArchetypeId, ArchetypeError>
    where
        Self: Sized;
}
