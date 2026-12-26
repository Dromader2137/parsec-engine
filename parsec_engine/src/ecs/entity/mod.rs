//! Module responsible for entity identification.

/// Holds a unique id for an entity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entity {
    id: u32,
}

impl Entity {
    /// Creates a new `Entity` with the given unique identifier.
    pub fn new(id: u32) -> Entity { Entity { id } }

    /// Returns the unique identifier of this entity.
    pub fn id(&self) -> u32 { self.id }
}
