//! Module responsible for defining buffers.

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// An opaque handle identifying a GPU buffer in the active graphics backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BufferHandle {
    id: u32,
}

impl BufferHandle {
    /// Creates a new buffer handle from a backend-assigned identifier.
    /// 
    /// Should only be created by a graphics backend.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the backend-assigned identifier for this buffer.
    pub fn id(&self) -> u32 { self.id }
}

/// Describes how a GPU buffer is intended to be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BufferUsage {
    /// Buffer contents are used as uniform data.
    Uniform,
    /// Buffer contents are used as vertex data.
    Vertex,
    /// Buffer contents are used as index data.
    Index,
    /// Buffer contents are used as storage data.
    Storage,
    /// Buffer can be used as a source for transfer operations.
    TransferSrc,
    /// Buffer can be used as a destination for transfer operations.
    TransferDst,
}

/// A GPU buffer together with the usage flags it was created with.
#[derive(Debug)]
pub struct Buffer {
    handle: BufferHandle,
    usage: Vec<BufferUsage>,
}

impl Buffer {
    fn new(handle: BufferHandle, usage: Vec<BufferUsage>) -> Buffer { Buffer { handle, usage } }

    /// Returns the handle for this buffer.
    pub fn handle(&self) -> BufferHandle { self.handle }

    /// Returns the backend-assigned identifier for this buffer.
    pub fn id(&self) -> u32 { self.handle.id }

    /// Returns the usage flags this buffer was created with.
    pub fn usage(&self) -> &[BufferUsage] { &self.usage }

    /// Destroys this buffer on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`BufferError::Backend`] if the backend fails to delete the buffer.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), BufferError> {
        Ok(backend.delete_buffer(self)?)
    }
}

/// A view over CPU buffer data together with its element alignment and length.
pub struct BufferContent<'a> {
    /// The raw bytes to upload to the GPU buffer.
    pub data: &'a [u8],
    /// The required alignment of the buffer data in bytes.
    pub align: usize,
    /// The number of elements in the buffer data.
    pub len: usize,
}

impl<'a> BufferContent<'a> {
    /// Creates a byte-oriented buffer view from a contiguous slice of copyable elements.
    ///
    /// # Safety
    ///
    /// The computed byte length and element count must fit in `usize`, and `T`'s alignment must satisfy
    /// the backend's buffer alignment contract.
    ///
    /// # Panics
    ///
    /// Panics in debug builds if the computed byte length overflows `usize`.
    pub fn from_slice<T: Copy>(data: &'a [T]) -> Self {
        let ptr = data.as_ptr();
        let len = size_of::<T>().next_multiple_of(align_of::<T>()) * data.len();
        let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, len) };
        BufferContent {
            data: bytes,
            align: std::mem::align_of::<T>(),
            len: data.len(),
        }
    }
}

/// Builder for creating a [`Buffer`] on a graphics backend.
pub struct BufferBuilder<'a> {
    data: Option<BufferContent<'a>>,
    usage: &'a [BufferUsage],
}

impl<'a> Default for BufferBuilder<'a> {
    fn default() -> Self { Self::new() }
}

impl<'a> BufferBuilder<'a> {
    /// Creates an empty builder with no data and no usage flags.
    pub fn new() -> Self { Self { data: None, usage: &[] } }

    /// Sets the content to upload into the buffer.
    pub fn data(mut self, data: BufferContent<'a>) -> Self {
        self.data = Some(data);
        self
    }

    /// Sets the usage flags for the buffer.
    pub fn usage(mut self, usage: &'a [BufferUsage]) -> Self {
        self.usage = usage;
        self
    }

    /// Builds and creates the buffer on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`BufferError::NoBufferData`] if no data was provided.
    /// - [`BufferError::Backend`] if the backend fails to create the buffer.
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<Buffer, BufferError> {
        let data = self.data.ok_or(BufferError::NoBufferData)?;
        let handle = backend.create_buffer(data, self.usage)?;
        Ok(Buffer::new(handle, self.usage.to_vec()))
    }
}

/// Errors that can occur when creating or destroying a buffer.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BufferError {
    /// An error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// No buffer data was provided to the builder.
    #[error("no buffer data provided")]
    NoBufferData,
}
