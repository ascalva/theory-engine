//! Tunings (LinearTuning, TableTuning) and MIDI (MidiMapping, MidiNote).

use crate::errors::{err, only_equal_divisions, only_just_intonation};
use crate::pitch::{AnyPitch, AnyPitchClass, PyInterval, PyPitch, PyPitchClass};
use crate::systems::{HasSystem, Sys, Variant, marker, of, shown, system_of};
use crate::voicing::PyVoicing;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyType;
use theory_engine::midi::MidiMapping;
use theory_engine::pitch::{Pitch, PitchClass};
use theory_engine::tuning::{LinearTuning, TableTuning, Tuning};

any_enum!(
    #[derive(Clone, Copy, PartialEq)]
    AnyLinearTuning,
    LinearTuning
);
any_enum!(
    #[derive(Clone, PartialEq)]
    AnyTableTuning,
    TableTuning
);

/// Either kind of tuning, owned, so solvers can take one argument type.
#[derive(Clone, Debug)]
pub enum OwnedTuning<S: theory_engine::System> {
    Linear(LinearTuning<S>),
    Table(TableTuning<S>),
}

impl<S: theory_engine::System> Tuning<S> for OwnedTuning<S> {
    fn pitch_cents(&self, p: &Pitch<S>) -> f64 {
        match self {
            OwnedTuning::Linear(t) => t.pitch_cents(p),
            OwnedTuning::Table(t) => t.pitch_cents(p),
        }
    }
    fn period_cents(&self) -> f64 {
        match self {
            OwnedTuning::Linear(t) => t.period_cents(),
            OwnedTuning::Table(t) => t.period_cents(),
        }
    }
}

/// A tuning argument.
#[derive(FromPyObject)]
pub enum TuningArg<'py> {
    #[pyo3(transparent, annotation = "LinearTuning")]
    Linear(PyRef<'py, PyLinearTuning>),
    #[pyo3(transparent, annotation = "TableTuning")]
    Table(PyRef<'py, PyTableTuning>),
}

/// The tuning to use for system `S`: the one given, or the system's default.
pub fn tuning_for<S: Sys>(t: Option<&TuningArg<'_>>) -> PyResult<OwnedTuning<S>>
where
    AnyLinearTuning: Variant<S, Inner = LinearTuning<S>>,
    AnyTableTuning: Variant<S, Inner = TableTuning<S>>,
{
    Ok(match t {
        Some(TuningArg::Linear(l)) => OwnedTuning::Linear(*of::<S, _>(&l.0)?),
        Some(TuningArg::Table(t)) => OwnedTuning::Table(of::<S, _>(&t.0)?.clone()),
        None => OwnedTuning::Linear(S::default_tuning()),
    })
}

/// What a tuning can measure.
#[derive(FromPyObject)]
pub enum Measured<'py> {
    #[pyo3(transparent)]
    Pitch(PyRef<'py, PyPitch>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
}

/// A tuning that is a homomorphism to cents, given as cents per coordinate: 12-TET, any
/// meantone, any equal division, just intonation. Only linear tunings measure intervals.
#[pyclass(name = "LinearTuning", module = "theory", frozen, generic, eq)]
#[derive(Clone, PartialEq)]
pub struct PyLinearTuning(pub AnyLinearTuning);

#[pymethods]
impl PyLinearTuning {
    /// A tuning from its cents per coordinate.
    #[new]
    fn py_new(cents_per_coordinate: Vec<f64>, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| {
            if cents_per_coordinate.len() != <S as theory_engine::System>::RANK {
                return Err(PyValueError::new_err(format!(
                    "{} has {} coordinates",
                    S::ID.python_name(),
                    <S as theory_engine::System>::RANK
                )));
            }
            Ok(PyLinearTuning(AnyLinearTuning::from(
                LinearTuning::<S>::from_cents_per_coordinate(&cents_per_coordinate),
            )))
        })
    }

    /// Twelve-tone equal temperament for note names.
    #[staticmethod]
    fn twelve_tone() -> Self {
        PyLinearTuning(AnyLinearTuning::from(
            LinearTuning::twelve_tone_equal_temperament(),
        ))
    }

    /// A meantone tuning of note names with the given fifth in cents (700 is 12-TET, 696.58
    /// quarter-comma).
    #[staticmethod]
    fn meantone(fifth: f64) -> Self {
        PyLinearTuning(AnyLinearTuning::from(LinearTuning::meantone_with_fifth(
            fifth,
        )))
    }

    /// Pythagorean tuning of note names: pure fifths.
    #[staticmethod]
    fn pythagorean() -> Self {
        PyLinearTuning(AnyLinearTuning::from(LinearTuning::pythagorean()))
    }

    /// N equal steps of a period of the given size (1200 cents by default) for an equal division.
    #[staticmethod]
    #[pyo3(signature = (system, period_cents = 1200.0))]
    fn equal_division(system: &Bound<'_, PyAny>, period_cents: f64) -> PyResult<Self> {
        dispatch_id_family!(
            edo,
            system_of(system)?,
            |S| Ok(PyLinearTuning(AnyLinearTuning::from(
                LinearTuning::<S>::equal_division_of(period_cents)
            ))),
            Err(only_equal_divisions("equal_division"))
        )
    }

    /// Just tuning of a just-intonation system: every prime at its true size.
    #[staticmethod]
    fn just(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id_family!(
            ji,
            system_of(system)?,
            |S| Ok(PyLinearTuning(AnyLinearTuning::from(
                LinearTuning::<S>::just_intonation()
            ))),
            Err(only_just_intonation("just"))
        )
    }

    /// The tuning a system uses when a call gives none: 12-TET for note names, N equal steps of
    /// 1200 cents for an equal division, pure primes for just intonation.
    #[staticmethod]
    fn default_for(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyLinearTuning(
            AnyLinearTuning::from(S::default_tuning())
        )))
    }

    /// The system this tuning belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The size of the period in cents.
    #[getter]
    fn period_cents(&self) -> f64 {
        dispatch!(AnyLinearTuning, &self.0, |t, S| t.period_cents())
    }

    /// Cents of a pitch (above the origin), of a pitch class (within one period) or of an
    /// interval.
    fn cents(&self, x: Measured<'_>) -> PyResult<f64> {
        dispatch!(AnyLinearTuning, &self.0, |t, S| Ok(match &x {
            Measured::Pitch(p) => t.pitch_cents(of::<S, _>(&p.0)?),
            Measured::Note(p) => t.class_cents(of::<S, _>(&p.0)?),
            Measured::Interval(i) => t.interval_cents(of::<S, _>(&i.0)?),
        }))
    }

    pub fn __repr__(&self) -> String {
        dispatch!(AnyLinearTuning, &self.0, |t, S| shown(
            S::ID,
            format!("{t:?}")
        ))
    }
}

/// Cents per pitch class within one period, with a linear tuning for any class not listed: well
/// temperaments and imported scales. A table measures pitches, not intervals, because the size of
/// an interval depends on where it is played.
#[pyclass(name = "TableTuning", module = "theory", frozen, generic, eq)]
#[derive(Clone, PartialEq)]
pub struct PyTableTuning(pub AnyTableTuning);

#[pymethods]
impl PyTableTuning {
    /// A table that starts as `fallback`, with the given classes at the given cents.
    #[new]
    #[pyo3(signature = (fallback, classes = None))]
    fn py_new(
        fallback: PyRef<'_, PyLinearTuning>,
        classes: Option<&Bound<'_, pyo3::types::PyDict>>,
    ) -> PyResult<Self> {
        let entries: Vec<(AnyPitchClass, f64)> = match classes {
            Some(d) => d
                .iter()
                .map(|(k, v)| Ok((k.cast::<PyPitchClass>()?.get().0, v.extract::<f64>()?)))
                .collect::<PyResult<_>>()?,
            None => Vec::new(),
        };
        dispatch!(AnyLinearTuning, &fallback.0, |f, S| {
            let mut table = TableTuning::based_on(*f);
            for (pc, cents) in &entries {
                let pc: PitchClass<S> = *of::<S, _>(pc)?;
                table = table.with_class_at(pc, *cents);
            }
            Ok(PyTableTuning(AnyTableTuning::from(table)))
        })
    }

    /// The system this tuning belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The size of the period in cents.
    #[getter]
    fn period_cents(&self) -> f64 {
        dispatch!(AnyTableTuning, &self.0, |t, S| t.period_cents())
    }

    /// Cents of a pitch (above the origin) or of a pitch class (within one period).
    fn cents(&self, x: Measured<'_>) -> PyResult<f64> {
        dispatch!(AnyTableTuning, &self.0, |t, S| match &x {
            Measured::Pitch(p) => Ok(t.pitch_cents(of::<S, _>(&p.0)?)),
            Measured::Note(p) => Ok(t.class_cents(of::<S, _>(&p.0)?)),
            Measured::Interval(_) => Err(pyo3::exceptions::PyTypeError::new_err(
                "a table tuning measures pitches, not intervals: an interval's size depends on where it is played",
            )),
        })
    }

    pub fn __repr__(&self) -> String {
        dispatch!(AnyTableTuning, &self.0, |t, S| shown(
            S::ID,
            format!("{t:?}")
        ))
    }
}

// ------------------------------------------------------------------ MIDI

/// A mapping from pitches to MIDI note numbers with the tuning's bends.
pub type Mapping<S> = MidiMapping<S, OwnedTuning<S>>;

any_enum!(
    #[derive(Clone)]
    AnyMidiMapping,
    Mapping
);

/// Pitches to MIDI notes: one pitch is tied to one note number, and the tuning measures the rest.
/// Cents between note numbers come back as a bend, so microtonal systems can drive synths that
/// take per-note bends.
#[pyclass(name = "MidiMapping", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyMidiMapping(pub AnyMidiMapping);

#[pymethods]
impl PyMidiMapping {
    /// `reference_pitch` is note `reference_number`; the tuning (the system's default when none
    /// is given) measures every other pitch.
    #[new]
    #[pyo3(signature = (reference_pitch, reference_number, tuning = None))]
    fn py_new(
        reference_pitch: PyRef<'_, PyPitch>,
        reference_number: u8,
        tuning: Option<TuningArg<'_>>,
    ) -> PyResult<Self> {
        dispatch!(AnyPitch, &reference_pitch.0, |p, S| {
            let t = tuning_for::<S>(tuning.as_ref())?;
            Ok(PyMidiMapping(AnyMidiMapping::from(MidiMapping::new(
                *p,
                reference_number,
                t,
            ))))
        })
    }

    /// Note names in twelve-tone equal temperament with C4 = 60.
    #[staticmethod]
    fn twelve_tone() -> Self {
        let standard = theory_engine::vocab::note_names::twelve_tone_midi();
        PyMidiMapping(AnyMidiMapping::from(MidiMapping::new(
            standard.reference_pitch(),
            standard.reference_number(),
            OwnedTuning::Linear(*standard.tuning()),
        )))
    }

    /// The system this mapping belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The note number of a pitch, with the bend that tunes it. Fails outside 0 to 127.
    fn note(&self, pitch: PyRef<'_, PyPitch>) -> PyResult<PyMidiNote> {
        dispatch!(AnyMidiMapping, &self.0, |m, S| {
            let n = m.note(of::<S, _>(&pitch.0)?).map_err(err)?;
            Ok(PyMidiNote {
                number: n.number,
                bend_cents: n.bend_cents,
            })
        })
    }

    /// The note numbers of a voicing, lowest first.
    fn notes(&self, voicing: PyRef<'_, PyVoicing>) -> PyResult<Vec<PyMidiNote>> {
        self.notes_of(&voicing.0)
    }

    pub fn __repr__(&self) -> String {
        dispatch!(AnyMidiMapping, &self.0, |m, S| shown(
            S::ID,
            format!("MidiMapping(tuning={:?})", m.tuning())
        ))
    }
}

impl PyMidiMapping {
    /// The MIDI notes of a voicing.
    pub fn notes_of(&self, voicing: &crate::voicing::AnyVoicing) -> PyResult<Vec<PyMidiNote>> {
        dispatch!(AnyMidiMapping, &self.0, |m, S| {
            let notes = m.notes(of::<S, _>(voicing)?).map_err(err)?;
            Ok(notes
                .into_iter()
                .map(|n| PyMidiNote {
                    number: n.number,
                    bend_cents: n.bend_cents,
                })
                .collect())
        })
    }
}

/// A MIDI note number and the bend, in cents, that tunes it exactly.
#[pyclass(name = "MidiNote", module = "theory", frozen, get_all, eq)]
#[derive(Clone, Copy, PartialEq)]
pub struct PyMidiNote {
    /// The note number, 0 to 127.
    pub number: u8,
    /// Cents above (or below) the note number's equal-tempered pitch.
    pub bend_cents: f64,
}

#[pymethods]
impl PyMidiNote {
    pub fn __repr__(&self) -> String {
        if self.bend_cents.abs() < 1e-9 {
            format!("MidiNote({})", self.number)
        } else {
            format!(
                "MidiNote({}, bend_cents={:+.2})",
                self.number, self.bend_cents
            )
        }
    }
}
