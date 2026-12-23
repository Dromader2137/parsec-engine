//! Recording and storage of graphics commands.
//!
//! This module defines the [`Command`] enum representing individual graphics
//! operations, the [`CommandList`] container that records them, and the
//! associated [`CommandListError`] error type.

use crate::{
    graphics::{
        backend::BackendError,
        buffer::BufferHandle,
        framebuffer::FramebufferHandle,
        image::ImageHandle,
        pipeline::{PipelineHandle, PipelineResourceHandle},
        renderpass::RenderpassHandle,
    },
    math::{ivec::Vec2i, uvec::Vec2u},
};

/// A single graphics command recorded in a command list.
#[derive(Debug)]
pub enum Command {
    /// Begins a command list.
    Begin,
    /// Ends a command list.
    End,
    /// Begins a render pass using the given render pass and framebuffer handles.
    BeginRenderpass(RenderpassHandle, FramebufferHandle),
    /// Sets the viewport dimensions.
    SetViewport(Vec2u),
    /// Sets the scissor rectangle dimensions and offset.
    SetScissor(Vec2u, Vec2i),
    /// Ends the current render pass.
    EndRenderpass,
    /// Binds a graphics pipeline.
    BindGraphicsPipeline(PipelineHandle),
    /// Binds a pipeline resource at the given binding index.
    BindPipelineBinding(PipelineResourceHandle, u32),
    /// Binds a vertex buffer.
    BindVertexBuffer(BufferHandle),
    /// Binds an index buffer.
    BindIndexBuffer(BufferHandle),
    /// Issues a non-indexed draw call.
    Draw(u32, u32, u32, u32),
    /// Issues an indexed draw call.
    DrawIndexed(u32, u32, u32, i32, u32),
    /// Copies data from a buffer to an image.
    CopyBufferToImage(BufferHandle, ImageHandle, Vec2u, Vec2u),
    /// Copies data from one buffer to another.
    CopyBufferToBuffer(BufferHandle, BufferHandle),
}

/// A list of recorded graphics commands identified by an ID.
#[derive(Debug)]
pub struct CommandList {
    id: u32,
    commands: Vec<Command>,
}

impl CommandList {
    /// Creates a new empty command list with the given ID.
    pub fn new(id: u32) -> CommandList { CommandList { id, commands: Vec::new() } }

    /// Clears all recorded commands from the list.
    pub fn reset(&mut self) { self.commands.clear(); }

    /// Appends a command to the end of the list.
    pub fn cmd(&mut self, command: Command) { self.commands.push(command); }

    /// Returns the ID of this command list.
    pub fn id(&self) -> u32 { self.id }

    /// Returns a slice of all recorded commands.
    pub fn commands(&self) -> &[Command] { &self.commands }
}

/// Errors that can occur when working with a command list.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CommandListError {
    /// A backend error occurred.
    #[error(transparent)]
    Backend(#[from] BackendError),
}
