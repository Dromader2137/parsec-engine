//! Error types and conversion helpers for `parsec_engine`.
//!
//! This module provides [`SystemError`] for wrapping arbitrary system/backend
//! errors and [`NoneErr`] / [`NoneToErr`] for turning `None` values into errors.

use std::{
    error::Error,
    fmt::{Debug, Display},
};

/// A boxed, thread-safe system error with its source preserved.
///
/// Wraps any [`Error`] that is [`Send`], [`Sync`], and `'static`, and displays
/// the underlying source error.
#[derive(Debug)]
pub struct SystemError {
    source: Box<dyn Error + Send + Sync + 'static>,
}

impl Display for SystemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.source)
    }
}

impl<T: Error + Send + Sync + 'static> From<T> for SystemError {
    fn from(value: T) -> Self { SystemError { source: Box::new(value) } }
}

/// Error returned when a `None` option value is accessed as an error.
#[derive(Debug, thiserror::Error)]
#[error("tried to access a None option")]
pub struct NoneErr;

/// Extension trait for converting an optional value into a [`Result`].
pub trait NoneToErr<T>
where
    Self: Sized,
{
    /// Converts `self` into a [`Result`], failing with [`NoneErr`] on `None`.
    ///
    /// # Errors
    ///
    /// Returns [`NoneErr`] if `self` is `None`.
    fn to_err(self) -> Result<T, NoneErr>;
}

impl<T> NoneToErr<T> for Option<T> {
    fn to_err(self) -> Result<T, NoneErr> { self.ok_or(NoneErr) }
}
