//! Smart pointers providing shared and exclusive access to ECS resources.
//!
//! [`Resource`] and [`ResourceMut`] dereference to a borrowed resource value while
//! tracking access through [`BorrowingStats`], rejecting conflicting borrows and
//! releasing them on drop.

use std::{
    marker::PhantomData,
    ops::{Deref, DerefMut},
    sync::Arc,
};

use crate::{
    ecs::resources::ResourceMarker,
    utils::borrowing::{AccessError, BorrowingStats},
};

/// A shared borrow guard granting immutable access to an ECS resource of type `R`.
///
/// The borrow is released when this guard is dropped. While it is alive, conflicting
/// mutable borrows of the same resource are rejected.
pub struct Resource<'a, R: ResourceMarker> {
    pub(super) value: *const R,
    pub(super) borrowing: Arc<BorrowingStats>,
    _marker: PhantomData<&'a R>,
}

impl<'a, R: ResourceMarker> Resource<'a, R> {
    pub(super) fn new(value: &R, borrowing: Arc<BorrowingStats>) -> Result<Self, AccessError> {
        borrowing.borrow()?;
        Ok(Self { value: value as *const R, borrowing, _marker: PhantomData })
    }
}

/// An exclusive borrow guard granting mutable access to an ECS resource of type `R`.
///
/// The borrow is released when this guard is dropped. While it is alive, any other
/// borrow of the same resource is rejected.
pub struct ResourceMut<'a, R: ResourceMarker> {
    pub(super) value: *mut R,
    pub(super) borrowing: Arc<BorrowingStats>,
    _marker: PhantomData<&'a R>,
}

impl<'a, R: ResourceMarker> ResourceMut<'a, R> {
    pub(super) fn new(value: &R, borrowing: Arc<BorrowingStats>) -> Result<Self, AccessError> {
        borrowing.borrow_mut()?;
        Ok(Self { value: value as *const R as *mut R, borrowing, _marker: PhantomData })
    }
}

impl<'a, R: ResourceMarker> Deref for Resource<'a, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        // SAFETY:
        // - Resource is !Send + !Sync so there is no risk regarding
        // the raw pointer being passed between threads.
        // - BorrowingStats track how many resources of a certain type exist
        // and what is their mutability to make sure aliasin rules are upheld.
        unsafe { &*self.value }
    }
}

impl<'a, R: ResourceMarker> Deref for ResourceMut<'a, R> {
    type Target = R;

    fn deref(&self) -> &Self::Target {
        // SAFETY:
        // - Resource is !Send + !Sync so there is no risk regarding
        // the raw pointer being passed between threads.
        // - BorrowingStats track how many resources of a certain type exist
        // and what is their mutability to make sure aliasin rules are upheld.
        unsafe { &*self.value }
    }
}

impl<'a, R: ResourceMarker> DerefMut for ResourceMut<'a, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        // SAFETY:
        // - Resource is !Send + !Sync so there is no risk regarding
        // the raw pointer being passed between threads.
        // - BorrowingStats track how many resources of a certain type exist
        // and what is their mutability to make sure aliasin rules are upheld.
        unsafe { &mut *self.value }
    }
}

impl<'a, R: ResourceMarker> Drop for Resource<'a, R> {
    fn drop(&mut self) { self.borrowing.free(); }
}

impl<'a, R: ResourceMarker> Drop for ResourceMut<'a, R> {
    fn drop(&mut self) { self.borrowing.free(); }
}
