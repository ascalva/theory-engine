//! Mode, Scale, Degree, StepShape, RomanNumeral and Modulation.

use crate::chord::{
    AnyChordShape, PyChord, PyChordShape, PyPitchClassSet, all_of, common_system, each,
};
use crate::errors::{err, only_note_names};
use crate::key::{PyContextPolicy, PyPlacement};
use crate::pitch::{
    AnyInterval, AnyPitchClass, IntervalLike, PyInterval, PyIntervalClass, PyPitch, PyPitchClass,
};
use crate::systems::{HasSystem, Sys, marker, of, shown};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyIterator, PyList, PyType};
use theory_engine::context::{ChordRequest, place_chord};
use theory_engine::scale::{
    Mode, RomanNumeral, Scale, ScaleDegree, ScaleStepShape, modulation_between, pivot_chords,
};

any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyMode,
    Mode
);
any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyScale,
    Scale
);

// ------------------------------------------------------------------ Mode

/// Intervals above a tonic, within one period, starting at the unison and increasing: the shape
/// of a scale before it has a tonic. `C + mode` is a scale.
#[pyclass(name = "Mode", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyMode(pub AnyMode);

impl PyMode {
    pub fn new(x: impl Into<AnyMode>) -> Self {
        PyMode(x.into())
    }
}

#[pymethods]
impl PyMode {
    /// A mode from its intervals above the tonic: the unison first, then increasing, all within
    /// one period.
    #[new]
    #[pyo3(signature = (intervals, system = None))]
    fn py_new(intervals: &Bound<'_, PyAny>, system: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let intervals: Vec<AnyInterval> = each(intervals, |x| Ok(x.cast::<PyInterval>()?.get().0))?;
        let id = common_system(&intervals, system)?;
        dispatch_id!(id, |S| Ok(PyMode::new(
            Mode::<S>::from_intervals(all_of::<S, _>(&intervals)?).map_err(err)?
        )))
    }

    /// The system this mode belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The intervals above the tonic, one per degree.
    #[getter]
    fn intervals(&self) -> Vec<PyInterval> {
        dispatch!(AnyMode, &self.0, |m, S| m
            .intervals_above_tonic()
            .iter()
            .map(|&i| PyInterval::new(i))
            .collect())
    }

    /// The vocabulary's name for the mode, if it has one.
    #[getter]
    fn name(&self) -> Option<String> {
        dispatch!(AnyMode, &self.0, |m, S| {
            let vectors: Vec<_> = m
                .intervals_above_tonic()
                .iter()
                .map(|i| i.vector())
                .collect();
            <S as theory_engine::System>::mode_name(&vectors)
        })
    }

    /// The interval from the tonic to a degree (any degree, crossing periods).
    fn interval_to(&self, degree: PyRef<'_, PyDegree>) -> PyInterval {
        dispatch!(AnyMode, &self.0, |m, S| PyInterval::new(
            m.interval_to_degree(degree.0)
        ))
    }

    /// The mode that starts on a degree of this one (ionian rotated to II is dorian).
    fn rotate(&self, degree: PyRef<'_, PyDegree>) -> PyMode {
        dispatch!(AnyMode, &self.0, |m, S| PyMode::new(m.rotated_to(degree.0)))
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyMode, &self.0, |m, S| m.len())
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyMode, &self.0, |m, S| m.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

// ------------------------------------------------------------------ Scale

/// A tonic and a mode, read as a map from degrees to notes: `c_major(II)` is D and
/// `c_major(II + triad)` is Dm. C ionian and D dorian share their notes (their collection) but
/// are different scales; moving between them is a modulation.
#[pyclass(name = "Scale", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyScale(pub AnyScale);

impl PyScale {
    pub fn new(x: impl Into<AnyScale>) -> Self {
        PyScale(x.into())
    }
}

#[derive(FromPyObject)]
pub enum ScaleArgument<'py> {
    #[pyo3(transparent)]
    Degree(PyRef<'py, PyDegree>),
    #[pyo3(transparent)]
    Numeral(PyRef<'py, PyRomanNumeral>),
}

#[derive(IntoPyObject)]
pub enum ScaleImage {
    Note(PyPitchClass),
    Chord(PyChord),
}

/// What kind of chord `place` asks for.
#[derive(FromPyObject)]
pub enum ChordKind<'py> {
    #[pyo3(transparent, annotation = "StepShape")]
    Steps(PyRef<'py, PyStepShape>),
    #[pyo3(transparent, annotation = "ChordShape")]
    Shape(PyRef<'py, PyChordShape>),
}

#[pymethods]
impl PyScale {
    /// The scale with this tonic and mode.
    #[new]
    fn py_new(tonic: PyRef<'_, PyPitchClass>, mode: PyRef<'_, PyMode>) -> PyResult<Self> {
        dispatch!(AnyPitchClass, &tonic.0, |t, S| Ok(PyScale::new(
            Scale::new(*t, of::<S, _>(&mode.0)?.clone())
        )))
    }

    /// The reading of a collection with the given tonic: its notes ordered by size above it.
    #[staticmethod]
    fn from_collection(
        tonic: PyRef<'_, PyPitchClass>,
        collection: PyRef<'_, PyPitchClassSet>,
    ) -> PyResult<Self> {
        dispatch!(AnyPitchClass, &tonic.0, |t, S| Ok(PyScale::new(
            Scale::from_collection(*t, of::<S, _>(&collection.0)?).map_err(err)?
        )))
    }

    /// The system this scale belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The tonic.
    #[getter]
    fn tonic(&self) -> PyPitchClass {
        dispatch!(AnyScale, &self.0, |s, S| PyPitchClass::new(s.tonic()))
    }

    /// The mode.
    #[getter]
    fn mode(&self) -> PyMode {
        dispatch!(AnyScale, &self.0, |s, S| PyMode::new(s.mode().clone()))
    }

    /// The notes of one period, in degree order.
    #[getter]
    fn notes(&self) -> Vec<PyPitchClass> {
        dispatch!(AnyScale, &self.0, |s, S| s
            .notes()
            .into_iter()
            .map(PyPitchClass::new)
            .collect())
    }

    /// The notes with the tonic forgotten (equal for C ionian and D dorian).
    #[getter]
    fn collection(&self) -> PyPitchClassSet {
        dispatch!(AnyScale, &self.0, |s, S| PyPitchClassSet::new(
            s.collection()
        ))
    }

    /// Every scale on this scale's collection, one per degree, starting with this one.
    #[getter]
    fn rotations(&self) -> Vec<PyScale> {
        dispatch!(AnyScale, &self.0, |s, S| s
            .rotations()
            .into_iter()
            .map(PyScale::new)
            .collect())
    }

    /// The note on a degree.
    fn note(&self, degree: PyRef<'_, PyDegree>) -> PyPitchClass {
        dispatch!(AnyScale, &self.0, |s, S| PyPitchClass::new(
            s.note_at(degree.0)
        ))
    }

    /// The pitch on a degree, with the tonic placed in the given octave (period).
    fn pitch(&self, degree: PyRef<'_, PyDegree>, octave: i64) -> PyPitch {
        dispatch!(AnyScale, &self.0, |s, S| PyPitch::new(
            s.pitch_at(degree.0, octave)
        ))
    }

    /// The chord a Roman numeral names in this scale, rooted on the numeral's degree.
    fn chord(&self, numeral: PyRef<'_, PyRomanNumeral>) -> PyChord {
        dispatch!(AnyScale, &self.0, |s, S| PyChord::new(
            s.chord_of(&numeral.0)
        ))
    }

    /// The scale as a map: a degree gives its note, a numeral its chord.
    fn __call__(&self, x: ScaleArgument<'_>) -> ScaleImage {
        match x {
            ScaleArgument::Degree(d) => ScaleImage::Note(self.note(d)),
            ScaleArgument::Numeral(n) => ScaleImage::Chord(self.chord(n)),
        }
    }

    /// The degree that carries a note, or None when the note is not in the scale.
    fn degree_of(&self, note: PyRef<'_, PyPitchClass>) -> PyResult<Option<PyDegree>> {
        dispatch!(AnyScale, &self.0, |s, S| Ok(s
            .degree_of(*of::<S, _>(&note.0)?)
            .map(PyDegree)))
    }

    /// Read a chord back as a Roman numeral with one of the step shapes, or None.
    fn numeral_of(
        &self,
        chord: PyRef<'_, PyChord>,
        shapes: &Bound<'_, PyAny>,
    ) -> PyResult<Option<PyRomanNumeral>> {
        let shapes: Vec<ScaleStepShape> =
            each(shapes, |x| Ok(x.cast::<PyStepShape>()?.get().0.clone()))?;
        dispatch!(AnyScale, &self.0, |s, S| Ok(s
            .roman_numeral_of(of::<S, _>(&chord.0)?, &shapes)
            .map(PyRomanNumeral)))
    }

    /// The same notes from another tonic: C ionian rotated to II is D dorian.
    fn rotate(&self, degree: PyRef<'_, PyDegree>) -> PyScale {
        dispatch!(AnyScale, &self.0, |s, S| PyScale::new(
            s.rotated_to(degree.0)
        ))
    }

    /// The same tonic with another mode: C ionian to C aeolian.
    fn parallel(&self, mode: PyRef<'_, PyMode>) -> PyResult<PyScale> {
        dispatch!(AnyScale, &self.0, |s, S| Ok(PyScale::new(
            s.parallel(of::<S, _>(&mode.0)?)
        )))
    }

    /// The scale whose tonic is a degree of this one, in the given mode (this scale's own mode when
    /// none is given). Applied chords come from it: `c_major.tonicize(V)(V + seventh)` is D7.
    #[pyo3(signature = (degree, mode = None))]
    fn tonicize(
        &self,
        degree: PyRef<'_, PyDegree>,
        mode: Option<PyRef<'_, PyMode>>,
    ) -> PyResult<PyScale> {
        dispatch!(AnyScale, &self.0, |s, S| {
            let mode = match &mode {
                Some(m) => of::<S, _>(&m.0)?.clone(),
                None => s.mode().clone(),
            };
            Ok(PyScale::new(s.tonicized_at(degree.0, &mode)))
        })
    }

    /// What changes from this scale to another: the tonic's motion, and the notes kept, left and
    /// entered.
    fn modulation_to(&self, other: PyRef<'_, PyScale>) -> PyResult<PyModulation> {
        dispatch!(AnyScale, &self.0, |s, S| {
            let m = modulation_between(s, of::<S, _>(&other.0)?);
            Ok(PyModulation {
                tonic_motion: PyIntervalClass::new(m.tonic_motion),
                kept: PyPitchClassSet::new(m.kept),
                left: PyPitchClassSet::new(m.left),
                entered: PyPitchClassSet::new(m.entered),
            })
        })
    }

    /// Chords built (with one of the step shapes) in both scales, each with its numeral in this
    /// scale and in the other.
    fn pivot_chords(
        &self,
        other: PyRef<'_, PyScale>,
        shapes: &Bound<'_, PyAny>,
    ) -> PyResult<Vec<(PyRomanNumeral, PyRomanNumeral, PyChord)>> {
        let shapes: Vec<ScaleStepShape> =
            each(shapes, |x| Ok(x.cast::<PyStepShape>()?.get().0.clone()))?;
        dispatch!(AnyScale, &self.0, |s, S| Ok(pivot_chords(
            s,
            of::<S, _>(&other.0)?,
            &shapes
        )
        .into_iter()
        .map(|(a, b, c)| (PyRomanNumeral(a), PyRomanNumeral(b), PyChord::new(c)))
        .collect()))
    }

    /// Place a chord on a root (or on any of several roots, such as the spellings of one key):
    /// the chord this scale builds there with the step shape, or the exact chord shape. When it
    /// does not fit, the policy's contexts (borrowing, applied chords, modulation) are tried.
    /// Every placement comes back with its cost, cheapest first. The note-name vocabulary's
    /// standard policy is used when none is given.
    #[pyo3(signature = (roots, kind, policy = None))]
    fn place(
        &self,
        roots: &Bound<'_, PyAny>,
        kind: ChordKind<'_>,
        policy: Option<PyRef<'_, PyContextPolicy>>,
    ) -> PyResult<Vec<PyPlacement>> {
        let roots: Vec<AnyPitchClass> = match roots.cast::<PyPitchClass>() {
            Ok(one) => vec![one.get().0],
            Err(_) => each(roots, |x| Ok(x.cast::<PyPitchClass>()?.get().0))?,
        };
        let shape: Option<AnyChordShape> = match &kind {
            ChordKind::Shape(s) => Some(s.0.clone()),
            ChordKind::Steps(_) => None,
        };
        dispatch!(AnyScale, &self.0, |s, S| {
            let roots = all_of::<S, _>(&roots)?;
            let request = match (&kind, &shape) {
                (ChordKind::Steps(steps), _) => ChordRequest::OnDegree(steps.0.clone()),
                (_, Some(shape)) => ChordRequest::WithShape(of::<S, _>(shape)?.clone()),
                (_, None) => unreachable!("a shape request has a shape"),
            };
            let policy = match &policy {
                Some(p) => of::<S, _>(&p.0)?.clone(),
                None => <S as Sys>::standard_policy().ok_or_else(|| {
                    PyValueError::new_err(format!(
                        "{} has no standard context policy; pass policy=",
                        S::ID.python_name()
                    ))
                })?,
            };
            Ok(place_chord(s, &roots, &request, &policy)
                .into_iter()
                .map(PyPlacement::from_core)
                .collect())
        })
    }

    /// The spellings of a MIDI note number nearest first to this key on the line of fifths
    /// (note names only).
    fn spellings(&self, midi: u8) -> PyResult<Vec<PyPitch>> {
        match &self.0 {
            AnyScale::NoteNames(s) => Ok(theory_engine::vocab::note_names::spellings_of_midi_note(
                midi, s,
            )
            .into_iter()
            .map(PyPitch::new)
            .collect()),
            _ => Err(only_note_names("spellings")),
        }
    }

    /// The nearest spelling of a MIDI note number in this key (note names only).
    fn spell(&self, midi: u8) -> PyResult<PyPitch> {
        match &self.0 {
            AnyScale::NoteNames(s) => Ok(PyPitch::new(
                theory_engine::vocab::note_names::spell_midi_note(midi, s),
            )),
            _ => Err(only_note_names("spell")),
        }
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyScale, &self.0, |s, S| s.len())
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        PyList::new(py, self.notes())?.into_any().try_iter()
    }

    /// Membership: anything but a note of this scale is not in it.
    fn __contains__(&self, note: &Bound<'_, PyAny>) -> bool {
        let Ok(note) = note.cast::<PyPitchClass>() else {
            return false;
        };
        dispatch!(AnyScale, &self.0, |s, S| {
            <AnyPitchClass as crate::systems::Variant<S>>::variant(&note.get().0)
                .is_some_and(|p| s.degree_of(*p).is_some())
        })
    }

    /// Transposition: the same mode on a moved tonic.
    fn __add__(&self, interval: IntervalLike<'_>) -> PyResult<PyScale> {
        let i = interval.class();
        dispatch!(AnyScale, &self.0, |s, S| Ok(PyScale::new(
            s + *of::<S, _>(&i)?
        )))
    }

    fn __sub__(&self, interval: IntervalLike<'_>) -> PyResult<PyScale> {
        let i = interval.class();
        dispatch!(AnyScale, &self.0, |s, S| Ok(PyScale::new(
            s.clone() - *of::<S, _>(&i)?
        )))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyScale, &self.0, |s, S| s.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

/// What a change of scale keeps and changes.
#[pyclass(name = "Modulation", module = "theory", frozen, get_all, generic)]
pub struct PyModulation {
    /// How far the tonic moves.
    pub tonic_motion: PyIntervalClass,
    /// Notes in both scales.
    pub kept: PyPitchClassSet,
    /// Notes only in the first scale.
    pub left: PyPitchClassSet,
    /// Notes only in the second scale.
    pub entered: PyPitchClassSet,
}

#[pymethods]
impl PyModulation {
    pub fn __repr__(&self) -> String {
        format!(
            "Modulation(tonic_motion={}, kept={}, left={}, entered={})",
            self.tonic_motion.__repr__(),
            self.kept.__repr__(),
            self.left.__repr__(),
            self.entered.__repr__()
        )
    }
}

// ------------------------------------------------------------------ Degree

/// A scale degree, counted from the tonic. Musicians number degrees from 1 (`Degree(1)` is the
/// tonic, printed I); in an n-note scale degree k + n is degree k one period up. Degree + int is
/// a degree; degree + step shape is a Roman numeral.
#[pyclass(name = "Degree", module = "theory", frozen, eq, hash, ord)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PyDegree(pub ScaleDegree);

#[derive(FromPyObject)]
pub enum DegreeAddend<'py> {
    #[pyo3(transparent)]
    Steps(i64),
    #[pyo3(transparent)]
    Shape(PyRef<'py, PyStepShape>),
}

#[derive(IntoPyObject)]
pub enum DegreeSum {
    Degree(PyDegree),
    Numeral(PyRomanNumeral),
}

#[derive(FromPyObject)]
pub enum DegreeSubtrahend<'py> {
    #[pyo3(transparent)]
    Steps(i64),
    #[pyo3(transparent)]
    Degree(PyRef<'py, PyDegree>),
}

#[derive(IntoPyObject)]
pub enum DegreeDifference {
    Degree(PyDegree),
    Steps(i64),
}

#[pymethods]
impl PyDegree {
    /// The degree in musicians' numbering: 1 is the tonic.
    #[new]
    fn py_new(ordinal: i64) -> PyResult<Self> {
        if ordinal < 1 {
            return Err(PyValueError::new_err(
                "ordinals start at 1 (the tonic); use Degree.from_index for degrees below it",
            ));
        }
        Ok(PyDegree(ScaleDegree::from_ordinal(ordinal)))
    }

    /// The degree k steps above the tonic (0 is the tonic; negative is below it).
    #[staticmethod]
    fn from_index(k: i64) -> Self {
        PyDegree(ScaleDegree::from_index(k))
    }

    /// Steps above the tonic.
    #[getter]
    fn index(&self) -> i64 {
        self.0.index()
    }

    /// Musicians' number: 1 for the tonic.
    #[getter]
    fn ordinal(&self) -> i64 {
        self.0.index() + 1
    }

    fn __add__(&self, other: DegreeAddend<'_>) -> DegreeSum {
        match other {
            DegreeAddend::Steps(n) => DegreeSum::Degree(PyDegree(self.0 + n)),
            DegreeAddend::Shape(s) => DegreeSum::Numeral(PyRomanNumeral(self.0 + &s.0)),
        }
    }

    fn __sub__(&self, other: DegreeSubtrahend<'_>) -> DegreeDifference {
        match other {
            DegreeSubtrahend::Steps(n) => DegreeDifference::Degree(PyDegree(self.0 - n)),
            DegreeSubtrahend::Degree(d) => DegreeDifference::Steps(self.0 - d.0),
        }
    }

    pub fn __str__(&self) -> String {
        self.0.to_string()
    }

    pub fn __repr__(&self) -> String {
        self.__str__()
    }
}

// ------------------------------------------------------------------ StepShape

/// Scale steps above a root degree: a triad of every other degree is (0, 2, 4) in any scale.
/// Degree + step shape is a Roman numeral. The label only affects printing.
#[pyclass(name = "StepShape", module = "theory", frozen, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyStepShape(pub ScaleStepShape);

#[pymethods]
impl PyStepShape {
    /// A step shape from its steps above the root degree, with an optional label (the suffix
    /// printed after the numeral, such as "7").
    #[new]
    #[pyo3(signature = (steps, label = None))]
    fn py_new(steps: Vec<i64>, label: Option<&str>) -> Self {
        PyStepShape(match label {
            Some(l) => ScaleStepShape::labeled(l, steps),
            None => ScaleStepShape::from_steps(steps),
        })
    }

    /// `count` tones, each `step` scale steps above the last: stack(3, 2) is (0, 2, 4).
    #[staticmethod]
    fn stack(count: usize, step: i64) -> Self {
        PyStepShape(ScaleStepShape::stack(count, step))
    }

    /// The steps above the root degree.
    #[getter]
    fn steps(&self) -> Vec<i64> {
        self.0.steps().to_vec()
    }

    fn __len__(&self) -> usize {
        self.0.steps().len()
    }

    pub fn __repr__(&self) -> String {
        format!("StepShape({:?})", self.0.steps())
    }
}

// ------------------------------------------------------------------ RomanNumeral

/// A step shape placed on a degree: II + triad. It belongs to no key until a scale realizes it:
/// `scale(numeral)` is the chord.
#[pyclass(name = "RomanNumeral", module = "theory", frozen, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyRomanNumeral(pub RomanNumeral);

#[pymethods]
impl PyRomanNumeral {
    /// The numeral with this root degree and step shape.
    #[new]
    fn py_new(root: PyRef<'_, PyDegree>, shape: PyRef<'_, PyStepShape>) -> Self {
        PyRomanNumeral(RomanNumeral::new(root.0, shape.0.clone()))
    }

    /// The root degree.
    #[getter]
    fn root(&self) -> PyDegree {
        PyDegree(self.0.root())
    }

    /// The step shape.
    #[getter]
    fn shape(&self) -> PyStepShape {
        PyStepShape(self.0.shape().clone())
    }

    /// The degrees it occupies, in role order.
    #[getter]
    fn degrees(&self) -> Vec<PyDegree> {
        self.0.degrees().into_iter().map(PyDegree).collect()
    }

    /// Move the numeral along the scale.
    fn __add__(&self, steps: i64) -> PyRomanNumeral {
        PyRomanNumeral(&self.0 + steps)
    }

    fn __sub__(&self, steps: i64) -> PyRomanNumeral {
        PyRomanNumeral(&self.0 + -steps)
    }

    pub fn __str__(&self) -> String {
        self.0.to_string()
    }

    pub fn __repr__(&self) -> String {
        self.__str__()
    }
}
