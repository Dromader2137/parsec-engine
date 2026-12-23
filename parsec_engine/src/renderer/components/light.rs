//! Directional light component and its identifier allocation.
//!
//! Defines the [`Light`] ECS component, which stores a light direction, an up vector, and a
//! color, along with helpers to construct lights and retrieve their unique light ID.

use crate::{create_counter, ecs::world::component::Component, math::vec::Vec3f, utils::IdType};

/// An ECS component describing a directional light source.
///
/// Each light is assigned a unique identifier on construction, and stores the direction the
/// light points in, its up vector, and its color.
#[derive(Debug, Component)]
pub struct Light {
    light_id: IdType,
    /// The normalized direction in which the light points.
    pub direction: Vec3f,
    /// The up vector used to orient the light's coordinate frame.
    pub up: Vec3f,
    /// The RGB color of the emitted light.
    pub color: Vec3f,
}

create_counter! {ID_COUNTER}
impl Light {
    /// Creates a new light with the given direction, up vector, and color.
    ///
    /// A unique light ID is allocated from the global ID counter.
    pub fn new(direction: Vec3f, up: Vec3f, color: Vec3f) -> Self {
        Self { light_id: ID_COUNTER.next(), direction, up, color }
    }

    /// Returns the unique identifier assigned to this light.
    pub fn light_id(&self) -> u32 { self.light_id }
}
