//! Mesh type, source file handler and asset definitions.
//!
//! Defines the raw input mesh, its serialized cooked form, the runtime GPU-backed
//! mesh asset, and the error types produced while cooking and loading meshes.

use crate::{
    assets::{Asset, library::AssetLibrary},
    create_counter,
    ecs::resources::Resources,
    graphics::{ActiveGraphicsBackend, buffer::BufferError, pipeline::DefaultVertex},
    math::vec::{Vec2f, Vec3f},
    renderer::mesh_data::MeshData,
    utils::{
        IdType,
        identifiable::{IdStore, Identifiable},
    },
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
    /// Vertex positions.
    positions: Vec<Vec3f>,
    /// Vertex normals.
    normals: Vec<Vec3f>,
    /// Vertex texture coordinates.
    uvs: Vec<Vec2f>,
    /// Triangle indices into the vertex attribute arrays.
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
    /// Unique identifier for this mesh asset.
    mesh_id: IdType,
    /// Interleaved vertices uploaded to the graphics backend.
    pub vertices: Vec<DefaultVertex>,
    /// Triangle indices into [`Self::vertices`].
    pub indices: Vec<u32>,
    /// Identifier of the uploaded mesh data in the graphics backend store, if loaded.
    pub data_id: Option<u32>,
}

create_counter! {ID_COUNTER}
impl Mesh {
    /// Creates a new mesh with a fresh identifier and no uploaded GPU data.
    pub fn new(vertices: Vec<DefaultVertex>, indices: Vec<u32>) -> Mesh {
        Mesh { mesh_id: ID_COUNTER.next(), vertices, indices, data_id: None }
    }

    fn from_cooked(cooked: CookedMesh) -> Self {
        let vertices = cooked
            .positions
            .iter()
            .zip(cooked.uvs.iter())
            .zip(cooked.normals.iter())
            .map(|((pos, uv), norm)| DefaultVertex::new(*pos, *norm, *uv))
            .collect();
        Self::new(vertices, cooked.indices)
    }
}

impl Identifiable for Mesh {
    //piwo
    fn id(&self) -> IdType { self.mesh_id }
}

/// Errors that can occur while cooking an input mesh.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MeshCookError {}

/// Errors that can occur while loading a cooked mesh into graphics resources.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum MeshLoadError {
    /// The active graphics backend was not present in resources.
    #[error("graphics backend not found in resources")]
    GraphicsBackendNotFound,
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

    /// Cooks raw input mesh data into its serializable intermediate form.
    ///
    /// # Errors
    ///
    /// - This function is infallible; [`MeshCookError`] is never returned.
    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        Ok(CookedMesh::from_input(input_data))
    }

    /// Loads a cooked mesh into graphics backend buffers and registers its data.
    ///
    /// # Errors
    ///
    /// - [`MeshLoadError::GraphicsBackendNotFound`] if no [`ActiveGraphicsBackend`]
    ///   is available in `resources`.
    /// - [`MeshLoadError::Buffer`] if creating or uploading the mesh buffers fails
    ///   with a [`BufferError`].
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
        let mut mesh_data_store =
            resources.get_add::<IdStore<MeshData<DefaultVertex>>>(IdStore::new());
        let id = mesh_data_store.push(mesh_data);
        mesh.data_id = Some(id);
        Ok(mesh)
    }
}
