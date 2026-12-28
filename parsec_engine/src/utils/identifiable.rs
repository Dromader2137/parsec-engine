//! Module responsible for storing and retrieving values by a stable identifier.

use std::collections::{
    HashMap, hash_map::{Drain, Entry, Values, ValuesMut},
};

use crate::utils::IdType;

/// A type that can be uniquely identified by an [`IdType`].
pub trait Identifiable {
    /// Returns the identifier associated with this value.
    fn id(&self) -> IdType;
}

/// A hashmap-backed store of [`Identifiable`] values indexed by their identifier.
pub struct IdStore<T: Identifiable> {
    elements: HashMap<IdType, T>,
}

impl<T: Identifiable> Default for IdStore<T> {
    fn default() -> Self { Self::new() }
}

impl<T: Identifiable> IdStore<T> {
    /// Creates a new, empty [`IdStore`].
    pub fn new() -> IdStore<T> { IdStore { elements: HashMap::new() } }

    /// Inserts `value` into the store and returns its identifier, replacing any existing value
    /// with the same identifier.
    pub fn push(&mut self, value: T) -> IdType {
        let id = value.id();
        self.elements.insert(value.id(), value);
        id
    }

    /// Returns a reference to the value with the given `id`, if present.
    pub fn get(&self, id: IdType) -> Option<&T> { self.elements.get(&id) }

    /// Returns a mutable reference to the value with the given `id`, if present.
    pub fn get_mut(&mut self, id: IdType) -> Option<&mut T> { self.elements.get_mut(&id) }

    /// Returns an iterator over references to the stored values.
    pub fn iter(&mut self) -> Values<'_, IdType, T> { self.elements.values() }

    /// Returns an iterator over mutable references to the stored values.
    pub fn iter_mut(&mut self) -> ValuesMut<'_, IdType, T> { self.elements.values_mut() }
    
    /// Returns an iterator over mutable references to the stored values.
    pub fn drain(&mut self) -> Drain<'_, IdType, T> { self.elements.drain() }

    /// Returns an entry stored under `id`.
    pub fn entry(&mut self, id: IdType) -> Entry<'_, IdType, T> { self.elements.entry(id) }
}
