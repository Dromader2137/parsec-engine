//! Module responsible for handling windows.

use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};

use crate::{
    create_counter,
    math::{uvec::Vec2u, vec::Vec2f},
};

/// An application window and the state of its cursor and input focus.
#[derive(Debug)]
pub struct Window {
    id: u32,
    window: winit::window::Window,
    cursor_mode: winit::window::CursorGrabMode,
    cursor_visibility: bool,
}

/// Errors that can occur when creating or manipulating a [`Window`].
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WindowError {
    /// The window could not be created.
    #[error("Failed to create window: {0}")]
    CreationError(winit::error::OsError),
    /// The cursor position could not be set.
    #[error("Failed to set cursor position: {0}")]
    SetCursorPositionError(winit::error::ExternalError),
    /// The cursor grab mode could not be set.
    #[error("Failed to set cursor grab mode: {0}")]
    SetCursorModeError(winit::error::ExternalError),
    /// The cursor visibility could not be set.
    #[error("Failed to set cursor visibility: {0}")]
    SetCursorVisibilityError(winit::error::ExternalError),
}

create_counter! {ID_COUNTER}
impl Window {
    /// Creates a new visible, non-transparent window with the given title.
    ///
    /// # Errors
    ///
    /// Returns [`WindowError::CreationError`] if the event loop's window
    /// backend fails to create the window.
    pub fn new(
        event_loop: &winit::event_loop::ActiveEventLoop,
        name: &str,
    ) -> Result<Window, WindowError> {
        let attributes = winit::window::Window::default_attributes()
            .with_transparent(false)
            .with_visible(true)
            .with_title(name);

        let window = match event_loop.create_window(attributes) {
            Ok(val) => val,
            Err(err) => {
                return Err(WindowError::CreationError(err));
            },
        };

        Ok(Window {
            id: ID_COUNTER.next(),
            window,
            cursor_mode: winit::window::CursorGrabMode::None,
            cursor_visibility: true,
        })
    }

    /// Requests that the redraw handler be invoked for this window.
    pub fn request_redraw(&self) { self.window.request_redraw(); }

    /// Returns the inner size of the window in physical pixels.
    pub fn size(&self) -> Vec2u {
        let physical_size = self.window.inner_size();
        Vec2u::new(physical_size.width, physical_size.height)
    }

    /// Returns the width of the window in physical pixels.
    pub fn width(&self) -> u32 { self.size().x }

    /// Returns the height of the window in physical pixels.
    pub fn height(&self) -> u32 { self.size().y }

    /// Returns the window's width divided by its height, or `1.0` when the
    /// height is zero.
    pub fn aspect_ratio(&self) -> f32 {
        if self.height() == 0 {
            return 1.0;
        }
        self.width() as f32 / self.height() as f32
    }

    /// Returns the inner size of the window as a physical size in pixels.
    pub fn physical_size(&self) -> winit::dpi::PhysicalSize<u32> { self.window.inner_size() }

    /// Toggles the cursor's visibility for this window.
    pub fn toggle_cursor_visibility(&mut self) {
        let new_visibility = !self.cursor_visibility;

        self.window.set_cursor_visible(new_visibility);

        self.cursor_visibility = new_visibility;
    }

    /// Toggles between a locked cursor and no cursor grab.
    ///
    /// # Errors
    ///
    /// Returns [`WindowError::SetCursorModeError`] if the windowing backend
    /// rejects the new cursor grab mode.
    pub fn toggle_cursor_lock(&mut self) -> Result<(), WindowError> {
        let new_mode = match self.cursor_mode {
            winit::window::CursorGrabMode::None => winit::window::CursorGrabMode::Locked,
            _ => winit::window::CursorGrabMode::None,
        };

        self.window.set_cursor_grab(new_mode).map_err(WindowError::SetCursorModeError)?;

        self.cursor_mode = new_mode;
        Ok(())
    }

    /// Moves the cursor to the given logical position relative to the window.
    ///
    /// # Errors
    ///
    /// Returns [`WindowError::SetCursorPositionError`] if the windowing
    /// backend cannot set the cursor position.
    pub fn set_cursor_position(&self, position: Vec2f) -> Result<(), WindowError> {
        self.window
            .set_cursor_position(winit::dpi::LogicalPosition::new(position.x, position.y))
            .map_err(WindowError::SetCursorPositionError)
    }

    /// Returns the raw display handle for this window.
    ///
    /// # Errors
    ///
    /// Returns [`winit::raw_window_handle::HandleError`] if the underlying
    /// windowing backend cannot provide a display handle.
    pub fn raw_display_handle(
        &self,
    ) -> Result<winit::raw_window_handle::DisplayHandle<'_>, winit::raw_window_handle::HandleError>
    {
        self.window.display_handle()
    }

    /// Returns the raw window handle for this window.
    ///
    /// # Errors
    ///
    /// Returns [`winit::raw_window_handle::HandleError`] if the underlying
    /// windowing backend cannot provide a window handle.
    pub fn raw_window_handle(
        &self,
    ) -> Result<winit::raw_window_handle::WindowHandle<'_>, winit::raw_window_handle::HandleError>
    {
        self.window.window_handle()
    }

    /// Returns whether the window currently has input focus.
    pub fn focused(&self) -> bool { self.window.has_focus() }

    /// Returns whether the window is minimized, determined by a zero width or
    /// height.
    pub fn minimized(&self) -> bool { self.width() == 0 || self.height() == 0 }

    /// Returns this window's unique identifier.
    pub fn id(&self) -> u32 { self.id }
}
