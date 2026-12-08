//! Results of the geometric views: voice leadings, Fourier coefficients and circle views.

use crate::chord::{AnyPitchClassSet, PyPitchClassSet};
use crate::errors::only_equal_divisions;
use crate::pitch::{AnyPitchClass, PyPitchClass};
use pyo3::prelude::*;
use theory_engine::geometry::{
    CircleView, FourierCoefficient, VoiceLeading, circle_view as core_circle_view,
    fourier_coefficients,
};

/// The smallest motion between two chords: each move is (from, to, signed cents).
#[pyclass(name = "VoiceLeading", module = "theory", frozen, get_all, generic)]
pub struct PyVoiceLeading {
    /// Total motion in cents.
    pub total: f64,
    /// The moves, one per voice: (from, to, signed cents).
    pub moves: Vec<(PyPitchClass, PyPitchClass, f64)>,
}

impl PyVoiceLeading {
    pub fn from_core<S: theory_engine::System>(v: VoiceLeading<S>) -> Self
    where
        AnyPitchClass: From<theory_engine::pitch::PitchClass<S>>,
    {
        PyVoiceLeading {
            total: v.total,
            moves: v
                .moves
                .into_iter()
                .map(|(a, b, c)| (PyPitchClass::new(a), PyPitchClass::new(b), c))
                .collect(),
        }
    }
}

#[pymethods]
impl PyVoiceLeading {
    pub fn __repr__(&self) -> String {
        let moves: Vec<String> = self
            .moves
            .iter()
            .map(|(a, b, c)| format!("{}→{} {:+.0}", a.__str__(), b.__str__(), c))
            .collect();
        format!(
            "VoiceLeading(total={:.0}, moves=[{}])",
            self.total,
            moves.join(", ")
        )
    }
}

/// One coefficient of a discrete Fourier transform.
#[pyclass(name = "FourierCoefficient", module = "theory", frozen, get_all)]
#[derive(Clone, Copy)]
pub struct PyFourierCoefficient {
    /// The frequency index k.
    pub index: i64,
    /// The magnitude.
    pub magnitude: f64,
    /// The phase in radians.
    pub phase: f64,
}

impl PyFourierCoefficient {
    pub fn from_core(c: FourierCoefficient) -> Self {
        PyFourierCoefficient {
            index: c.index,
            magnitude: c.magnitude,
            phase: c.phase,
        }
    }
}

#[pymethods]
impl PyFourierCoefficient {
    pub fn __repr__(&self) -> String {
        format!(
            "FourierCoefficient(index={}, magnitude={:.4}, phase={:.4})",
            self.index, self.magnitude, self.phase
        )
    }
}

/// A set drawn on a circle: each note with its angle in radians, and the centre of mass.
#[pyclass(name = "CircleView", module = "theory", frozen, get_all, generic)]
pub struct PyCircleView {
    /// Each note and its angle in radians.
    pub points: Vec<(PyPitchClass, f64)>,
    /// The centre of mass, as (x, y).
    pub centroid: (f64, f64),
}

impl PyCircleView {
    pub fn from_core<S: theory_engine::System>(v: CircleView<S>) -> Self
    where
        AnyPitchClass: From<theory_engine::pitch::PitchClass<S>>,
    {
        PyCircleView {
            points: v
                .points
                .into_iter()
                .map(|(p, a)| (PyPitchClass::new(p), a))
                .collect(),
            centroid: v.centroid,
        }
    }
}

#[pymethods]
impl PyCircleView {
    pub fn __repr__(&self) -> String {
        format!(
            "CircleView({} points, centroid=({:.4}, {:.4}))",
            self.points.len(),
            self.centroid.0,
            self.centroid.1
        )
    }
}

/// The discrete Fourier transform of a set's indicator, coefficients 0 to N/2 (equal divisions
/// only). Magnitudes do not change under transposition or reflection.
#[pyfunction]
pub fn fourier(set: PyRef<'_, PyPitchClassSet>) -> PyResult<Vec<PyFourierCoefficient>> {
    dispatch_family!(
        edo,
        AnyPitchClassSet,
        &set.0,
        |s, S| Ok(fourier_coefficients(s)
            .into_iter()
            .map(PyFourierCoefficient::from_core)
            .collect()),
        Err(only_equal_divisions("fourier"))
    )
}

/// A set drawn on the circle whose neighbouring points are `step` steps apart (step 7 in Edo12 is
/// the circle of fifths). The centroid is the Fourier coefficient at `step` divided by the set's
/// size (equal divisions only).
#[pyfunction]
pub fn circle_view(set: PyRef<'_, PyPitchClassSet>, step: i64) -> PyResult<PyCircleView> {
    dispatch_family!(
        edo,
        AnyPitchClassSet,
        &set.0,
        |s, S| Ok(PyCircleView::from_core(core_circle_view(s, step))),
        Err(only_equal_divisions("circle_view"))
    )
}
