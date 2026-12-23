//! Draw queue entries describing geometry to be rendered each frame.

/// A draw entry pairing a mesh and material with camera and transform references.
#[derive(Debug)]
pub struct MeshAndMaterial {
    /// Index or handle of the mesh to draw.
    pub mesh: u32,
    /// Index or handle of the material applied to the mesh.
    pub material: u32,
    /// Index or handle of the camera used for this draw.
    pub camera: u32,
    /// Index or handle of the camera's transform.
    pub camera_transform: u32,
    /// Index or handle of the model transform.
    pub transform: u32,
}

/// A single kind of draw command queued for rendering.
#[derive(Debug)]
pub enum Draw {
    /// Draw a mesh using a material and transform data.
    MeshAndMaterial(MeshAndMaterial),
}
