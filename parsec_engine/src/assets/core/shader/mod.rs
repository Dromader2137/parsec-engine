//! Shader type, source file handler and asset definitions.
//!
//! Defines the shader asset types, cooking and loading implementations, and
//! error types used when compiling shader source into SPIR-V and building
//! graphics shader modules.

use crate::{
    assets::{Asset, library::AssetLibrary},
    ecs::resources::Resources,
    graphics::{
        ActiveGraphicsBackend,
        shader_module::{
            ShaderError, ShaderModule, ShaderModuleBuilder, ShaderType, reinterpret_shader_code,
        },
    },
};

pub mod file_handler;

/// Raw shader source input provided to shader asset cooking.
#[derive(Debug)]
pub struct InputShader {
    /// Shader file extension identifying the shader stage, such as `"vert"` or `"frag"`.
    pub shader_extension: String,
    /// Source code of the shader.
    pub shader_code: String,
}

/// Cooked shader data containing the compiled SPIR-V code and shader stage.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct CookedShader {
    shader_type: ShaderType,
    spirv_compiled_code: Vec<u32>,
}

/// Loaded shader asset containing its stage type and compiled shader module.
#[derive(Debug)]
pub struct Shader {
    /// Shader stage type of the loaded module.
    pub shader_type: ShaderType,
    /// Compiled shader module.
    pub module: ShaderModule,
}

/// Errors that can occur while cooking a shader asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ShaderCookError {
    /// The shader extension is not a supported shader stage.
    #[error("invalid shader extension '{0}'")]
    InvalidShaderExtension(String),
    /// Compiling the shader source failed.
    #[error("failed to compile shader: {0}")]
    Compilation(shaderc::Error),
    /// Creating the shader compiler failed.
    #[error("failed to create compiler: {0}")]
    CompilerInitialization(shaderc::Error),
    /// Converting the compiled SPIR-V output failed.
    #[error(transparent)]
    Reinterpret(#[from] ShaderError),
}

/// Errors that can occur while loading a cooked shader asset.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ShaderLoadError {
    /// No active graphics backend was found in the resources.
    #[error("graphics backend not found in resources")]
    GraphicsBackendNotFound,
    /// Building the shader module failed.
    #[error(transparent)]
    Build(#[from] ShaderError),
}

impl Asset for Shader {
    type Input = InputShader;
    type Cooked = CookedShader;
    type CookError = ShaderCookError;
    type LoadError = ShaderLoadError;

    const ASSET_TYPE: &'static str = "shader";

    /// Compiles the shader source into cooked SPIR-V data.
    ///
    /// # Errors
    ///
    /// - [`ShaderCookError::CompilerInitialization`] if creating the
    ///   `shaderc::Compiler` fails with a `shaderc::Error`.
    /// - [`ShaderCookError::Compilation`] if `compile_into_spirv` fails with a
    ///   `shaderc::Error`.
    /// - [`ShaderCookError::InvalidShaderExtension`] if the extension is not
    ///   `"vert"` or `"frag"` when resolving the shader stage type.
    /// - [`ShaderCookError::Reinterpret`] if reinterpreting the compiled SPIR-V
    ///   output fails with a [`ShaderError`].
    ///
    /// # Panics
    ///
    /// Panics if `input_data.shader_extension` is not `"vert"` or `"frag"`,
    /// as the match selecting the shader kind panics on an invalid extension.
    fn cook(input_data: Self::Input) -> Result<Self::Cooked, Self::CookError> {
        let compiler = shaderc::Compiler::new().map_err(ShaderCookError::CompilerInitialization)?;
        let spv = compiler
            .compile_into_spirv(
                &input_data.shader_code,
                match input_data.shader_extension.as_str() {
                    "vert" => shaderc::ShaderKind::DefaultVertex,
                    "frag" => shaderc::ShaderKind::DefaultFragment,
                    _ => panic!("invalid shader extension"),
                },
                "ast",
                "main",
                None,
            )
            .map_err(ShaderCookError::Compilation)?;
        let shader_type = match input_data.shader_extension.as_str() {
            "vert" => Ok(ShaderType::Vertex),
            "frag" => Ok(ShaderType::Fragment),
            val => Err(ShaderCookError::InvalidShaderExtension(val.to_string())),
        }?;
        let code = reinterpret_shader_code(spv.as_binary_u8())?;
        Ok(CookedShader { shader_type, spirv_compiled_code: code })
    }

    /// Loads a cooked shader into a shader asset.
    ///
    /// # Errors
    ///
    /// - [`ShaderLoadError::GraphicsBackendNotFound`] if no
    ///   [`ActiveGraphicsBackend`] is available in the resources.
    /// - [`ShaderLoadError::Build`] if building the shader module fails with a
    ///   [`ShaderError`].
    fn load(
        cooked: Self::Cooked,
        _assets: &mut AssetLibrary,
        resources: &mut Resources,
    ) -> Result<Self, Self::LoadError> {
        let mut backend = resources
            .get_mut::<ActiveGraphicsBackend>()
            .ok_or(ShaderLoadError::GraphicsBackendNotFound)?;
        let shader_module = ShaderModuleBuilder::default()
            .shader_type(cooked.shader_type)
            .code(&cooked.spirv_compiled_code)
            .build(&mut backend)?;
        Ok(Shader { shader_type: cooked.shader_type, module: shader_module })
    }
}
