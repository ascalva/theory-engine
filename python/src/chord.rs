//! ChordShape, PitchClassSet, Chord and SlashChord.

use crate::errors::{err, only_equal_divisions};
use crate::key::PyChordInKey;
use crate::pitch::{
    AnyIntervalClass, AnyPitchClass, IntervalLike, PyIntervalClass, PyPitchClass, compare, hash_of,
};
use crate::scale::PyScale;
use crate::systems::{HasSystem, SystemId, Variant, marker, of, shown, system_of};
use crate::transform::PyAffineMap;
use crate::tuning::{TuningArg, tuning_for};
use crate::voicing::{AnyVoicing, PyVoicing, PyVoicingRequest};
use pyo3::basic::CompareOp;
use pyo3::exceptions::PyIndexError;
use pyo3::prelude::*;
use pyo3::types::{PyIterator, PyList, PyType};
use std::cmp::Ordering;
use theory_engine::chord::{Chord, ChordShape, PitchClassSet, SlashChord, readings_of};
use theory_engine::geometry::{maximally_even_set, minimal_voice_leading};
use theory_engine::scale::scales_on_collection;
use theory_engine::symmetry::{
    Equivalence, is_transpositionally_symmetric, normal_form, reflections_fixing, stabilizer,
    transpositions_fixing,
};
use theory_engine::voicing::{voice_chord, voice_slash_chord};

any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyChordShape,
    ChordShape
);
any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyPitchClassSet,
    PitchClassSet
);
any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyChord,
    Chord
);
any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnySlashChord,
    SlashChord
);

/// Each item of a Python iterable, converted by `f`.
pub fn each<'py, T>(
    obj: &Bound<'py, PyAny>,
    mut f: impl FnMut(&Bound<'py, PyAny>) -> PyResult<T>,
) -> PyResult<Vec<T>> {
    let mut out = Vec::new();
    for item in obj.try_iter()? {
        out.push(f(&item?)?);
    }
    Ok(out)
}

/// The pitch classes of a Python iterable.
pub fn pitch_classes_of(obj: &Bound<'_, PyAny>) -> PyResult<Vec<AnyPitchClass>> {
    each(obj, |x| Ok(x.cast::<PyPitchClass>()?.get().0))
}

/// The interval classes of a Python iterable of intervals or interval classes.
pub fn interval_classes_of(obj: &Bound<'_, PyAny>) -> PyResult<Vec<AnyIntervalClass>> {
    each(obj, |x| Ok(x.extract::<IntervalLike<'_>>()?.class()))
}

/// The system of a list of values: the one named, or the first value's. Fails on an empty list
/// with no system, and on a list that mixes systems.
pub fn common_system<E: HasSystem>(
    items: &[E],
    system: Option<&Bound<'_, PyAny>>,
) -> PyResult<SystemId> {
    let id = match (system, items.first()) {
        (Some(s), _) => system_of(s)?,
        (None, Some(first)) => first.system(),
        (None, None) => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "nothing given: pass system= to say which system an empty value belongs to",
            ));
        }
    };
    if let Some(bad) = items.iter().find(|v| v.system() != id) {
        return Err(crate::errors::mismatch(id, bad.system()));
    }
    Ok(id)
}

/// The values of system `S` in a list already checked by `common_system`.
pub fn all_of<S: crate::systems::Sys, E: Variant<S>>(items: &[E]) -> PyResult<Vec<E::Inner>>
where
    E::Inner: Clone,
{
    items.iter().map(|x| of::<S, E>(x).cloned()).collect()
}

fn list_iterator<'py, T: IntoPyObject<'py>>(
    py: Python<'py>,
    items: Vec<T>,
) -> PyResult<Bound<'py, PyIterator>> {
    PyList::new(py, items)?.into_any().try_iter()
}

// ------------------------------------------------------------------ ChordShape

/// Interval classes above a root, in role order: the shape of a chord before it has a root.
/// `C + shape` is a chord. The order assigns roles (root, third, fifth, ...).
#[pyclass(name = "ChordShape", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyChordShape(pub AnyChordShape);

impl PyChordShape {
    pub fn new(x: impl Into<AnyChordShape>) -> Self {
        PyChordShape(x.into())
    }
}

#[pymethods]
impl PyChordShape {
    /// A shape from its tones above the root, in role order (intervals or interval classes).
    #[new]
    #[pyo3(signature = (tones, system = None))]
    fn py_new(tones: &Bound<'_, PyAny>, system: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let tones = interval_classes_of(tones)?;
        let id = common_system(&tones, system)?;
        dispatch_id!(id, |S| Ok(PyChordShape::new(
            ChordShape::<S>::from_intervals(all_of::<S, _>(&tones)?)
        )))
    }

    /// The system this shape belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The tones above the root, in role order.
    #[getter]
    fn tones(&self) -> Vec<PyIntervalClass> {
        dispatch!(AnyChordShape, &self.0, |s, S| s
            .tones()
            .iter()
            .map(|&t| PyIntervalClass::new(t))
            .collect())
    }

    /// The mirror image: every interval negated (a major triad's mirror is a minor triad hanging
    /// down from its root).
    #[getter]
    fn mirrored(&self) -> PyChordShape {
        dispatch!(AnyChordShape, &self.0, |s, S| PyChordShape::new(
            s.mirrored()
        ))
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyChordShape, &self.0, |s, S| s.len())
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        list_iterator(py, self.tones())
    }

    /// The shape with one more tone.
    fn __or__(&self, tone: IntervalLike<'_>) -> PyResult<PyChordShape> {
        let tone = tone.class();
        dispatch!(AnyChordShape, &self.0, |s, S| Ok(PyChordShape::new(
            s.clone() | *of::<S, _>(&tone)?
        )))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyChordShape, &self.0, |s, S| s.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

// ------------------------------------------------------------------ PitchClassSet

/// A set of pitch classes: notes with no root, bass or octave. A scale's collection is one.
/// Sets compare like Python sets (`<=` is subset) and combine with `|`, `&` and `-`; adding an
/// interval transposes them.
#[pyclass(name = "PitchClassSet", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyPitchClassSet(pub AnyPitchClassSet);

impl PyPitchClassSet {
    pub fn new(x: impl Into<AnyPitchClassSet>) -> Self {
        PyPitchClassSet(x.into())
    }
}

#[derive(FromPyObject)]
pub enum SetOperand<'py> {
    #[pyo3(transparent)]
    Set(PyRef<'py, PyPitchClassSet>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
}

#[derive(FromPyObject)]
pub enum SetSubtrahend<'py> {
    #[pyo3(transparent)]
    Set(PyRef<'py, PyPitchClassSet>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
    #[pyo3(transparent)]
    Interval(IntervalLike<'py>),
}

#[pymethods]
impl PyPitchClassSet {
    /// A set from its notes (duplicates collapse). An empty set needs `system=`.
    #[new]
    #[pyo3(signature = (notes = None, system = None))]
    fn py_new(
        notes: Option<&Bound<'_, PyAny>>,
        system: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let notes = match notes {
            Some(n) => pitch_classes_of(n)?,
            None => Vec::new(),
        };
        let id = common_system(&notes, system)?;
        dispatch_id!(id, |S| Ok(PyPitchClassSet::new(
            PitchClassSet::<S>::from_notes(all_of::<S, _>(&notes)?)
        )))
    }

    /// The Clough–Douthett maximally even set of `size` classes in an equal division, with the
    /// given mode index: in Edo12, size 7 and mode indices 0 to 6 run from locrian to lydian.
    #[staticmethod]
    fn maximally_even(size: i64, mode_index: i64, system: &Bound<'_, PyAny>) -> PyResult<Self> {
        if size <= 0 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "size must be positive",
            ));
        }
        dispatch_id_family!(
            edo,
            system_of(system)?,
            |S| Ok(PyPitchClassSet::new(maximally_even_set_of::<S>(
                size, mode_index
            ))),
            Err(only_equal_divisions("maximally_even"))
        )
    }

    /// The system this set belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The notes in display order (lifted into one period, ascending).
    #[getter]
    fn notes(&self) -> Vec<PyPitchClass> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| s
            .notes()
            .into_iter()
            .map(PyPitchClass::new)
            .collect())
    }

    /// Every chord symbol the vocabulary has for these notes (C6 and Am7 for one set).
    #[getter]
    fn symbols(&self) -> Vec<String> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| s.symbols())
    }

    /// Every rooted reading of the set with the given shapes, or with the vocabulary's chord
    /// qualities when none are given: {C E G A} reads as C6 and Am7.
    #[pyo3(signature = (shapes = None))]
    fn readings(&self, shapes: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<PyChord>> {
        let shapes: Option<Vec<AnyChordShape>> = match shapes {
            Some(obj) => Some(each(obj, |x| {
                Ok(x.cast::<PyChordShape>()?.get().0.clone())
            })?),
            None => None,
        };
        dispatch!(AnyPitchClassSet, &self.0, |s, S| {
            let shapes: Vec<ChordShape<S>> = match &shapes {
                Some(list) => all_of::<S, _>(list)?,
                None => <S as crate::systems::Sys>::vocabulary_shapes(),
            };
            Ok(readings_of(s, &shapes)
                .into_iter()
                .map(PyChord::new)
                .collect())
        })
    }

    /// Every reading of the set as a scale, one per possible tonic.
    fn scales(&self) -> Vec<PyScale> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| scales_on_collection(s)
            .into_iter()
            .map(PyScale::new)
            .collect())
    }

    /// The transpositions that map the set onto itself (the zero interval included).
    fn transpositions_fixing(&self) -> Vec<PyIntervalClass> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| transpositions_fixing(s)
            .into_iter()
            .map(PyIntervalClass::new)
            .collect())
    }

    /// The reflections that map the set onto itself.
    fn reflections_fixing(&self) -> Vec<PyAffineMap> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| reflections_fixing(s)
            .into_iter()
            .map(PyAffineMap::new)
            .collect())
    }

    /// Every transposition and reflection that fixes the set.
    fn stabilizer(&self) -> Vec<PyAffineMap> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| stabilizer(s)
            .into_iter()
            .map(PyAffineMap::new)
            .collect())
    }

    /// True when a nonzero transposition fixes the set (a mode of limited transposition).
    #[getter]
    fn is_symmetric(&self) -> bool {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| {
            is_transpositionally_symmetric(s)
        })
    }

    /// A canonical member of the set's class under transposition, or under transposition and
    /// reflection when `reflections` is true.
    #[pyo3(signature = (reflections = false))]
    fn normal_form(&self, reflections: bool) -> PyPitchClassSet {
        let equivalence = if reflections {
            Equivalence::TranspositionAndReflection
        } else {
            Equivalence::Transposition
        };
        dispatch!(AnyPitchClassSet, &self.0, |s, S| PyPitchClassSet::new(
            normal_form(s, equivalence)
        ))
    }

    /// Every transposition and reflection that sends this set onto `other`.
    fn maps_to(&self, other: PyRef<'_, PyPitchClassSet>) -> PyResult<Vec<PyAffineMap>> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| Ok(
            theory_engine::transform::affine_maps_between(s, of::<S, _>(&other.0)?)
                .into_iter()
                .map(PyAffineMap::new)
                .collect()
        ))
    }

    /// The smallest voice leading to `other` under a tuning (octave-free; the system's default
    /// tuning when none is given).
    #[pyo3(signature = (other, tuning = None))]
    fn voice_leading_to(
        &self,
        other: PyRef<'_, PyPitchClassSet>,
        tuning: Option<TuningArg<'_>>,
    ) -> PyResult<crate::geometry::PyVoiceLeading> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| {
            let t = tuning_for::<S>(tuning.as_ref())?;
            let vl = minimal_voice_leading(s, of::<S, _>(&other.0)?, &t).map_err(err)?;
            Ok(crate::geometry::PyVoiceLeading::from_core(vl))
        })
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| s.len())
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        list_iterator(py, self.notes())
    }

    /// Membership: anything but a pitch class of this system is not in the set.
    fn __contains__(&self, note: &Bound<'_, PyAny>) -> bool {
        let Ok(note) = note.cast::<PyPitchClass>() else {
            return false;
        };
        dispatch!(AnyPitchClassSet, &self.0, |s, S| {
            <AnyPitchClass as Variant<S>>::variant(&note.get().0).is_some_and(|p| s.contains(p))
        })
    }

    fn __or__(&self, other: SetOperand<'_>) -> PyResult<PyPitchClassSet> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| Ok(PyPitchClassSet::new(
            match &other {
                SetOperand::Set(o) => s | of::<S, _>(&o.0)?,
                SetOperand::Note(p) => s.clone() | *of::<S, _>(&p.0)?,
            }
        )))
    }

    fn __and__(&self, other: PyRef<'_, PyPitchClassSet>) -> PyResult<PyPitchClassSet> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| Ok(PyPitchClassSet::new(
            s & of::<S, _>(&other.0)?
        )))
    }

    /// Set difference with a set or a note; with an interval, transposition down.
    fn __sub__(&self, other: SetSubtrahend<'_>) -> PyResult<PyPitchClassSet> {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| Ok(PyPitchClassSet::new(
            match &other {
                SetSubtrahend::Set(o) => s - of::<S, _>(&o.0)?,
                SetSubtrahend::Note(p) => s.clone() - *of::<S, _>(&p.0)?,
                SetSubtrahend::Interval(i) => s - *of::<S, _>(&i.class())?,
            }
        )))
    }

    /// Transposition.
    fn __add__(&self, interval: IntervalLike<'_>) -> PyResult<PyPitchClassSet> {
        let i = interval.class();
        dispatch!(AnyPitchClassSet, &self.0, |s, S| Ok(PyPitchClassSet::new(
            s + *of::<S, _>(&i)?
        )))
    }

    /// Sets compare like Python sets: `==`, and `<=`, `<`, `>=`, `>` for subsets.
    fn __richcmp__(
        &self,
        py: Python<'_>,
        other: PyRef<'_, PyPitchClassSet>,
        op: CompareOp,
    ) -> Py<PyAny> {
        let ordering = dispatch!(AnyPitchClassSet, &self.0, |s, S| {
            <AnyPitchClassSet as Variant<S>>::variant(&other.0).map(|o| {
                if s == o {
                    Some(Ordering::Equal)
                } else if s.is_subset(o) {
                    Some(Ordering::Less)
                } else if o.is_subset(s) {
                    Some(Ordering::Greater)
                } else {
                    None
                }
            })
        });
        match ordering {
            // Same system, but neither contains the other: only `!=` holds.
            Some(None) => {
                let answer = matches!(op, CompareOp::Ne);
                pyo3::types::PyBool::new(py, answer)
                    .to_owned()
                    .into_any()
                    .unbind()
            }
            Some(Some(o)) => compare(py, Some(o), op),
            None => compare(py, None, op),
        }
    }

    fn __hash__(&self) -> u64 {
        hash_of(&self.0)
    }

    /// The chord symbols when the vocabulary has any, otherwise the notes.
    pub fn __str__(&self) -> String {
        dispatch!(AnyPitchClassSet, &self.0, |s, S| s.to_string())
    }

    /// The notes, in braces.
    pub fn __repr__(&self) -> String {
        shown(
            self.0.system(),
            dispatch!(AnyPitchClassSet, &self.0, |s, S| format!("{s:#}")),
        )
    }
}

fn maximally_even_set_of<S: EqualDivisionSize>(size: i64, mode_index: i64) -> PitchClassSet<S> {
    S::maximally_even(size, mode_index)
}

/// Equal divisions know their size at compile time; this reaches `maximally_even_set::<N>`.
pub trait EqualDivisionSize: theory_engine::System + Sized {
    fn maximally_even(size: i64, mode_index: i64) -> PitchClassSet<Self>;
}

impl<const N: i64> EqualDivisionSize for theory_engine::systems::EqualDivision<N> {
    fn maximally_even(size: i64, mode_index: i64) -> PitchClassSet<Self> {
        maximally_even_set::<N>(size, mode_index)
    }
}

// ------------------------------------------------------------------ Chord

/// A root and a shape: C6 and Am7 are different chords with the same notes. Two chords are equal
/// when they have the same root and the same notes. Transposing moves the root with the notes.
#[pyclass(name = "Chord", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyChord(pub AnyChord);

impl PyChord {
    pub fn new(x: impl Into<AnyChord>) -> Self {
        PyChord(x.into())
    }
}

#[derive(FromPyObject)]
pub enum ChordAddend<'py> {
    #[pyo3(transparent)]
    Interval(IntervalLike<'py>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
}

#[pymethods]
impl PyChord {
    /// The chord with this root and shape.
    #[new]
    fn py_new(root: PyRef<'_, PyPitchClass>, shape: PyRef<'_, PyChordShape>) -> PyResult<Self> {
        dispatch!(AnyPitchClass, &root.0, |r, S| Ok(PyChord::new(Chord::new(
            *r,
            of::<S, _>(&shape.0)?.clone()
        ))))
    }

    /// The system this chord belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The root.
    #[getter]
    fn root(&self) -> PyPitchClass {
        dispatch!(AnyChord, &self.0, |c, S| PyPitchClass::new(c.root()))
    }

    /// The shape: intervals above the root, in role order.
    #[getter]
    fn shape(&self) -> PyChordShape {
        dispatch!(AnyChord, &self.0, |c, S| PyChordShape::new(
            c.shape().clone()
        ))
    }

    /// The tones in role order (root, third, fifth, ...).
    #[getter]
    fn tones(&self) -> Vec<PyPitchClass> {
        dispatch!(AnyChord, &self.0, |c, S| c
            .tones()
            .into_iter()
            .map(PyPitchClass::new)
            .collect())
    }

    /// The notes with the root forgotten.
    #[getter]
    fn notes(&self) -> PyPitchClassSet {
        dispatch!(AnyChord, &self.0, |c, S| PyPitchClassSet::new(
            c.pitch_class_set()
        ))
    }

    /// The chord symbol for this root, if the vocabulary has one.
    #[getter]
    fn symbol(&self) -> Option<String> {
        dispatch!(AnyChord, &self.0, |c, S| c.symbol())
    }

    /// Every inversion, one per role, in role order.
    #[getter]
    fn inversions(&self) -> Vec<PySlashChord> {
        dispatch!(AnyChord, &self.0, |c, S| c
            .inversions()
            .into_iter()
            .map(PySlashChord::new)
            .collect())
    }

    /// The role of a note in the chord (0 is the root), or None when it is not a tone.
    fn role_of(&self, note: PyRef<'_, PyPitchClass>) -> PyResult<Option<usize>> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(
            c.role_of(*of::<S, _>(&note.0)?)
        ))
    }

    /// The chord with one more tone, given as an interval above the root.
    fn with_tone(&self, tone: IntervalLike<'_>) -> PyResult<PyChord> {
        let tone = tone.class();
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyChord::new(
            c.with_tone(*of::<S, _>(&tone)?)
        )))
    }

    /// The chord without the tone in `role` (the root stays the reference even if it is omitted).
    fn without_role(&self, role: usize) -> PyChord {
        dispatch!(AnyChord, &self.0, |c, S| PyChord::new(c.without_role(role)))
    }

    /// This chord over a bass note: a chord tone gives an inversion, another note a slash chord.
    fn over(&self, bass: PyRef<'_, PyPitchClass>) -> PyResult<PySlashChord> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(PySlashChord::new(
            c.over(*of::<S, _>(&bass.0)?)
        )))
    }

    /// The inversion with the tone of `role` in the bass: 0 is root position, 1 the first
    /// inversion.
    fn inversion(&self, role: usize) -> PyResult<PySlashChord> {
        dispatch!(AnyChord, &self.0, |c, S| c
            .inversion(role)
            .map(PySlashChord::new)
            .ok_or_else(|| PyIndexError::new_err(format!(
                "the chord has no role {role}"
            ))))
    }

    /// The chord read in a key: each tone's degree and alteration, and the numeral.
    fn in_key(&self, key: PyRef<'_, PyScale>) -> PyResult<PyChordInKey> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyChordInKey::new(
            c.in_key(of::<S, _>(&key.0)?)
        )))
    }

    /// A voicing of the chord: the cheapest pitches that meet the request, moving smoothly from
    /// `previous`. `bass` puts that role in the bass (an inversion); None leaves it free.
    #[pyo3(signature = (request, *, bass = None, previous = None, tuning = None))]
    fn voice(
        &self,
        request: PyRef<'_, PyVoicingRequest>,
        bass: Option<usize>,
        previous: Option<PyRef<'_, PyVoicing>>,
        tuning: Option<TuningArg<'_>>,
    ) -> PyResult<PyVoicing> {
        dispatch!(AnyChord, &self.0, |c, S| {
            let request = of::<S, _>(&request.0)?;
            let previous = match &previous {
                Some(v) => Some(of::<S, AnyVoicing>(&v.0)?),
                None => None,
            };
            let t = tuning_for::<S>(tuning.as_ref())?;
            Ok(PyVoicing::new(
                voice_chord(c, bass, request, previous, &t).map_err(err)?,
            ))
        })
    }

    fn __len__(&self) -> usize {
        dispatch!(AnyChord, &self.0, |c, S| c.tones().len())
    }

    fn __iter__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyIterator>> {
        list_iterator(py, self.tones())
    }

    /// Membership: anything but a tone of this chord is not in it.
    fn __contains__(&self, note: &Bound<'_, PyAny>) -> bool {
        let Ok(note) = note.cast::<PyPitchClass>() else {
            return false;
        };
        dispatch!(AnyChord, &self.0, |c, S| {
            <AnyPitchClass as Variant<S>>::variant(&note.get().0)
                .is_some_and(|p| c.role_of(*p).is_some())
        })
    }

    /// Transposition.
    fn __add__(&self, interval: IntervalLike<'_>) -> PyResult<PyChord> {
        let i = interval.class();
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyChord::new(
            c + *of::<S, _>(&i)?
        )))
    }

    /// Transposition down by an interval, or a note omitted.
    fn __sub__(&self, other: ChordAddend<'_>) -> PyResult<PyChord> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyChord::new(match &other {
            ChordAddend::Interval(i) => c - *of::<S, _>(&i.class())?,
            ChordAddend::Note(p) => c.clone() - *of::<S, _>(&p.0)?,
        })))
    }

    /// One more tone: an interval above the root, or a note.
    fn __or__(&self, other: ChordAddend<'_>) -> PyResult<PyChord> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyChord::new(match &other {
            ChordAddend::Interval(i) => c.clone() | *of::<S, _>(&i.class())?,
            ChordAddend::Note(p) => c.clone() | *of::<S, _>(&p.0)?,
        })))
    }

    /// The common tones of two chords.
    fn __and__(&self, other: PyRef<'_, PyChord>) -> PyResult<PyPitchClassSet> {
        dispatch!(AnyChord, &self.0, |c, S| Ok(PyPitchClassSet::new(
            c & of::<S, _>(&other.0)?
        )))
    }

    /// `chord / note` is the chord over that bass: C/E.
    fn __truediv__(&self, bass: PyRef<'_, PyPitchClass>) -> PyResult<PySlashChord> {
        self.over(bass)
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyChord, &self.0, |c, S| c.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

// ------------------------------------------------------------------ SlashChord

/// A chord over a bass note. With a chord tone in the bass this is an inversion (C/E); with
/// another note, a slash chord (C/D).
#[pyclass(name = "SlashChord", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PySlashChord(pub AnySlashChord);

impl PySlashChord {
    pub fn new(x: impl Into<AnySlashChord>) -> Self {
        PySlashChord(x.into())
    }
}

#[pymethods]
impl PySlashChord {
    /// The chord over this bass.
    #[new]
    fn py_new(chord: PyRef<'_, PyChord>, bass: PyRef<'_, PyPitchClass>) -> PyResult<Self> {
        chord.over(bass)
    }

    /// The system this chord belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The chord with the bass forgotten.
    #[getter]
    fn chord(&self) -> PyChord {
        dispatch!(AnySlashChord, &self.0, |c, S| PyChord::new(
            c.chord().clone()
        ))
    }

    /// The bass note.
    #[getter]
    fn bass(&self) -> PyPitchClass {
        dispatch!(AnySlashChord, &self.0, |c, S| PyPitchClass::new(c.bass()))
    }

    /// The role in the bass (0 is root position), or None when the bass is not a chord tone.
    #[getter]
    fn inversion(&self) -> Option<usize> {
        dispatch!(AnySlashChord, &self.0, |c, S| c.inversion())
    }

    /// The notes, bass included.
    #[getter]
    fn notes(&self) -> PyPitchClassSet {
        dispatch!(AnySlashChord, &self.0, |c, S| PyPitchClassSet::new(
            c.pitch_class_set()
        ))
    }

    /// A voicing with this bass as its lowest pitch.
    #[pyo3(signature = (request, *, previous = None, tuning = None))]
    fn voice(
        &self,
        request: PyRef<'_, PyVoicingRequest>,
        previous: Option<PyRef<'_, PyVoicing>>,
        tuning: Option<TuningArg<'_>>,
    ) -> PyResult<PyVoicing> {
        dispatch!(AnySlashChord, &self.0, |c, S| {
            let request = of::<S, _>(&request.0)?;
            let previous = match &previous {
                Some(v) => Some(of::<S, AnyVoicing>(&v.0)?),
                None => None,
            };
            let t = tuning_for::<S>(tuning.as_ref())?;
            Ok(PyVoicing::new(
                voice_slash_chord(c, request, previous, &t).map_err(err)?,
            ))
        })
    }

    /// Transposition.
    fn __add__(&self, interval: IntervalLike<'_>) -> PyResult<PySlashChord> {
        let i = interval.class();
        dispatch!(AnySlashChord, &self.0, |c, S| Ok(PySlashChord::new(
            c + *of::<S, _>(&i)?
        )))
    }

    fn __sub__(&self, interval: IntervalLike<'_>) -> PyResult<PySlashChord> {
        let i = interval.class();
        dispatch!(AnySlashChord, &self.0, |c, S| Ok(PySlashChord::new(
            c - *of::<S, _>(&i)?
        )))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnySlashChord, &self.0, |c, S| c.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}
