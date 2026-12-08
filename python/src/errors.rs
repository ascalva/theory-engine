//! Python exceptions for the engine's errors.

use crate::systems::SystemId;
use pyo3::create_exception;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;

create_exception!(
    theory,
    TheoryError,
    PyValueError,
    "An operation of the engine could not produce a value."
);
create_exception!(
    theory,
    ParseError,
    TheoryError,
    "Text that does not read as the requested kind of value."
);
create_exception!(
    theory,
    MoveError,
    TheoryError,
    "A chord move that does not apply: the chord is not in the move's genus, or it is symmetric so its roles are ambiguous."
);
create_exception!(
    theory,
    VoicingError,
    TheoryError,
    "No voicing satisfies the request."
);

/// The Python exception for an engine error.
pub fn err(e: theory_engine::Error) -> PyErr {
    use theory_engine::Error;
    let message = e.to_string();
    match e {
        Error::Parse { .. } => ParseError::new_err(message),
        Error::NotInGenus | Error::AmbiguousRoles => MoveError::new_err(message),
        Error::NoVoicing(_) => VoicingError::new_err(message),
        _ => TheoryError::new_err(message),
    }
}

/// Values from two systems met in one operation.
pub fn mismatch(expected: SystemId, got: SystemId) -> PyErr {
    PyTypeError::new_err(format!(
        "a value of {} met a value of {}: values from different systems combine only through a Temperament",
        expected.python_name(),
        got.python_name()
    ))
}

/// A feature of the note-name vocabulary was asked of another system.
pub fn only_note_names(what: &str) -> PyErr {
    PyTypeError::new_err(format!("{what} is defined for NoteNames values only"))
}

/// A feature of equal divisions was asked of another system.
pub fn only_equal_divisions(what: &str) -> PyErr {
    PyTypeError::new_err(format!(
        "{what} is defined for equal divisions (Edo12, Edo19, ...) only"
    ))
}

/// A feature of just intonation was asked of another system.
pub fn only_just_intonation(what: &str) -> PyErr {
    PyTypeError::new_err(format!(
        "{what} is defined for just intonation (Ji5, Ji7) only"
    ))
}
