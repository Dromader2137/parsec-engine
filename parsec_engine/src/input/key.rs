//! Key related types.

/// Alias for winit's named (non-character) key type.
pub type Noncharacter = winit::keyboard::NamedKey;
/// Alias for the pressed/released state of a key.
pub type KeyState = winit::event::ElementState;

/// A stored key code, either a named non-character key or a character key.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum StorageKeyCode {
    /// A named key that does not produce a character.
    Noncharacter(Noncharacter),
    /// A character-producing key represented as a string.
    Character(winit::keyboard::SmolStr),
}

/// Conversion of a key representation into a [`StorageKeyCode`].
pub trait KeyCode {
    /// Converts this key code into its [`StorageKeyCode`] representation.
    fn into_storage_key_code(self) -> StorageKeyCode;
}

impl KeyCode for Noncharacter {
    fn into_storage_key_code(self) -> StorageKeyCode { StorageKeyCode::Noncharacter(self) }
}

impl KeyCode for &'static str {
    fn into_storage_key_code(self) -> StorageKeyCode { StorageKeyCode::Character(self.into()) }
}
