//! Voicing, VoicingRequest and VoicingWeights.

use crate::chord::{PyChord, PyPitchClassSet, PySlashChord, all_of, common_system, each};
use crate::pitch::{AnyPitch, PyInterval, PyPitch};
use crate::systems::{HasSystem, Sys, marker, of, shown};
use crate::tuning::PyMidiMapping;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyIterator, PyList, PyType};
use theory_engine::voicing::{Voicing, VoicingRequest, VoicingWeights};

any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyVoicing,
    Voicing
);
any_enum!(
    #[derive(Clone)]
    AnyVoicingRequest,
    VoicingRequest
);

/// Pitches with octaves, lowest first: the most specific level of a chord. Doublings in
/// different octaves are allowed.
#[pyclass(name = "Voicing", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyVoicing(pub AnyVoicing);

impl PyVoicing {
    pub fn new(x: impl Into<AnyVoicing>) -> Self {
        PyVoicing(x.into())
    }
}

#[pymethods]
impl PyVoicing {
    /// A voicing from its pitches, in any order. An empty voicing needs `system=`.
    #[new]
    #[pyo3(signature = (pitches, system = None))]
    fn py_new(pitches: &Bound<'_, PyAny>, system: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let pitches: Vec<AnyPitch> = each(pitches, |x| Ok(x.cast::<PyPitch>()?.get().0))?;
        let id = common_system(&pitches, system)?;
        dispatch_id!(id, |S| Ok(PyVoicing::new(Voicing::<S>::from_pitches(
            all_of::<S, _>(&pitches)?
        ))))
    }

    /// The system this voicing belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The pitches, lowest first.
    #[getter]
    fn pitches(&self) -> Vec<PyPitch> {
        dispatch!(AnyVoicing, &self.0, |v, S| v
            .pitches()
            .iter()
            .map(|&p| PyPitch::new(p))
            .collect())
    }

    /// The lowest pitch, or None for an empty voicing.
    #[getter]
    fn bass(&self) -> Option<PyPitch> {
        dispatch!(AnyVoicing, &self.0, |v, S| v.bass().map(PyPitch::new))
    }

    /// The notes with octaves forgotten.
    #[getter]
    fn notes(&self) -> PyPitchClassSet {
        dispatch!(AnyVoicing, &self.0, |v, S| PyPitchClassSet::new(
            v.pitch_class_set()
        ))
    }

    /// The MIDI note numbers in twelve-tone equal temperament with C4 = 60 (note names only;
    /// `MidiMapping.notes` handles other systems and tunings).
    #[getter]
    fn midi(&self) -> PyResult<Vec<u32>> {
        match &self.0 {
            AnyVoicing::NoteNames(v) => Ok(theory_engine::vocab::note_names::twelve_tone_midi()
                .notes(v)
                .map_err(crate::errors::err)?
                .into_iter()
                .map(|n| u32::from(n.number))
                .collect()),
            _ => Err(crate::errors::only_note_names("midi")),
        }
    }

    /// The chord over this voicing's bass, when every pitch is a tone of the chord or the bass.
    fn as_slash_chord(&self, chord: PyRef<'_, PyChord>) -> PyResult<Option<PySlashChord>> {
        dispatch!(AnyVoicing, &self.0, |v, S| Ok(v
            .as_slash_chord(of::<S, _>(&chord.0)?)
            .map(PySlashChord::new)))
    }

    /// The MIDI notes of the voicing under a mapping.
    fn midi_notes(
        &self,
        mapping: PyRef<'_, PyMidiMapping>,
    ) -> PyResult<Vec<crate::tuning::PyMidiNote>> {
        mapping.notes_of(&self.0)
    }

    /// Transposition.
    fn __add__(&self, interval: PyRef<'_, PyInterval>) -> PyResult<PyVoicing> {
        dispatch!(AnyVoicing, &self.0, |v, S| Ok(PyVoicing::new(
            v + *of::<S, _>(&interval.0)?
        )))
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyVoicing, &self.0, |v, S| v.len())
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        PyList::new(py, self.pitches())?.into_any().try_iter()
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyVoicing, &self.0, |v, S| v.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

/// Weights of the voicing solver's cost terms. Motion, register and span are measured in
/// semitones (hundreds of cents); a missing role costs its role weight times `missing_roles`.
#[pyclass(name = "VoicingWeights", module = "theory", frozen, get_all, eq)]
#[derive(Clone, Copy, PartialEq)]
pub struct PyVoicingWeights {
    /// Cost per unit of role weight left out.
    pub missing_roles: f64,
    /// Cost per semitone of motion from the previous voicing.
    pub motion: f64,
    /// Cost per semitone between the voicing's average pitch and the requested center.
    pub register: f64,
    /// Cost per semitone between the span and the preferred span.
    pub span: f64,
}

#[pymethods]
impl PyVoicingWeights {
    /// Weights; any not given keep the engine's defaults.
    #[new]
    #[pyo3(signature = (*, missing_roles = None, motion = None, register = None, span = None))]
    fn py_new(
        missing_roles: Option<f64>,
        motion: Option<f64>,
        register: Option<f64>,
        span: Option<f64>,
    ) -> Self {
        let d = VoicingWeights::default();
        PyVoicingWeights {
            missing_roles: missing_roles.unwrap_or(d.missing_roles),
            motion: motion.unwrap_or(d.motion),
            register: register.unwrap_or(d.register),
            span: span.unwrap_or(d.span),
        }
    }

    pub fn __repr__(&self) -> String {
        format!(
            "VoicingWeights(missing_roles={}, motion={}, register={}, span={})",
            self.missing_roles, self.motion, self.register, self.span
        )
    }
}

impl PyVoicingWeights {
    fn core(&self) -> VoicingWeights {
        VoicingWeights {
            missing_roles: self.missing_roles,
            motion: self.motion,
            register: self.register,
            span: self.span,
        }
    }
}

/// What the voicing solver is asked for: how many pitches, between which pitches, and in what
/// spread. Spans and the register center are in cents.
#[pyclass(name = "VoicingRequest", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyVoicingRequest(pub AnyVoicingRequest);

#[pymethods]
impl PyVoicingRequest {
    /// `notes` pitches from `low` to `high`. `max_span` is the widest distance from bass to top
    /// (no limit when None); `span` is the spread to aim for and `center` where the average pitch
    /// should sit (cents above the origin). `role_weights` say how much each role matters when
    /// there are fewer pitches than tones (empty: all weigh 1); `low_limits` are pairs (below this
    /// many cents, adjacent pitches at least this many cents apart).
    #[new]
    #[pyo3(signature = (notes, low, high, *, max_span = None, span = None, center = None, role_weights = None, low_limits = None, weights = None))]
    #[allow(clippy::too_many_arguments)]
    fn py_new(
        notes: usize,
        low: PyRef<'_, PyPitch>,
        high: PyRef<'_, PyPitch>,
        max_span: Option<f64>,
        span: Option<f64>,
        center: Option<f64>,
        role_weights: Option<Vec<f64>>,
        low_limits: Option<Vec<(f64, f64)>>,
        weights: Option<PyRef<'_, PyVoicingWeights>>,
    ) -> PyResult<Self> {
        if notes == 0 {
            return Err(PyValueError::new_err("a voicing needs at least one note"));
        }
        dispatch!(AnyPitch, &low.0, |l, S| {
            let mut request = VoicingRequest::new(
                notes,
                *l,
                *of::<S, _>(&high.0)?,
                max_span.unwrap_or(f64::INFINITY),
            );
            request.preferred_span_cents = span;
            request.center_cents = center;
            request.role_weights = role_weights.clone().unwrap_or_default();
            request.low_interval_limits = low_limits.clone().unwrap_or_default();
            if let Some(w) = &weights {
                request.weights = w.core();
            }
            Ok(PyVoicingRequest(AnyVoicingRequest::from(request)))
        })
    }

    /// The system this request belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// How many pitches.
    #[getter]
    fn notes(&self) -> usize {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r.note_count)
    }

    /// The lowest allowed pitch.
    #[getter]
    fn low(&self) -> PyPitch {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| PyPitch::new(r.lowest))
    }

    /// The highest allowed pitch.
    #[getter]
    fn high(&self) -> PyPitch {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| PyPitch::new(r.highest))
    }

    /// The widest allowed span in cents (infinite when unlimited).
    #[getter]
    fn max_span(&self) -> f64 {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r.max_span_cents)
    }

    /// The span to aim for, in cents.
    #[getter]
    fn span(&self) -> Option<f64> {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r.preferred_span_cents)
    }

    /// Where the average pitch should sit, in cents above the origin.
    #[getter]
    fn center(&self) -> Option<f64> {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r.center_cents)
    }

    /// The role weights.
    #[getter]
    fn role_weights(&self) -> Vec<f64> {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r.role_weights.clone())
    }

    /// The low interval limits.
    #[getter]
    fn low_limits(&self) -> Vec<(f64, f64)> {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| r
            .low_interval_limits
            .clone())
    }

    /// The cost weights.
    #[getter]
    fn weights(&self) -> PyVoicingWeights {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| PyVoicingWeights {
            missing_roles: r.weights.missing_roles,
            motion: r.weights.motion,
            register: r.weights.register,
            span: r.weights.span,
        })
    }

    pub fn __repr__(&self) -> String {
        dispatch!(AnyVoicingRequest, &self.0, |r, S| shown(
            S::ID,
            format!(
                "VoicingRequest({} notes from {} to {})",
                r.note_count, r.lowest, r.highest
            )
        ))
    }
}
