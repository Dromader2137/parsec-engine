//! Per-frame engine context bundling mutable access to the core subsystems.
//!
//! [`Ctx`] groups the ECS world, shared resources, and asset library into one
//! struct so systems and engine stages can receive a single handle instead of
//! threading each subsystem separately.

use crate::{
    assets::library::AssetLibrary,
    ecs::{resources::Resources, world::World},
};

/// Borrowed engine context providing mutable access to core subsystems.
pub struct Ctx<'a> {
    /// The ECS world containing entities and components.
    pub world: &'a mut World,
    /// Shared resources accessible across systems.
    pub resources: &'a mut Resources,
    /// Library of loaded and managed assets.
    pub assets: &'a mut AssetLibrary,
}
