//! Module responsible for timing.

use std::time::{SystemTime, SystemTimeError};

use crate::{
    ctx::Ctx,
    ecs::system::{SystemBundle, SystemTrigger, Systems},
    error::SystemError,
};

/// Errors that can occur during time operations.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum TimeError {
    /// The time resource could not be found.
    #[error("time resource not found")]
    TimeNotFound,
    /// A system time operation failed.
    #[error(transparent)]
    SystemTime(#[from] SystemTimeError),
}

/// Stores timing information like delta_time and current_time.
pub struct Time {
    start_time: SystemTime,
    previous_time: SystemTime,
    current_time: SystemTime,
    delta_time: f32,
}

impl Time {
    fn new() -> Time {
        let start_time = SystemTime::now();
        Time { start_time, previous_time: start_time, current_time: start_time, delta_time: 0.0 }
    }

    fn update_time(&mut self) -> Result<(), TimeError> {
        self.previous_time = self.current_time;
        self.current_time = SystemTime::now();
        self.delta_time = (self.current_time.duration_since(self.previous_time)?.as_nanos() as f64
            / 1000000000.0) as f32;
        Ok(())
    }

    /// Gets frame duration in seconds.
    pub fn delta_time(&self) -> f32 { self.delta_time }

    /// Gets application start time.
    pub fn start_time(&self) -> SystemTime { self.start_time }

    /// Gets current frame time. May differ slightly from [`SystemTime::now()`].
    pub fn current_time(&self) -> SystemTime { self.current_time }

    /// Gets the time elapsed since application start, in seconds.
    ///
    /// # Errors
    ///
    /// Returns a [`SystemTimeError`] if the current time precedes the start time.
    pub fn elapsed_time(&self) -> Result<f64, SystemTimeError> {
        self.current_time.duration_since(self.start_time).map(|x| x.as_millis() as f64 / 1000.0)
    }
}

fn time_init(ctx: Ctx) { ctx.resources.add(Time::new()); }

fn time_update(ctx: Ctx) -> Result<(), SystemError> {
    ctx.resources.get_mut::<Time>().ok_or(TimeError::TimeNotFound)?.update_time()?;
    Ok(())
}

/// Bundle containing systems responsible for time calculations.
#[derive(Default)]
pub struct TimeBundle;
impl SystemBundle for TimeBundle {
    fn insert(self, systems: &mut Systems) {
        systems.add(SystemTrigger::Start, time_init);
        systems.add(SystemTrigger::EarlyUpdate, time_update);
    }
}
