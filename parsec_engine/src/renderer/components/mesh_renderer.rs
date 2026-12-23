//! Mesh renderer component for associating renderable geometry and materials with entities.

use crate::{
    assets::{
        core::{material::Material, mesh::Mesh},
        library::AssetHandle,
    },
    ecs::world::component::Component,
};

/// ECS component that renders a mesh using a material.
#[derive(Debug, Component)]
pub struct MeshRenderer {
    /// Handle to the mesh asset to render.
    pub mesh: AssetHandle<Mesh>,
    /// Handle to the material asset used to shade the mesh.
    pub material: AssetHandle<Material>,
}

impl MeshRenderer {
    /// Creates a new `MeshRenderer` from the given mesh and material handles.
    pub fn new(mesh: AssetHandle<Mesh>, material: AssetHandle<Material>) -> MeshRenderer {
        MeshRenderer { mesh, material }
    }
}
