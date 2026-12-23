//! Vulkan shader module wrapper.
//!
//! Provides [`VulkanShaderModule`] for creating, identifying, and destroying
//! Vulkan shader modules backed by SPIR-V code.

use parsec_engine::graphics::shader_module::ShaderType;

use crate::{create_counter, device::VulkanDevice};

/// A Vulkan shader module containing SPIR-V bytecode.
#[derive(Debug)]
pub struct VulkanShaderModule {
    id: u32,
    shader_type: ShaderType,
    raw_shader_module: ash::vk::ShaderModule,
}

/// Errors that can occur when creating or loading a shader module.
#[derive(Debug, thiserror::Error)]
pub enum VulkanShaderError {
    /// Shader module creation failed with the underlying Vulkan result.
    #[error("Failed to create a shader: {0}")]
    CreationError(ash::vk::Result),
    /// Reading the SPIR-V shader file failed.
    #[error("Failed to read a SpirV shader file: {0}")]
    ShaderFileError(std::io::Error),
}

create_counter! {ID_COUNTER}
impl VulkanShaderModule {
    /// Creates a new Vulkan shader module from SPIR-V code.
    ///
    /// # Errors
    ///
    /// Returns [`VulkanShaderError::CreationError`] if the Vulkan device rejects
    /// shader module creation (for example, due to invalid SPIR-V code or an
    /// out-of-memory condition). [`VulkanShaderError::ShaderFileError`] is not
    /// returned by this function.
    pub fn new(
        device: &VulkanDevice,
        code: &[u32],
        shader_type: ShaderType,
    ) -> Result<VulkanShaderModule, VulkanShaderError> {
        let create_info = ash::vk::ShaderModuleCreateInfo::default().code(code);

        let shader_module =
            match unsafe { device.raw_device().create_shader_module(&create_info, None) } {
                Ok(val) => val,
                Err(err) => return Err(VulkanShaderError::CreationError(err)),
            };

        Ok(VulkanShaderModule {
            id: ID_COUNTER.next(),
            raw_shader_module: shader_module,
            shader_type,
        })
    }

    /// Consumes the shader module and destroys its underlying Vulkan object.
    pub fn destroy(self, device: &VulkanDevice) {
        unsafe { device.raw_device().destroy_shader_module(self.raw_shader_module, None) }
    }

    /// Returns a reference to the underlying Vulkan shader module handle.
    pub fn raw_handle(&self) -> &ash::vk::ShaderModule { &self.raw_shader_module }

    /// Returns the unique identifier assigned to this shader module.
    pub fn id(&self) -> u32 { self.id }

    /// Returns the shader stage type of this shader module.
    pub fn shader_type(&self) -> ShaderType { self.shader_type }
}
