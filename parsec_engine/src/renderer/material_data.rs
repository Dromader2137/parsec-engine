//! Material rendering data: GPU pipeline bases and per-material resource bindings.

use crate::{
    create_counter,
    graphics::{
        ActiveGraphicsBackend,
        command_list::{Command, CommandList},
        pipeline::{
            Pipeline, PipelineBuilder, PipelineError, PipelineOptions,
            PipelineResourceBindingLayout, PipelineResourceHandle, PipelineResourceLayout,
            PipelineResourceLayoutBuilder,
        },
        renderpass::RenderpassHandle,
        shader_module::ShaderHandle,
    },
    renderer::{
        RendererError, camera_data::CameraData, light_data::RendererLights,
        shadow::RendererShadows, transform_data::TransformData,
    },
    utils::{IdType, identifiable::Identifiable},
};

pub(crate) struct MaterialBase {
    material_base_id: IdType,
    pipeline: Pipeline,
    resource_layouts: Vec<PipelineResourceLayout>,
}

create_counter! {ID_COUNTER}
impl MaterialBase {
    pub(crate) fn new(
        backend: &mut ActiveGraphicsBackend,
        vertex_shader: ShaderHandle,
        fragment_shader: ShaderHandle,
        renderpass: RenderpassHandle,
        binding_layouts: Vec<Vec<PipelineResourceBindingLayout>>,
        pipeline_options: PipelineOptions,
    ) -> Result<MaterialBase, RendererError> {
        let resource_layouts = binding_layouts
            .iter()
            .map(|binding_layout| {
                PipelineResourceLayoutBuilder::new().bindings(binding_layout).build(backend)
            })
            .collect::<Result<Vec<PipelineResourceLayout>, _>>()?;

        let layout_handles: Vec<_> = resource_layouts.iter().map(|l| l.handle()).collect();
        let pipeline = PipelineBuilder::new()
            .renderpass(renderpass)
            .vertex_shader(vertex_shader)
            .fragment_shader(fragment_shader)
            .resource_layouts(&layout_handles)
            .cull_mode(pipeline_options.culling_mode)
            .build(backend)?;

        Ok(MaterialBase { material_base_id: ID_COUNTER.next(), pipeline, resource_layouts })
    }

    pub(crate) fn id(&self) -> u32 { self.material_base_id }

    pub(crate) fn destroy(
        mut self,
        backend: &mut ActiveGraphicsBackend,
    ) -> Result<(), PipelineError> {
        self.pipeline.destroy(backend)?;
        for layout in self.resource_layouts.drain(0..self.resource_layouts.len()) {
            layout.destroy(backend)?;
        }
        Ok(())
    }
}

impl Identifiable for MaterialBase {
    fn id(&self) -> IdType { self.id() }
}

pub(crate) enum MaterialPipelineBinding {
    Model,
    View,
    Projection,
    ShadowMap,
    Light,
    Generic(PipelineResourceHandle),
}

pub(crate) struct MaterialData {
    material_id: IdType,
    material_base_id: IdType,
    resources: Vec<MaterialPipelineBinding>,
}

create_counter! {ID_COUNTER_MAT}
impl MaterialData {
    pub(crate) fn new(
        material_base: &MaterialBase,
        material_resrouces: Vec<MaterialPipelineBinding>,
    ) -> MaterialData {
        MaterialData {
            material_id: ID_COUNTER_MAT.next(),
            material_base_id: material_base.id(),
            resources: material_resrouces,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn bind(
        &self,
        command_list: &mut CommandList,
        material_base: &MaterialBase,
        camera: &CameraData,
        camera_transform: &TransformData,
        transform: &TransformData,
        lights: &RendererLights,
        shadows: &RendererShadows,
    ) {
        command_list.cmd(Command::BindGraphicsPipeline(material_base.pipeline.handle()));
        for (set_index, binding) in self.resources.iter().enumerate() {
            let pipeline_binding = match binding {
                MaterialPipelineBinding::View => camera_transform.look_at_resource.handle(),
                MaterialPipelineBinding::Projection => camera.projection_resource.handle(),
                MaterialPipelineBinding::Model => transform.model_resource.handle(),
                MaterialPipelineBinding::Light => lights.resource.handle(),
                MaterialPipelineBinding::ShadowMap => shadows.texture_resource.handle(),
                MaterialPipelineBinding::Generic(bind) => *bind,
            };
            command_list.cmd(Command::BindPipelineBinding(pipeline_binding, set_index as u32));
        }
    }

    pub(crate) fn material_base_id(&self) -> u32 { self.material_base_id }
}

impl Identifiable for MaterialData {
    fn id(&self) -> IdType { self.material_id }
}
