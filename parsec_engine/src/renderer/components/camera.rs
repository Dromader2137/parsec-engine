//! Camera component for renderer entities.
//!
//! Provides a [`Camera`] ECS component storing a unique camera identifier along
//! with the vertical field of view and near/far clipping planes.

use crate::{create_counter, ecs::world::component::Component, utils::IdType};

/// ECS component describing a camera used by the renderer.
#[derive(Debug, Component)]
pub struct Camera {
    camera_id: IdType,
    /// The camera's vertical field of view, in radians.
    pub vertical_fov: f32,
    /// Distance to the near clipping plane.
    pub near_clipping_plane: f32,
    /// Distance to the far clipping plane.
    pub far_clipping_plane: f32,
}

create_counter! {ID_COUNTER}
impl Camera {
    /// Creates a new camera with the given vertical field of view and clipping planes.
    ///
    /// Assigns a fresh unique camera identifier from the internal counter.
    pub fn new(vertical_fov: f32, near_clipping_plane: f32, far_clipping_plane: f32) -> Camera {
        Camera {
            camera_id: ID_COUNTER.next(),
            vertical_fov,
            near_clipping_plane,
            far_clipping_plane,
        }
    }

    /// Returns the unique identifier assigned to this camera.
    pub fn camera_id(&self) -> u32 { self.camera_id }
}
