//! Module responsible for the graphics system bundle.

use std::marker::PhantomData;

use crate::{
    ctx::Ctx,
    ecs::system::{SystemBundle, SystemTrigger, Systems},
    error::{NoneToErr, SystemError},
    graphics::{ActiveEventLoop, ActiveGraphicsBackend, backend::GraphicsBackend, window::Window},
    renderer::{
        ResizeFlag,
        camera_data::{add_camera_data, update_camera_data},
        clear_queue, destroy_renderer, enqueue_mesh_draw, init_renderer,
        light_data::update_light_data,
        render,
        transform_data::{add_transform_data, update_transform_data},
    },
};

/// System bundle that registers graphics and rendering systems for the backend type `B`.
pub struct GraphicsBundle<B: GraphicsBackend> {
    _marker: PhantomData<B>,
}

impl<B: GraphicsBackend> Default for GraphicsBundle<B> {
    fn default() -> Self { Self { _marker: PhantomData } }
}

impl<B: GraphicsBackend> SystemBundle for GraphicsBundle<B> {
    fn insert(self, systems: &mut Systems) {
        systems.add(SystemTrigger::LateStart, init_window);
        systems.add(SystemTrigger::LateStart, |ctx: Ctx| -> Result<(), SystemError> {
            let backend = {
                let window = ctx.resources.get::<Window>().to_err()?;
                ActiveGraphicsBackend::with_backend::<B>(&window)?
            };
            ctx.resources.add(backend);
            ctx.resources.add_dependency::<ActiveGraphicsBackend, Window>()?;
            Ok(())
        });
        systems.add(SystemTrigger::LateStart, init_renderer);
        systems.add(SystemTrigger::Render, add_camera_data);
        systems.add(SystemTrigger::Render, update_camera_data);
        systems.add(SystemTrigger::Render, add_transform_data);
        systems.add(SystemTrigger::Render, update_transform_data);
        systems.add(SystemTrigger::Render, update_light_data);
        systems.add(SystemTrigger::Render, enqueue_mesh_draw);
        systems.add(SystemTrigger::Render, render);
        systems.add(SystemTrigger::Render, clear_queue);
        systems.add(SystemTrigger::LateUpdate, request_redraw);
        systems.add(SystemTrigger::End, destroy_renderer);
        systems.add(SystemTrigger::WindowResized, mark_resize);
    }
}

fn mark_resize(ctx: Ctx) -> Result<(), SystemError> {
    let mut resize_flag = ctx.resources.get_add(ResizeFlag(false));
    resize_flag.0 = true;
    Ok(())
}

fn request_redraw(ctx: Ctx) -> Result<(), SystemError> {
    ctx.resources.get_mut::<Window>().to_err()?.request_redraw();
    Ok(())
}

fn init_window(ctx: Ctx) -> Result<(), SystemError> {
    let window = {
        let event_loop = ctx.resources.get::<ActiveEventLoop>().to_err()?;
        let event_loop = event_loop.raw_active_event_loop()?;
        Window::new(event_loop, "Oxide Engine test")?
    };
    ctx.resources.add(window);
    Ok(())
}
