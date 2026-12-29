//! Core engine for the Parsec game engine.
//!
//! This crate brings together the application loop, asset loading, ECS,
//! graphics and rendering abstractions, input handling, math utilities,
//! timing, and shared error types used by Parsec-based games.

#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
// #![deny(missing_docs)]
// #![deny(rustdoc::all)]

pub mod app;
pub mod assets;
pub mod ctx;
pub mod ecs;
pub mod error;
pub mod graphics;
pub mod input;
pub mod math;
pub mod renderer;
pub mod time;
pub mod utils;
pub mod physics;
