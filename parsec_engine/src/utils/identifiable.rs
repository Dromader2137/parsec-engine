//! Utilities for storing and retrieving values by a stable identifier.
//!
//! This module provides the [`Identifiable`] trait, which associates a value
//! with an [`IdType`], and [`IdStore`], a map-backed collection that indexes
//! values by their identifier.

use std::collections::{
    HashMap,
    hash_map::{Values, ValuesMut},
};

use crate::utils::IdType;

/// A type that can be uniquely identified by an [`IdType`].
pub trait Identifiable {
    /// Returns the identifier associated with this value.
    fn id(&self) -> IdType;
}

/// A map-backed store of [`Identifiable`] values indexed by their identifier.
pub struct IdStore<T: Identifiable> {
    elements: HashMap<IdType, T>,
}

impl<T: Identifiable> Default for IdStore<T> {
    fn default() -> Self { Self::new() }
}

impl<T: Identifiable> IdStore<T> {
    /// Creates a new, empty [`IdStore`].
    pub fn new() -> IdStore<T> { IdStore { elements: HashMap::new() } }

    /// Inserts `value` into the store and returns its identifier.
    ///
    /// If a value with the same identifier already exists, it is replaced.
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
}
