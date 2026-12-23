//! Module responsible for graphics.
//!
//! # Vulkan API abstraction layers:
//!
//! ## Bindings layer
//!
//! This layer is entirely provided by the [`ash`] crate.
//!
//! ## Wrapper layer
//!
//! Wrapper around the raw vulkan bindings provided by [`ash`] that provides error handling and
//! custom enums.
//!
//! ## Backend layer
//!
//! Graphics back-end trait that lets higher level abstractions use different graphics APIs.
//!
//! ## Renderer layer
//!
//! Renderer that automatically manages images, buffers, etc.
//!
//! Layers can only use types and functions provided by the layer directly below it

use std::{
    ops::{Deref, DerefMut},
    ptr::NonNull,
    thread::{self, ThreadId},
};

use crate::graphics::{
    backend::{BackendError, GraphicsBackend},
    window::Window,
};

pub mod backend;
pub mod buffer;
pub mod command_list;
pub mod framebuffer;
pub mod gpu_cpu_fence;
pub mod gpu_semaphore;
pub mod image;
pub mod pipeline;
pub mod renderpass;
pub mod sampler;
pub mod shader_module;
pub mod window;

/// Wrapper around the currently active graphics backend.
pub struct ActiveGraphicsBackend(Box<dyn GraphicsBackend>);

impl Deref for ActiveGraphicsBackend {
    type Target = Box<dyn GraphicsBackend>;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl DerefMut for ActiveGraphicsBackend {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 }
}

impl ActiveGraphicsBackend {
    /// Initializes the graphics backend of type `T` for `window`.
    ///
    /// # Errors
    ///
    /// Returns a [`BackendError`] if the backend fails to initialize.
    pub fn with_backend<T: GraphicsBackend>(window: &Window) -> Result<Self, BackendError> {
        let backend = T::init(window)?;
        Ok(Self(Box::new(backend)))
    }
}

/// Main-thread-restricted handle to the currently active event loop.
pub struct ActiveEventLoop {
    raw_active_event_loop: NonNull<winit::event_loop::ActiveEventLoop>,
    thread_id: ThreadId,
}

unsafe impl Send for ActiveEventLoop {}
unsafe impl Sync for ActiveEventLoop {}

/// Error returned when the active event loop is accessed from a non-main thread.
#[derive(Debug, thiserror::Error)]
#[error("Event loop can only be accessed from the main thread")]
pub struct EventLoopAccessError;

impl ActiveEventLoop {
    /// Creates a new [`ActiveEventLoop`] from a raw winit active event loop.
    ///
    /// The handle records the current thread as its owning thread. The raw event loop must
    /// outlive the returned handle.
    pub fn new(raw_active_event_loop: &winit::event_loop::ActiveEventLoop) -> Self {
        ActiveEventLoop {
            raw_active_event_loop: NonNull::from_ref(raw_active_event_loop),
            thread_id: thread::current().id(),
        }
    }

    /// Returns a reference to the raw winit active event loop.
    ///
    /// # Errors
    ///
    /// Returns [`EventLoopAccessError`] if called from a thread other than the one that created
    /// this handle.
    pub fn raw_active_event_loop(
        &self,
    ) -> Result<&winit::event_loop::ActiveEventLoop, EventLoopAccessError> {
        if self.thread_id != thread::current().id() {
            return Err(EventLoopAccessError);
        }
        Ok(unsafe { self.raw_active_event_loop.as_ref() })
    }
}
