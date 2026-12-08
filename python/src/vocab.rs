//! The note-name vocabulary, for the friendly names of the `theory` package: chord shapes, modes
//! and step shapes by their explicit Rust names, chord and scale parsing, and the defaults the
//! live instrument uses.

use crate::chord::{PyChord, PyChordShape, PySlashChord};
use crate::errors::err;
use crate::scale::{PyMode, PyScale, PyStepShape};
use crate::transform::PyChordMove;
use pyo3::prelude::*;
use std::collections::BTreeMap;
use theory_engine::vocab::note_names::{
    self as names, chords, modes, parse_chord_symbol, parse_scale, parse_slash_chord, step_shapes,
};

/// The note-name chord shapes, by their explicit names (major_triad, dominant_seventh, ...).
#[pyfunction]
pub fn note_names_chord_shapes() -> BTreeMap<&'static str, PyChordShape> {
    use chords::*;
    let shapes = [
        ("major_triad", major_triad()),
        ("minor_triad", minor_triad()),
        ("diminished_triad", diminished_triad()),
        ("augmented_triad", augmented_triad()),
        ("suspended_second", suspended_second()),
        ("suspended_fourth", suspended_fourth()),
        ("dominant_seventh", dominant_seventh()),
        ("major_seventh", major_seventh()),
        ("minor_seventh", minor_seventh()),
        ("half_diminished_seventh", half_diminished_seventh()),
        ("diminished_seventh", diminished_seventh()),
        ("minor_major_seventh", minor_major_seventh()),
        ("major_sixth", major_sixth()),
        ("minor_sixth", minor_sixth()),
        ("dominant_ninth", dominant_ninth()),
        ("major_ninth", major_ninth()),
        ("minor_ninth", minor_ninth()),
        ("added_ninth", added_ninth()),
    ];
    shapes
        .into_iter()
        .map(|(k, v)| (k, PyChordShape::new(v)))
        .collect()
}

/// The note-name modes, by name (ionian, ..., harmonic minor, major pentatonic).
#[pyfunction]
pub fn note_names_modes() -> BTreeMap<&'static str, PyMode> {
    modes::all()
        .into_iter()
        .map(|(k, v)| (k, PyMode::new(v)))
        .collect()
}

/// The step shapes, by their explicit names (triad, seventh_chord, ninth_chord, quartal_triad).
#[pyfunction]
pub fn note_names_step_shapes() -> BTreeMap<&'static str, PyStepShape> {
    [
        ("triad", step_shapes::triad()),
        ("seventh_chord", step_shapes::seventh_chord()),
        ("ninth_chord", step_shapes::ninth_chord()),
        ("quartal_triad", step_shapes::quartal_triad()),
    ]
    .into_iter()
    .map(|(k, v)| (k, PyStepShape(v)))
    .collect()
}

/// The neo-Riemannian moves on note-name triads: (parallel, leading-tone exchange, relative).
#[pyfunction]
pub fn note_names_neo_riemannian() -> (PyChordMove, PyChordMove, PyChordMove) {
    let moves = names::neo_riemannian_moves();
    (
        PyChordMove::new(moves.parallel),
        PyChordMove::new(moves.leading_tone_exchange),
        PyChordMove::new(moves.relative),
    )
}

/// A chord from its symbol: Am7, C, F♯m, B♭maj7, Cø7, Co7, C+.
#[pyfunction]
pub fn parse_chord(text: &str) -> PyResult<PyChord> {
    Ok(PyChord::new(parse_chord_symbol(text).map_err(err)?))
}

/// A chord over a bass: C/E, Am7/G. Without a slash, the chord over its root.
#[pyfunction(name = "parse_slash_chord")]
pub fn parse_slash(text: &str) -> PyResult<PySlashChord> {
    Ok(PySlashChord::new(parse_slash_chord(text).map_err(err)?))
}

/// A scale from its name: "C major", "A minor", "D dorian", "E♭ harmonic minor".
#[pyfunction(name = "parse_scale")]
pub fn parse_scale_name(text: &str) -> PyResult<PyScale> {
    Ok(PyScale::new(parse_scale(text).map_err(err)?))
}

/// Role weights for tertian chords: the third and root matter most, then the seventh and the
/// extensions; the fifth least, so it is the first tone left out.
#[pyfunction]
pub fn tertian_role_weights() -> Vec<f64> {
    names::tertian_role_weights()
}

/// Low interval limits for note names in 12-TET, in cents above C0: below C2 adjacent pitches at
/// least a fifth apart, below C3 at least a minor third.
#[pyfunction]
pub fn standard_low_limits() -> Vec<(f64, f64)> {
    names::standard_low_interval_limits()
}
