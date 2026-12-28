//! Module responsible for defining the camera component.

use crate::{create_counter, ecs::world::component::Component, utils::{IdType, identifiable::Identifiable}};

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
    /// Creates a camera with the given vertical field of view and clipping planes.
    pub fn new(vertical_fov: f32, near_clipping_plane: f32, far_clipping_plane: f32) -> Camera {
        Camera {
            camera_id: ID_COUNTER.next(),
            vertical_fov,
            near_clipping_plane,
            far_clipping_plane,
        }
    }
}

impl Identifiable for Camera {
    fn id(&self) -> IdType {
        self.camera_id
    }
}
