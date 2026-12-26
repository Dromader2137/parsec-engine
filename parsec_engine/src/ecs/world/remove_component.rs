//! Module responsible for deleting components from entites.

use crate::ecs::world::archetype::{ArchetypeError, ArchetypeId};

/// Represents a type that can be used to remove components from an entity.
/// It is automatically implemented for all types implementing
/// [`Spawn`][crate::ecs::world::spawn::Spawn].
pub trait RemoveComponent: Send + Sync + 'static {
    /// Returns the archetype identifier associated with removing this component.
    ///
    /// # Errors
    ///
    /// - [`ArchetypeError::BundleCannotContainManyValuesOfTheSameType`] if
    ///   [`ArchetypeId::new`] rejects duplicate component type ids within a bundle.
    /// - [`ArchetypeError::BundleCannotContainManyValuesOfTheSameTypeMerge`] if
    ///   merging the archetype ids of a tuple's components finds duplicate component types.
    fn archetype_id() -> Result<ArchetypeId, ArchetypeError>
    where
        Self: Sized;
}
