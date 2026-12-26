//! Module responsible for adding components to entities.

use crate::ecs::world::{
    archetype::{Archetype, ArchetypeError, ArchetypeId},
    spawn::Spawn,
};

/// Marks a type that can be used to add components to an entity.
/// It is automatically implemented for all types implementing [`Spawn`].
pub trait AddComponent: Send + Sync + 'static {
    /// Returns an id describing the components added by this type.
    ///
    /// # Errors
    ///
    /// - [`ArchetypeError::BundleCannotContainManyValuesOfTheSameType`] if
    ///   the add bundle contains duplicate component types.
    /// - [`ArchetypeError::BundleCannotContainManyValuesOfTheSameTypeMerge`] if
    ///   merging the archetype ids of a tuple's components finds duplicate
    ///   component types.
    fn archetype_id(&self) -> Result<ArchetypeId, ArchetypeError>;
    /// Adds this type's components to the given [`Archetype`].
    ///
    /// # Errors
    ///
    /// - [`ArchetypeError::TypeNotFound`] if `archetype` does not contain a
    ///   column for one of the components.
    /// - [`ArchetypeError::ArchetypeColumnNotWritable`] if the column for one
    ///   of the components is currently borrowed and cannot be written to.
    fn add_to(&self, archetype: &mut Archetype) -> Result<(), ArchetypeError>;
}

impl<T: Spawn> AddComponent for T {
    fn archetype_id(&self) -> Result<ArchetypeId, ArchetypeError> { self.archetype_id() }
    fn add_to(&self, archetype: &mut Archetype) -> Result<(), ArchetypeError> {
        Spawn::spawn(self, archetype)
    }
}
