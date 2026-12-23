//! Transform component and its associated creation and lookup methods.
//!
//! Defines the [`Transform`] component, which stores an entity's position,
//! scale, and rotation in the renderer's scene representation.

use crate::{
    create_counter,
    ecs::world::component::Component,
    math::{quat::Quat, vec::Vec3f},
    utils::IdType,
};

/// Stores the spatial position, scale, and rotation of an entity in the scene.
#[derive(Debug, Component)]
pub struct Transform {
    transform_id: IdType,
    /// The world-space position of the entity.
    pub position: Vec3f,
    /// The per-axis scale factor applied to the entity.
    pub scale: Vec3f,
    /// The rotation quaternion applied to the entity.
    pub rotation: Quat,
}

create_counter! {ID_COUNTER}
impl Transform {
    /// Creates a new [`Transform`] with a freshly allocated transform identifier.
    pub fn new(position: Vec3f, scale: Vec3f, rotation: Quat) -> Transform {
        Transform { transform_id: ID_COUNTER.next(), position, scale, rotation }
    }

    /// Returns the unique identifier assigned to this transform.
    pub fn transform_id(&self) -> u32 { self.transform_id }
}
