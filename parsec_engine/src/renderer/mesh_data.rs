//! GPU mesh buffer storage and draw-command recording helpers.
//!
//! Provides [`MeshBuffer`] for owning vertex and index buffers on the graphics
//! backend and [`MeshData`] for associating a mesh buffer with an identifier.

use std::marker::PhantomData;

use crate::{
    create_counter,
    graphics::{
        ActiveGraphicsBackend,
        buffer::{Buffer, BufferBuilder, BufferContent, BufferError, BufferUsage},
        command_list::{Command, CommandList},
        pipeline::Vertex,
    },
    utils::{IdType, identifiable::Identifiable},
};

/// A GPU-resident vertex and index buffer pair for meshes with vertex type `V`.
pub struct MeshBuffer<V: Vertex> {
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    len: u32,
    _marker: PhantomData<V>,
}

impl<V: Vertex> MeshBuffer<V> {
    /// Creates vertex and index buffers on `backend` from the given mesh data.
    ///
    /// # Errors
    ///
    /// - [`BufferError::Backend`]: returned when the graphics backend fails to
    ///   create the vertex buffer, wrapping the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError).
    /// - [`BufferError::Backend`]: returned when the graphics backend fails to
    ///   create the index buffer, wrapping the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError).
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        vertices: &[V],
        indices: &[u32],
    ) -> Result<MeshBuffer<V>, BufferError> {
        let vertex_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Vertex])
            .data(BufferContent::from_slice(vertices))
            .build(backend)?;
        let index_buffer = BufferBuilder::new()
            .usage(&[BufferUsage::Index])
            .data(BufferContent::from_slice(indices))
            .build(backend)?;

        Ok(MeshBuffer {
            vertex_buffer,
            index_buffer,
            len: indices.len() as u32,
            _marker: PhantomData,
        })
    }

    /// Records commands to bind this mesh's buffers and draw it once.
    pub fn record_draw_commands(&self, command_list: &mut CommandList) {
        command_list.cmd(Command::BindVertexBuffer(self.vertex_buffer.handle()));
        command_list.cmd(Command::BindIndexBuffer(self.index_buffer.handle()));
        command_list.cmd(Command::DrawIndexed(self.len, 1, 0, 0, 0));
    }

    /// Records commands to bind this mesh's buffers and draw it
    /// `instance_count` times.
    pub fn record_draw_commands_instanced(
        &self,
        command_list: &mut CommandList,
        instance_count: u32,
    ) {
        command_list.cmd(Command::BindVertexBuffer(self.vertex_buffer.handle()));
        command_list.cmd(Command::BindIndexBuffer(self.index_buffer.handle()));
        command_list.cmd(Command::DrawIndexed(self.len, instance_count, 0, 0, 0));
    }
}

/// Identifiable mesh data backed by a GPU [`MeshBuffer`].
pub struct MeshData<V: Vertex> {
    mesh_data_id: IdType,
    /// The GPU buffers and geometry counts used for drawing this mesh.
    pub buffer: MeshBuffer<V>,
}

create_counter! {ID_COUNTER}
impl<V: Vertex> MeshData<V> {
    /// Creates new mesh data with a freshly assigned identifier and GPU buffers.
    ///
    /// # Errors
    ///
    /// - [`BufferError::Backend`]: returned when [`MeshBuffer::new`] fails to
    ///   create the vertex buffer on `backend`, wrapping the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError).
    /// - [`BufferError::Backend`]: returned when [`MeshBuffer::new`] fails to
    ///   create the index buffer on `backend`, wrapping the underlying
    ///   [`BackendError`](crate::graphics::backend::BackendError).
    pub fn new(
        backend: &mut ActiveGraphicsBackend,
        vertices: &[V],
        indices: &[u32],
    ) -> Result<MeshData<V>, BufferError> {
        let buffer = MeshBuffer::new(backend, vertices, indices)?;
        Ok(MeshData { mesh_data_id: ID_COUNTER.next(), buffer })
    }

    /// Records commands to bind this mesh's buffers and draw it once.
    pub fn record_commands(&self, command_list: &mut CommandList) {
        self.buffer.record_draw_commands(command_list);
    }

    /// Records commands to bind this mesh's buffers and draw it
    /// `instance_count` times.
    pub fn record_commands_instanced(&self, command_list: &mut CommandList, instance_count: u32) {
        self.buffer.record_draw_commands_instanced(command_list, instance_count);
    }
}

impl<V: Vertex> Identifiable for MeshData<V> {
    fn id(&self) -> IdType { self.mesh_data_id }
}

// pub fn add_mesh_data(world: &World) -> Result<(), ParsecError> {
//     let mut backend = world.resources.get::<ActiveGraphicsBackend>().none_err()?;
//     let mut meshes_data = world.resources.get::<IdStore<MeshData<DefaultVertex>>>().none_err()?;
//     let mut meshes = world.resources.get::<IdStore<Mesh>>().none_err()?;
//
//     for mesh in meshes.iter_mut() {
//         if mesh.data_id.is_none() {
//             let mesh_data =
//                 MeshData::new(&mut backend, &mesh.vertices, &mesh.indices);
//             let data_id = meshes_data.push(mesh_data);
//             mesh.data_id = Some(data_id);
//         }
//     }
//     Ok(())
// }
