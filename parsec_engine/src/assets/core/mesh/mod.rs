//! Module responsible for defining mesh assets.

use crate::{
    assets::{Asset, library::AssetLibrary},
    ecs::resources::Resources,
    graphics::{ActiveGraphicsBackend, buffer::BufferError, pipeline::DefaultVertex},
    math::vec::{Vec2f, Vec3f},
    renderer::{Renderer, mesh_data::MeshData},
};

/// Wavefront OBJ mesh loading support.
pub mod obj;

/// Raw mesh data supplied as an asset's cook input.
#[derive(Debug, Default)]
pub struct InputMesh {
    /// Vertex positions.
    pub positions: Vec<Vec3f>,
    /// Vertex normals.
    pub normals: Vec<Vec3f>,
    /// Vertex texture coordinates.
    pub uvs: Vec<Vec2f>,
    /// Triangle indices into the vertex attribute arrays.
    pub indices: Vec<u32>,
}

/// Serialized intermediate representation of a cooked mesh.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct CookedMesh {
    positions: Vec<Vec3f>,
    normals: Vec<Vec3f>,
    uvs: Vec<Vec2f>,
    indices: Vec<u32>,
}

impl CookedMesh {
    /// Creates a cooked mesh from its vertex attribute arrays and indices.
    pub fn new(
        positions: Vec<Vec3f>,
        normals: Vec<Vec3f>,
        uvs: Vec<Vec2f>,
        indices: Vec<u32>,
    ) -> Self {
        Self { positions, normals, uvs, indices }
    }

    /// Converts raw input mesh data into a cooked mesh.
    pub fn from_input(input_mesh: InputMesh) -> Self {
        Self::new(input_mesh.positions, input_mesh.normals, input_mesh.uvs, input_mesh.indices)
    }
}

/// Runtime mesh asset backed by a GPU mesh data store entry.
#[derive(Debug)]
pub struct Mesh {
    /// Interleaved vertices uploaded to the graphics backend.
    pub vertices: Vec<DefaultVertex>,
    /// Triangle indices into [`Self::vertices`].
    pub indices: Vec<u32>,
    /// Identifier of the uploaded mesh data in the graphics backend store, if loaded.
    pub data_id: u32,
}

impl Mesh {
    fn from_cooked(cooked: CookedMesh) -> Self {
        let vertices = cooked
            .positions
            .iter()
            .zip(cooked.uvs.iter())
            .zip(cooked.normals.iter())
            .map(|((pos, uv), norm)| DefaultVertex::new(*pos, *norm, *uv))
            .collect();
        Self { vertices, indices: cooked.indices, data_id: 0 }
    }
}

/// Errors that can occur while cooking an input mesh.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MeshCookError {}

/// Errors that can occur while loading a cooked mesh into graphics resources.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MeshLoadError {
    /// The active graphics backend was not found in resources.
    #[error("graphics backend not found in resources")]
    GraphicsBackendNotFound,
    /// The active renderer was not found in resources.
    #[error("resources not found in resources")]
    RendererNotFound,
    /// Creating or uploading the graphics buffer failed.
    #[error(transparent)]
    Buffer(#[from] BufferError),
}

impl Asset for Mesh {
    type Input = InputMesh;
    type Cooked = CookedMesh;
    type CookError = MeshCookError;
    type LoadError = MeshLoadError;

    const ASSET_TYPE: &'static str = "mesh";

    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        Ok(CookedMesh::from_input(input_data))
    }

    fn load(
        cooked: Self::Cooked,
        _assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError> {
        let mut mesh = Mesh::from_cooked(cooked);
        let mesh_data = {
            let mut backend = resources
                .get_mut::<ActiveGraphicsBackend>()
                .ok_or(MeshLoadError::GraphicsBackendNotFound)?;
            MeshData::new(&mut backend, &mesh.vertices, &mesh.indices)?
        };
        let mut renderer =
            resources.get_mut::<Renderer>().ok_or(MeshLoadError::RendererNotFound)?;
        let id = renderer.meshes.push(mesh_data);
        mesh.data_id = id;
        Ok(mesh)
    }
}
