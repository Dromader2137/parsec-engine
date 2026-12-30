use crate::{
    ctx::Ctx,
    ecs::{
        system::{SystemBundle, SystemTrigger, Systems},
        world::{component::Component, query::Mut},
    },
    error::{NoneToErr, SystemError},
    math::vec::Vec3d,
    renderer::components::transform::Transform,
    time::Time,
};

#[derive(Debug, Component)]
pub struct Velocity(pub Vec3d);

#[derive(Debug, Component)]
pub struct Acceleration(pub Vec3d);

#[derive(Debug, Component)]
pub struct Mass(pub f64);

#[derive(Debug, Component)]
pub struct GravityBody {
    pub attractor: bool,
    pub particle: bool,
}

impl GravityBody {
    pub fn new(attractor: bool, particle: bool) -> Self { Self { attractor, particle } }
}

fn integrate_acceleration(ctx: Ctx) -> Result<(), SystemError> {
    let mut physics_objects = ctx.world.query::<(Mut<Velocity>, Mut<Acceleration>, Mass)>()?;
    let time = ctx.resources.get::<Time>().to_err()?;
    for (_, (Velocity(v), Acceleration(a), Mass(m))) in physics_objects.iter() {
        *v += *a * time.delta_time() as f64 / *m;
        *a = Vec3d::ZERO;
    }
    Ok(())
}

fn integrate_velocity(ctx: Ctx) -> Result<(), SystemError> {
    let mut physics_objects = ctx.world.query::<(Velocity, Mut<Transform>)>()?;
    let time = ctx.resources.get::<Time>().to_err()?;
    for (_, (Velocity(v), t)) in physics_objects.iter() {
        t.position += *v * time.delta_time() as f64;
    }
    Ok(())
}

fn simulate_nbody_gravity(ctx: Ctx) -> Result<(), SystemError> {
    let mut physics_objects = ctx.world.query::<(Transform, Mut<Acceleration>, GravityBody)>()?;
    let mut physics_objects_2 = ctx.world.query::<(Transform, Mass, GravityBody)>()?;
    for (e1, (t1, Acceleration(a), gb1)) in physics_objects.iter() {
        if !gb1.particle {
            continue;
        }
        for (e2, (t2, Mass(m2), gb2)) in physics_objects_2.iter() {
            if e1 == e2 || !gb2.attractor {
                continue;
            }
            *a += (t2.position - t1.position).normalize() * *m2
                / (t2.position - t1.position).length_sqr();
        }
    }
    Ok(())
}

pub struct PhysicsBundle;
impl SystemBundle for PhysicsBundle {
    fn insert(self, systems: &mut Systems) {
        systems.add(SystemTrigger::LateUpdate, simulate_nbody_gravity);
        systems.add(SystemTrigger::LateUpdate, integrate_acceleration);
        systems.add(SystemTrigger::LateUpdate, integrate_velocity);
    }
}
