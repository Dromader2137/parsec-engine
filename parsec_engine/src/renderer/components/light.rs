//! Module responsible for defining the light component.

use crate::{create_counter, ecs::world::component::Component, math::vec::Vec3f, utils::IdType};

/// ECS component describing a directional light source.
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
    /// Creates a light with the given direction, up vector, and color.
    pub fn new(direction: Vec3f, up: Vec3f, color: Vec3f) -> Self {
        Self { light_id: ID_COUNTER.next(), direction, up, color }
    }

    /// Returns the unique identifier of the light.
    pub fn light_id(&self) -> u32 { self.light_id }
}
