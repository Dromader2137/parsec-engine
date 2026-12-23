//! Module responsible for adding components to entities.

use crate::ecs::world::{
    archetype::{Archetype, ArchetypeError, ArchetypeId},
    spawn::Spawn,
};

/// Marks a type that can be used to add components to an entity.
/// It is automatically implemented for all types implementing [`Spawn`].
pub trait AddComponent: Send + Sync + 'static {
    /// Returns the [`ArchetypeId`] describing the components added by this type.
    ///
    /// # Errors
    ///
    /// - If the component bundle contains multiple values of the same type.
    fn archetype_id(&self) -> Result<ArchetypeId, ArchetypeError>;
    /// Adds this type's components to the given [`Archetype`].
    ///
    /// # Errors
    ///
    /// - If the component bundle contains multiple values of the same type.
    /// - If the archetype does not contain a column for one of the components.
    fn add_to(&self, archetype: &mut Archetype) -> Result<(), ArchetypeError>;
}

impl<T: Spawn> AddComponent for T {
    fn archetype_id(&self) -> Result<ArchetypeId, ArchetypeError> { self.archetype_id() }
    fn add_to(&self, archetype: &mut Archetype) -> Result<(), ArchetypeError> {
        Spawn::spawn(self, archetype)
    }
}
