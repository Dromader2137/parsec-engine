//! Module responsible for loading and creating shader modules.

use std::{
    fs::File,
    io::{Read, Seek},
};

use crate::graphics::{ActiveGraphicsBackend, backend::BackendError};

/// An opaque handle for a shader module.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderHandle {
    id: u32,
}

impl ShaderHandle {
    /// Creates a shader handle with a backend-assigned identifier.
    pub fn new(id: u32) -> Self { Self { id } }

    /// Returns the backend-assigned identifier of this handle.
    pub fn id(&self) -> u32 { self.id }
}

/// A shader module with properties.
#[derive(Debug)]
pub struct ShaderModule {
    handle: ShaderHandle,
    shader_type: ShaderType,
}

impl ShaderModule {
    fn new(handle: ShaderHandle, shader_type: ShaderType) -> Self { Self { handle, shader_type } }

    /// Returns the handle identifying this shader module.
    pub fn handle(&self) -> ShaderHandle { self.handle }

    /// Returns the underlying identifier of this shader module.
    pub fn id(&self) -> u32 { self.handle.id }

    /// Returns the shader stage type of this module.
    pub fn shader_type(&self) -> ShaderType { self.shader_type }

    /// Destroys this shader module on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`ShaderError::Backend`] if the backend fails to delete the shader module.
    pub fn destroy(self, backend: &mut ActiveGraphicsBackend) -> Result<(), ShaderError> {
        Ok(backend.delete_shader(self)?)
    }
}

/// A builder for creating [`ShaderModule`] instances with a chosen shader type and code.
pub struct ShaderModuleBuilder<'a> {
    code: Option<&'a [u32]>,
    shader_type: ShaderType,
}

impl<'a> Default for ShaderModuleBuilder<'a> {
    fn default() -> Self { Self::new() }
}

impl<'a> ShaderModuleBuilder<'a> {
    /// Creates a new builder with no shader code and a default [`ShaderType::Vertex`] type.
    pub fn new() -> Self { Self { code: None, shader_type: ShaderType::Vertex } }

    /// Sets the compiled shader code (SPIR-V words) for the module.
    pub fn code(mut self, code: &'a [u32]) -> Self {
        self.code = Some(code);
        self
    }

    /// Sets the shader stage type for the module.
    pub fn shader_type(mut self, shader_type: ShaderType) -> Self {
        self.shader_type = shader_type;
        self
    }

    /// Builds the shader module on the given graphics backend.
    ///
    /// # Errors
    ///
    /// - [`ShaderError::MissingCode`] if no shader code was provided.
    /// - [`ShaderError::Backend`] if the backend fails to create the shader module.
    pub fn build(self, backend: &mut ActiveGraphicsBackend) -> Result<ShaderModule, ShaderError> {
        let code = self.code.ok_or(ShaderError::MissingCode)?;
        let handle = backend.create_shader(code, self.shader_type)?;
        Ok(ShaderModule::new(handle, self.shader_type))
    }
}

/// Error that can occur when loading or creating a shader module.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ShaderError {
    /// Error reported by the graphics backend.
    #[error(transparent)]
    Backend(#[from] BackendError),
    /// The shader module builder was not given any shader code.
    #[error("shader code not provided")]
    MissingCode,
    /// An I/O error occurred while reading a shader file.
    #[error("shader file parsing error")]
    ShaderFileError(#[from] std::io::Error),
    /// Spirv code not alligned to a multiple of 4 bytes.
    #[error("shader code not aligned to 4 bytes")]
    MisalignedCode,
}

/// The pipeline stage a shader module is intended to run in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ShaderType {
    /// A vertex shader.
    Vertex,
    /// A fragment shader.
    Fragment,
}

/// Reads a SPIR-V shader binary from `path` into a vector of 32-bit words.
///
/// Trailing bytes that do not form a complete 4-byte word are ignored, and byte-swapped
/// SPIR-V words are corrected to native endianness.
///
/// # Errors
///
/// - [`ShaderError::ShaderFileError`] if the file cannot be opened, sought, or read.
pub fn read_shader_code(path: &str) -> Result<Vec<u32>, ShaderError> {
    let mut file = match File::open(path) {
        Ok(val) => val,
        Err(err) => return Err(ShaderError::ShaderFileError(err)),
    };

    let size = file.seek(std::io::SeekFrom::End(0))?;
    file.rewind()?;
    let words = size / 4;
    let mut result = vec![0u32; words as usize];
    file.read_exact(unsafe {
        std::slice::from_raw_parts_mut(result.as_mut_ptr().cast::<u8>(), words as usize * 4)
    })?;
    const MAGIC_NUMBER: u32 = 0x0723_0203;
    if !result.is_empty() && result[0] == MAGIC_NUMBER.swap_bytes() {
        for word in &mut result {
            *word = word.swap_bytes();
        }
    }
    Ok(result)
}

/// Reinterprets a byte slice as SPIR-V 32-bit words.
///
/// Trailing bytes beyond a multiple of 4 are ignored, and byte-swapped SPIR-V words are
/// corrected to native endianness. The slice must be 4-byte aligned.
pub fn reinterpret_shader_code(bytes: &[u8]) -> Result<Vec<u32>, ShaderError> {
    let alignment = align_of_val(bytes);
    if alignment % 4 != 0 {
        return Err(ShaderError::MisalignedCode);
    }
    let size = bytes.len();
    let words = size / 4;
    let mut result =
        unsafe { std::slice::from_raw_parts(bytes.as_ptr().cast::<u32>(), words) }.to_vec();
    const MAGIC_NUMBER: u32 = 0x0723_0203;
    if !result.is_empty() && result[0] == MAGIC_NUMBER.swap_bytes() {
        for word in result.iter_mut() {
            *word = word.swap_bytes();
        }
    }
    Ok(result)
}
