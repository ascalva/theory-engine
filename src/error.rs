//! Errors for operations that can fail.

use std::fmt;

/// Why an operation could not produce a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Text that does not parse as the requested kind of value.
    Parse {
        /// What was being parsed.
        what: &'static str,
        /// The input.
        input: String,
    },
    /// The chord is not a transposed or reflected copy of the genus.
    NotInGenus,
    /// More than one copy of the genus matches: the chord is symmetric, so roles are ambiguous.
    AmbiguousRoles,
    /// A mode must start at the unison and increase in size within one period.
    InvalidMode(String),
    /// A map does not respect the period, or is not a bijection where one is needed.
    InvalidMap(String),
    /// A search would be too large.
    TooLarge(String),
    /// No voicing satisfies the request.
    NoVoicing(String),
    /// A value falls outside a representable range (a MIDI note above 127).
    OutOfRange(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse { what, input } => write!(f, "cannot read {input:?} as {what}"),
            Error::NotInGenus => write!(
                f,
                "the chord is not a transposed or reflected copy of the genus"
            ),
            Error::AmbiguousRoles => {
                write!(
                    f,
                    "the chord is symmetric, so its tone tone_roles are ambiguous"
                )
            }
            Error::InvalidMode(m) => write!(f, "invalid mode: {m}"),
            Error::InvalidMap(m) => write!(f, "invalid map: {m}"),
            Error::TooLarge(m) => write!(f, "too large: {m}"),
            Error::NoVoicing(m) => write!(f, "no voicing: {m}"),
            Error::OutOfRange(m) => write!(f, "out of range: {m}"),
        }
    }
}

impl std::error::Error for Error {}
