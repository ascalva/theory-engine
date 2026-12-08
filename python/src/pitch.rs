//! Interval, IntervalClass, Pitch and PitchClass.

use crate::chord::{PyChord, PyChordShape};
use crate::errors::{err, only_note_names};
use crate::scale::{PyMode, PyScale};
use crate::systems::{HasSystem, marker, of, shown, system_of};
use pyo3::basic::CompareOp;
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBool, PyTuple, PyType};
use std::cmp::Ordering;
use theory_engine::System;
use theory_engine::lattice::LatticeVector;
use theory_engine::pitch::{Interval, IntervalClass, Pitch, PitchClass};
use theory_engine::system as core_system;
use theory_engine::tuning::LinearTuning;

any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyInterval,
    Interval
);
any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyIntervalClass,
    IntervalClass
);
any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyPitch,
    Pitch
);
any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyPitchClass,
    PitchClass
);

/// How a value is given: text in the system's notation, a step count (for one-coordinate
/// systems), or coordinates.
#[derive(FromPyObject)]
pub enum ValueInput {
    #[pyo3(transparent, annotation = "str")]
    Text(String),
    #[pyo3(transparent, annotation = "int")]
    Steps(i64),
    #[pyo3(transparent, annotation = "Sequence[int]")]
    Coordinates(Vec<i64>),
}

/// Coordinates from a step count or a coordinate list, checked against the system's rank.
fn coordinates<S: System>(input: &ValueInput) -> PyResult<Vec<i64>> {
    let coords = match input {
        ValueInput::Steps(n) => vec![*n],
        ValueInput::Coordinates(v) => v.clone(),
        ValueInput::Text(_) => unreachable!("text is parsed, not read as coordinates"),
    };
    if coords.len() != S::RANK {
        return Err(PyValueError::new_err(format!(
            "{} has {} coordinate{}, got {}",
            S::NAME,
            S::RANK,
            if S::RANK == 1 { "" } else { "s" },
            coords.len()
        )));
    }
    Ok(coords)
}

/// The display order (size, then the system's tiebreak) of two vectors.
fn display_order<S: System>(a: &LatticeVector, b: &LatticeVector) -> Ordering {
    let (ka, kb) = (
        core_system::display_order_key::<S>(a),
        core_system::display_order_key::<S>(b),
    );
    ka.partial_cmp(&kb)
        .unwrap_or(Ordering::Equal)
        .then(a.cmp(b))
}

/// A rich comparison from an ordering, or from `None` when the values are of different systems
/// (equal is false, unequal is true, and ordering is not defined).
pub fn compare(py: Python<'_>, ordering: Option<Ordering>, op: CompareOp) -> Py<PyAny> {
    let answer = match (ordering, op) {
        (Some(o), op) => op.matches(o),
        (None, CompareOp::Eq) => false,
        (None, CompareOp::Ne) => true,
        (None, _) => return py.NotImplemented(),
    };
    PyBool::new(py, answer).to_owned().into_any().unbind()
}

fn coordinates_tuple<'py>(py: Python<'py>, coords: &[i64]) -> PyResult<Bound<'py, PyTuple>> {
    PyTuple::new(py, coords)
}

/// Either kind of interval, as an argument.
#[derive(FromPyObject)]
pub enum IntervalLike<'py> {
    #[pyo3(transparent, annotation = "Interval")]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent, annotation = "IntervalClass")]
    Class(PyRef<'py, PyIntervalClass>),
}

impl IntervalLike<'_> {
    /// The interval class (an interval forgets its period).
    pub fn class(&self) -> AnyIntervalClass {
        match self {
            IntervalLike::Interval(i) => {
                dispatch!(AnyInterval, &i.0, |i, S| AnyIntervalClass::from(
                    i.interval_class()
                ))
            }
            IntervalLike::Class(c) => c.0,
        }
    }
}

// ------------------------------------------------------------------ Interval

/// A vector between two pitches: M3, -P5, M10. Intervals add, subtract and scale by integers;
/// added to a pitch they give a pitch.
#[pyclass(name = "Interval", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyInterval(pub AnyInterval);

impl PyInterval {
    pub fn new(x: impl Into<AnyInterval>) -> Self {
        PyInterval(x.into())
    }
}

#[derive(FromPyObject)]
pub enum IntervalAddend<'py> {
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent)]
    Class(PyRef<'py, PyIntervalClass>),
}

#[derive(IntoPyObject)]
pub enum IntervalSum {
    Interval(PyInterval),
    Class(PyIntervalClass),
}

#[pymethods]
impl PyInterval {
    /// An interval from text in the system's notation ("M3", "-P5", "5/4", "+4") or from
    /// coordinates.
    #[new]
    fn py_new(value: ValueInput, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| {
            let i: Interval<S> = match &value {
                ValueInput::Text(t) => t.parse().map_err(err)?,
                other => Interval::from_coordinates(&coordinates::<S>(other)?),
            };
            Ok(PyInterval::new(i))
        })
    }

    /// The zero interval of a system.
    #[staticmethod]
    fn zero(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyInterval::new(
            Interval::<S>::zero()
        )))
    }

    /// The period of a system (the octave for note names and just intonation).
    #[staticmethod]
    fn period(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyInterval::new(
            Interval::<S>::period()
        )))
    }

    /// The system this interval belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The lattice coordinates.
    #[getter]
    fn coordinates<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        dispatch!(AnyInterval, &self.0, |i, S| coordinates_tuple(
            py,
            i.coordinates()
        ))
    }

    /// The system's measure of size: letter steps for note names, steps for equal divisions,
    /// cents for just intonation.
    #[getter]
    fn size(&self) -> f64 {
        dispatch!(AnyInterval, &self.0, |i, S| i.size())
    }

    /// How many whole periods the interval spans (rounded down).
    #[getter]
    fn periods(&self) -> i64 {
        dispatch!(AnyInterval, &self.0, |i, S| i.whole_periods())
    }

    /// The interval with its period forgotten.
    #[getter]
    fn interval_class(&self) -> PyIntervalClass {
        dispatch!(AnyInterval, &self.0, |i, S| PyIntervalClass::new(
            i.interval_class()
        ))
    }

    /// The simple interval: the member of this interval's class within one period, ascending
    /// (M10 gives M3; -M3 gives m6).
    #[getter]
    fn simple(&self) -> PyInterval {
        dispatch!(AnyInterval, &self.0, |i, S| PyInterval::new(
            i.interval_class().in_first_period()
        ))
    }

    /// Size in semitones of twelve-tone equal temperament (note names only).
    #[getter]
    fn semitones(&self) -> PyResult<i64> {
        match &self.0 {
            AnyInterval::NoteNames(i) => Ok((LinearTuning::twelve_tone_equal_temperament()
                .interval_cents(i)
                / 100.0)
                .round() as i64),
            _ => Err(only_note_names("semitones")),
        }
    }

    fn __add__(&self, other: IntervalAddend<'_>) -> PyResult<IntervalSum> {
        dispatch!(AnyInterval, &self.0, |i, S| Ok(match &other {
            IntervalAddend::Interval(o) =>
                IntervalSum::Interval(PyInterval::new(*i + *of::<S, _>(&o.0)?)),
            IntervalAddend::Class(o) =>
                IntervalSum::Class(PyIntervalClass::new(*i + *of::<S, _>(&o.0)?)),
        }))
    }

    fn __sub__(&self, other: PyRef<'_, PyInterval>) -> PyResult<PyInterval> {
        dispatch!(AnyInterval, &self.0, |i, S| Ok(PyInterval::new(
            *i - *of::<S, _>(&other.0)?
        )))
    }

    fn __neg__(&self) -> PyInterval {
        dispatch!(AnyInterval, &self.0, |i, S| PyInterval::new(-*i))
    }

    fn __pos__(&self) -> PyInterval {
        self.clone()
    }

    fn __mul__(&self, n: i64) -> PyInterval {
        dispatch!(AnyInterval, &self.0, |i, S| PyInterval::new(*i * n))
    }

    fn __rmul__(&self, n: i64) -> PyInterval {
        self.__mul__(n)
    }

    /// Intervals order by size (then by the system's tiebreak, so M3 < A3 < d4).
    fn __richcmp__(
        &self,
        py: Python<'_>,
        other: PyRef<'_, PyInterval>,
        op: CompareOp,
    ) -> Py<PyAny> {
        let ordering = dispatch!(AnyInterval, &self.0, |i, S| {
            <AnyInterval as crate::systems::Variant<S>>::variant(&other.0)
                .map(|o| display_order::<S>(&i.vector(), &o.vector()))
        });
        compare(py, ordering, op)
    }

    fn __hash__(&self) -> u64 {
        hash_of(&self.0)
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyInterval, &self.0, |i, S| i.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

/// A hash from Rust's `Hash`.
pub fn hash_of<T: std::hash::Hash>(x: &T) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut h = DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

// ------------------------------------------------------------------ IntervalClass

/// An interval with its period forgotten: M3, M10 and -m6 are one interval class.
#[pyclass(name = "IntervalClass", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyIntervalClass(pub AnyIntervalClass);

impl PyIntervalClass {
    pub fn new(x: impl Into<AnyIntervalClass>) -> Self {
        PyIntervalClass(x.into())
    }
}

#[pymethods]
impl PyIntervalClass {
    /// An interval class from text in the system's notation or from coordinates.
    #[new]
    fn py_new(value: ValueInput, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| {
            let i: IntervalClass<S> = match &value {
                ValueInput::Text(t) => t.parse().map_err(err)?,
                other => IntervalClass::from_coordinates(&coordinates::<S>(other)?),
            };
            Ok(PyIntervalClass::new(i))
        })
    }

    /// The zero class of a system.
    #[staticmethod]
    fn zero(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyIntervalClass::new(
            IntervalClass::<S>::zero()
        )))
    }

    /// The system this class belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The lattice coordinates of the class's canonical member.
    #[getter]
    fn coordinates<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        dispatch!(AnyIntervalClass, &self.0, |i, S| coordinates_tuple(
            py,
            i.coordinates()
        ))
    }

    /// The member of the class within one period, ascending.
    #[getter]
    fn simple(&self) -> PyInterval {
        dispatch!(AnyIntervalClass, &self.0, |i, S| PyInterval::new(
            i.in_first_period()
        ))
    }

    fn __add__(&self, other: IntervalLike<'_>) -> PyResult<PyIntervalClass> {
        let other = other.class();
        dispatch!(AnyIntervalClass, &self.0, |i, S| Ok(PyIntervalClass::new(
            *i + *of::<S, _>(&other)?
        )))
    }

    fn __radd__(&self, other: IntervalLike<'_>) -> PyResult<PyIntervalClass> {
        self.__add__(other)
    }

    fn __sub__(&self, other: IntervalLike<'_>) -> PyResult<PyIntervalClass> {
        let other = other.class();
        dispatch!(AnyIntervalClass, &self.0, |i, S| Ok(PyIntervalClass::new(
            *i - *of::<S, _>(&other)?
        )))
    }

    fn __neg__(&self) -> PyIntervalClass {
        dispatch!(AnyIntervalClass, &self.0, |i, S| PyIntervalClass::new(-*i))
    }

    fn __pos__(&self) -> PyIntervalClass {
        self.clone()
    }

    fn __mul__(&self, n: i64) -> PyIntervalClass {
        dispatch!(AnyIntervalClass, &self.0, |i, S| PyIntervalClass::new(
            *i * n
        ))
    }

    fn __rmul__(&self, n: i64) -> PyIntervalClass {
        self.__mul__(n)
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyIntervalClass, &self.0, |i, S| i.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

// ------------------------------------------------------------------ Pitch

/// A pitch: a point, such as C4 or E♭5. Pitch + interval is a pitch; pitch − pitch is an interval.
#[pyclass(name = "Pitch", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyPitch(pub AnyPitch);

impl PyPitch {
    pub fn new(x: impl Into<AnyPitch>) -> Self {
        PyPitch(x.into())
    }
}

#[derive(FromPyObject)]
pub enum PitchSubtrahend<'py> {
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent)]
    Pitch(PyRef<'py, PyPitch>),
}

#[derive(IntoPyObject)]
pub enum PitchDifference {
    Pitch(PyPitch),
    Interval(PyInterval),
}

#[pymethods]
impl PyPitch {
    /// A pitch from text in the system's notation ("C♯4", "4@5", "3/2") or from coordinates.
    #[new]
    fn py_new(value: ValueInput, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| {
            let p: Pitch<S> = match &value {
                ValueInput::Text(t) => t.parse().map_err(err)?,
                other => Pitch::from_coordinates(&coordinates::<S>(other)?),
            };
            Ok(PyPitch::new(p))
        })
    }

    /// The system's origin (C0 for note names).
    #[staticmethod]
    fn origin(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyPitch::new(
            Pitch::<S>::origin()
        )))
    }

    /// The system this pitch belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The lattice coordinates (the displacement from the origin).
    #[getter]
    fn coordinates<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        dispatch!(AnyPitch, &self.0, |p, S| coordinates_tuple(
            py,
            p.coordinates()
        ))
    }

    /// The pitch with its octave forgotten.
    #[getter]
    fn pitch_class(&self) -> PyPitchClass {
        dispatch!(AnyPitch, &self.0, |p, S| PyPitchClass::new(p.pitch_class()))
    }

    /// The period the pitch lies in, counted from the origin: the octave number for note names.
    #[getter]
    fn octave(&self) -> i64 {
        dispatch!(AnyPitch, &self.0, |p, S| p.period_number())
    }

    /// The MIDI note number in twelve-tone equal temperament, with C4 = 60 (note names only).
    #[getter]
    fn midi(&self) -> PyResult<u8> {
        match &self.0 {
            AnyPitch::NoteNames(p) => Ok(theory_engine::vocab::note_names::twelve_tone_midi()
                .note(p)
                .map_err(err)?
                .number),
            _ => Err(only_note_names("midi")),
        }
    }

    fn __add__(&self, other: PyRef<'_, PyInterval>) -> PyResult<PyPitch> {
        dispatch!(AnyPitch, &self.0, |p, S| Ok(PyPitch::new(
            *p + *of::<S, _>(&other.0)?
        )))
    }

    fn __sub__(&self, other: PitchSubtrahend<'_>) -> PyResult<PitchDifference> {
        dispatch!(AnyPitch, &self.0, |p, S| Ok(match &other {
            PitchSubtrahend::Interval(i) =>
                PitchDifference::Pitch(PyPitch::new(*p - *of::<S, _>(&i.0)?)),
            PitchSubtrahend::Pitch(q) =>
                PitchDifference::Interval(PyInterval::new(*p - *of::<S, _>(&q.0)?)),
        }))
    }

    /// Pitches order by size from the origin (then by the system's tiebreak).
    fn __richcmp__(&self, py: Python<'_>, other: PyRef<'_, PyPitch>, op: CompareOp) -> Py<PyAny> {
        let ordering = dispatch!(AnyPitch, &self.0, |p, S| {
            <AnyPitch as crate::systems::Variant<S>>::variant(&other.0)
                .map(|o| display_order::<S>(&p.vector(), &o.vector()))
        });
        compare(py, ordering, op)
    }

    fn __hash__(&self) -> u64 {
        hash_of(&self.0)
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyPitch, &self.0, |p, S| p.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

// ------------------------------------------------------------------ PitchClass

/// A pitch with its octave forgotten: a note name such as C or E♭. Pitch class + interval is a
/// pitch class, + chord shape is a chord, + mode is a scale. `C[4]` is the pitch C4.
#[pyclass(name = "PitchClass", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyPitchClass(pub AnyPitchClass);

impl PyPitchClass {
    pub fn new(x: impl Into<AnyPitchClass>) -> Self {
        PyPitchClass(x.into())
    }
}

#[derive(FromPyObject)]
pub enum PitchClassAddend<'py> {
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent)]
    Class(PyRef<'py, PyIntervalClass>),
    #[pyo3(transparent)]
    Shape(PyRef<'py, PyChordShape>),
    #[pyo3(transparent)]
    Mode(PyRef<'py, PyMode>),
}

#[derive(IntoPyObject)]
pub enum PitchClassSum {
    Note(PyPitchClass),
    Chord(PyChord),
    Scale(PyScale),
}

#[derive(FromPyObject)]
pub enum PitchClassSubtrahend<'py> {
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent)]
    Class(PyRef<'py, PyIntervalClass>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
}

#[derive(IntoPyObject)]
pub enum PitchClassDifference {
    Note(PyPitchClass),
    Interval(PyIntervalClass),
}

#[pymethods]
impl PyPitchClass {
    /// A pitch class from text in the system's notation ("E♭", "Eb", "4", "5/4") or from
    /// coordinates.
    #[new]
    fn py_new(value: ValueInput, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| {
            let p: PitchClass<S> = match &value {
                ValueInput::Text(t) => t.parse().map_err(err)?,
                other => PitchClass::from_coordinates(&coordinates::<S>(other)?),
            };
            Ok(PyPitchClass::new(p))
        })
    }

    /// The class of the system's origin (C for note names).
    #[staticmethod]
    fn origin(system: &Bound<'_, PyAny>) -> PyResult<Self> {
        dispatch_id!(system_of(system)?, |S| Ok(PyPitchClass::new(
            PitchClass::<S>::origin()
        )))
    }

    /// The system this pitch class belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The lattice coordinates of the class's canonical member (its place on the line of fifths
    /// for note names).
    #[getter]
    fn coordinates<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        dispatch!(AnyPitchClass, &self.0, |p, S| coordinates_tuple(
            py,
            p.coordinates()
        ))
    }

    /// The pitch of this class in an octave (period): `C[4]` is C4.
    fn __getitem__(&self, octave: i64) -> PyPitch {
        dispatch!(AnyPitchClass, &self.0, |p, S| PyPitch::new(
            p.in_period(octave)
        ))
    }

    /// A pitch class is not a sequence; `C[4]` picks an octave.
    fn __iter__(&self) -> PyResult<()> {
        Err(PyTypeError::new_err(
            "a pitch class is not iterable; C[4] is the pitch C4",
        ))
    }

    fn __add__(&self, other: PitchClassAddend<'_>) -> PyResult<PitchClassSum> {
        dispatch!(AnyPitchClass, &self.0, |p, S| Ok(match &other {
            PitchClassAddend::Interval(i) =>
                PitchClassSum::Note(PyPitchClass::new(*p + *of::<S, _>(&i.0)?)),
            PitchClassAddend::Class(c) =>
                PitchClassSum::Note(PyPitchClass::new(*p + *of::<S, _>(&c.0)?)),
            PitchClassAddend::Shape(s) =>
                PitchClassSum::Chord(PyChord::new(*p + of::<S, _>(&s.0)?)),
            PitchClassAddend::Mode(m) => PitchClassSum::Scale(PyScale::new(*p + of::<S, _>(&m.0)?)),
        }))
    }

    fn __sub__(&self, other: PitchClassSubtrahend<'_>) -> PyResult<PitchClassDifference> {
        dispatch!(AnyPitchClass, &self.0, |p, S| Ok(match &other {
            PitchClassSubtrahend::Interval(i) =>
                PitchClassDifference::Note(PyPitchClass::new(*p - *of::<S, _>(&i.0)?)),
            PitchClassSubtrahend::Class(c) =>
                PitchClassDifference::Note(PyPitchClass::new(*p - *of::<S, _>(&c.0)?)),
            PitchClassSubtrahend::Note(q) =>
                PitchClassDifference::Interval(PyIntervalClass::new(*p - *of::<S, _>(&q.0)?)),
        }))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyPitchClass, &self.0, |p, S| p.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}
