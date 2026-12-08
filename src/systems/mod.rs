//! Built-in systems. Any other system is a unit struct that implements [`crate::System`].

pub mod equal_division;
pub mod just_intonation;
pub mod note_names;

pub use equal_division::EqualDivision;
pub use just_intonation::JustIntonation;
pub use note_names::NoteNames;
