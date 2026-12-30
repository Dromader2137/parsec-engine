//! Module responsible for defining the transform component.

use crate::{
    create_counter, ecs::world::component::Component, math::{position::Position, quat::Quat, vec::Vec3f}, utils::{IdType, identifiable::Identifiable},
};

/// Stores the spatial position, scale, and rotation of an entity in the scene.
#[derive(Debug, Component)]
pub struct Transform {
    transform_id: IdType,
    /// The world-space position of the entity.
    pub position: Position,
    /// The per-axis scale factor applied to the entity.
    pub scale: Vec3f,
    /// The rotation quaternion applied to the entity.
    pub rotation: Quat,
}

create_counter! {ID_COUNTER}
impl Transform {
    /// Creates a transform with the given position, scale, and rotation.
    pub fn new(position: Position, scale: Vec3f, rotation: Quat) -> Transform {
        Transform { transform_id: ID_COUNTER.next(), position, scale, rotation }
    }
}

impl Identifiable for Transform {
    fn id(&self) -> IdType { self.transform_id }
}
