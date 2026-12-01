use crate::{
    assets::{
        core::{material::Material, mesh::Mesh},
        library::AssetHandle,
    },
    ecs::world::component::Component,
};

#[derive(Debug, Component)]
pub struct MeshRenderer {
    pub mesh: AssetHandle<Mesh>,
    pub material: AssetHandle<Material>,
}

impl MeshRenderer {
    pub fn new(mesh: AssetHandle<Mesh>, material: AssetHandle<Material>) -> MeshRenderer {
        MeshRenderer { mesh, material }
    }
}
