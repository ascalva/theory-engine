//! Built-in systems. Any other system is a unit struct that implements [`crate::System`].

pub mod equal;
pub mod ji;
pub mod names;

pub use equal::Equal;
pub use ji::Ji;
pub use names::Names;
