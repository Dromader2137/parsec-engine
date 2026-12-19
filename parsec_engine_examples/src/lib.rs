use parsec_engine::{
    app::App,
    assets::core::{
        material::{Material, ron::MaterialRonFileHandler},
        mesh::{Mesh, obj::ObjFileHandler},
        shader::file_handler::{FragmentShaderFileHandler, VertexShaderFileHandler},
        texture::png::PngFileHandler,
    },
    ctx::Ctx,
    ecs::{
        system::SystemTrigger,
        world::{component::Component, fetch::Mut},
    },
    error::{NoneToErr, SystemError},
    graphics::window::Window,
    input::{Input, InputBundle},
    math::{quat::Quat, vec::Vec3f},
    renderer::{
        components::{
            camera::Camera, light::Light, mesh_renderer::MeshRenderer, transform::Transform,
        },
        graphics_bundle::GraphicsBundle,
    },
    time::{Time, TimeBundle},
};
use parsec_engine_vulkan::VulkanBackend;

fn game_startup(ctx: Ctx) -> Result<(), SystemError> {
    let mesh_handle = ctx.assets.load::<Mesh>("Cube@test.obj#mesh", ctx.resources)?;
    let material_handle =
        ctx.assets.load::<Material>("@lit.material.ron#material", ctx.resources)?;

    ctx.world.spawn((
        Camera::new(40.0_f32.to_radians(), 0.1, 100.0),
        Transform::new(Vec3f::BACK, Vec3f::ZERO, Quat::IDENTITY),
        CameraController { yaw: 0.0, target_yaw: 0.0, pitch: 0.0, target_pitch: 0.0, fov: 40.0 },
    ))?;
    ctx.world.spawn((
        Transform::new(Vec3f::ZERO, Vec3f::ONE, Quat::IDENTITY),
        MeshRenderer::new(mesh_handle, material_handle),
    ))?;
    ctx.world.spawn((
        Transform::new(Vec3f::ONE * 5.0, Vec3f::ONE * 0.3, Quat::IDENTITY),
        MeshRenderer::new(mesh_handle, material_handle),
    ))?;
    ctx.world.spawn((
        Transform::new(Vec3f::ONE * 20.0, Vec3f::ONE, Quat::IDENTITY),
        Light::new(
            Vec3f::new(-1.0, -1.0, -1.0).normalize(),
            Vec3f::new(-1.0, 1.0, -1.0).normalize(),
            Vec3f::ONE * 0.9,
        ),
    ))?;

    Ok(())
}

#[derive(Debug, Component)]
struct CameraController {
    yaw: f32,
    target_yaw: f32,
    pitch: f32,
    target_pitch: f32,
    fov: f32,
}

fn camera_controller(ctx: Ctx) -> Result<(), SystemError> {
    let mut cameras = ctx.world.query::<(Mut<Transform>, Mut<Camera>, Mut<CameraController>)>()?;
    let mut window = ctx.resources.get_mut::<Window>().to_err()?;
    let input = ctx.resources.get::<Input>().to_err()?;
    let time = ctx.resources.get::<Time>().to_err()?;

    for (_, (transform, camera, camera_controller)) in cameras.iter() {
        let delta = input.mouse.positon_delta();
        camera_controller.target_yaw += -delta.x / window.width() as f32 * 10.0;
        camera_controller.target_pitch += delta.y / window.width() as f32 * 10.0;
        camera_controller.target_pitch = camera_controller.target_pitch.clamp(-1.57, 1.57);
        camera_controller.pitch =
            camera_controller.target_pitch * 0.3 + camera_controller.pitch * 0.7;
        camera_controller.yaw = camera_controller.target_yaw * 0.3 + camera_controller.yaw * 0.7;
        transform.rotation =
            Quat::from_euler(Vec3f::new(camera_controller.pitch, camera_controller.yaw, 0.0));
        camera_controller.fov -= input.mouse.wheel_delta().y;
        camera_controller.fov = camera_controller.fov.clamp(30.0, 60.0);
        camera.vertical_fov = camera_controller.fov.to_radians();
        let rotation = Quat::from_euler(Vec3f::new(0.0, camera_controller.yaw, 0.0));
        let movement_speed = 5.0;
        if input.keys.is_down("r") {
            transform.position += Vec3f::FORWARD * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_down("h") {
            transform.position += Vec3f::BACK * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_down("s") {
            transform.position += Vec3f::LEFT * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_down("t") {
            transform.position += Vec3f::RIGHT * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_down("a") {
            transform.position += Vec3f::UP * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_down("z") {
            transform.position += Vec3f::DOWN * rotation * time.delta_time() * movement_speed;
        }
        if input.keys.is_pressed("c") {
            window.toggle_cursor_lock()?;
            window.toggle_cursor_visibility();
        }
    }
    Ok(())
}

pub fn prepare_app() -> Result<App, SystemError> {
    let mut app = App::new();
    app.assets.add_source_file_handler::<VertexShaderFileHandler>();
    app.assets.add_source_file_handler::<FragmentShaderFileHandler>();
    app.assets.add_source_file_handler::<ObjFileHandler>();
    app.assets.add_source_file_handler::<PngFileHandler>();
    app.assets.add_source_file_handler::<MaterialRonFileHandler>();
    // app.assets.add_asset("main@shaders/simple.vert#shader")?;
    // app.assets.add_asset("main@shaders/flat.frag#shader")?;
    // app.assets.add_asset("main@shaders/multilight.frag#shader")?;
    app.assets.add_asset("Cube@test.obj#mesh")?;
    // app.assets.add_asset("@test.png#texture")?;
    app.assets.add_asset("@lit.material.ron#material")?;
    app.systems.add_bundle(GraphicsBundle::<VulkanBackend>::default());
    app.systems.add_bundle(InputBundle);
    app.systems.add_bundle(TimeBundle);
    app.systems.add(SystemTrigger::LateStart, game_startup);
    app.systems.add(SystemTrigger::Update, camera_controller);
    Ok(app)
}
