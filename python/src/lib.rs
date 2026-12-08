//! The native module behind the `theory` Python package: PyO3 classes over theory-engine. The
//! Python layer renames and parses; every operation is the Rust one. See DESIGN.md.

#[macro_use]
mod systems;
mod chord;
mod errors;
mod geometry;
mod key;
mod pitch;
mod scale;
mod temper;
mod transform;
mod tuning;
mod vocab;
mod voicing;

use pyo3::prelude::*;

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add_class::<systems::PySystem>()?;
    systems::add_system_classes(m)?;

    m.add_class::<pitch::PyInterval>()?;
    m.add_class::<pitch::PyIntervalClass>()?;
    m.add_class::<pitch::PyPitch>()?;
    m.add_class::<pitch::PyPitchClass>()?;
    m.add_class::<chord::PyChordShape>()?;
    m.add_class::<chord::PyPitchClassSet>()?;
    m.add_class::<chord::PyChord>()?;
    m.add_class::<chord::PySlashChord>()?;
    m.add_class::<scale::PyMode>()?;
    m.add_class::<scale::PyScale>()?;
    m.add_class::<scale::PyDegree>()?;
    m.add_class::<scale::PyStepShape>()?;
    m.add_class::<scale::PyRomanNumeral>()?;
    m.add_class::<scale::PyModulation>()?;
    m.add_class::<key::PyChordInKey>()?;
    m.add_class::<key::PyToneInKey>()?;
    m.add_class::<key::PyContextPolicy>()?;
    m.add_class::<key::PyContextChange>()?;
    m.add_class::<key::PyPlacement>()?;
    m.add_class::<transform::PyAffineMap>()?;
    m.add_class::<transform::PyChordMove>()?;
    m.add_class::<voicing::PyVoicing>()?;
    m.add_class::<voicing::PyVoicingRequest>()?;
    m.add_class::<voicing::PyVoicingWeights>()?;
    m.add_class::<tuning::PyLinearTuning>()?;
    m.add_class::<tuning::PyTableTuning>()?;
    m.add_class::<tuning::PyMidiMapping>()?;
    m.add_class::<tuning::PyMidiNote>()?;
    m.add_class::<geometry::PyVoiceLeading>()?;
    m.add_class::<geometry::PyFourierCoefficient>()?;
    m.add_class::<geometry::PyCircleView>()?;
    m.add_class::<temper::PyTemperament>()?;

    m.add_function(wrap_pyfunction!(geometry::fourier, m)?)?;
    m.add_function(wrap_pyfunction!(geometry::circle_view, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::note_names_chord_shapes, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::note_names_modes, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::note_names_step_shapes, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::note_names_neo_riemannian, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::parse_chord, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::parse_slash, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::parse_scale_name, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::tertian_role_weights, m)?)?;
    m.add_function(wrap_pyfunction!(vocab::standard_low_limits, m)?)?;

    m.add("TheoryError", py.get_type::<errors::TheoryError>())?;
    m.add("ParseError", py.get_type::<errors::ParseError>())?;
    m.add("MoveError", py.get_type::<errors::MoveError>())?;
    m.add("VoicingError", py.get_type::<errors::VoicingError>())?;
    Ok(())
}
