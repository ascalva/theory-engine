//! ChordInKey, ToneInKey, and placing chords in keys (ContextPolicy, Placement, ContextChange).

use crate::chord::{AnyChord, PyChord, PyPitchClassSet, each};
use crate::errors::only_note_names;
use crate::pitch::{AnyIntervalClass, IntervalLike, PyIntervalClass, PyPitchClass};
use crate::scale::{AnyMode, PyDegree, PyMode, PyRomanNumeral, PyScale};
use crate::systems::{HasSystem, marker, of, shown};
use pyo3::prelude::*;
use pyo3::types::PyType;
use theory_engine::chord_in_key::{ChordInKey, ToneInKey};
use theory_engine::context::{ContextChange, ContextPolicy, Placement};
use theory_engine::vocab::note_names::{degree_text, roman_numeral_text};

any_enum!(
    #[derive(Clone, PartialEq, Eq, Hash)]
    AnyChordInKey,
    ChordInKey
);
any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyToneInKey,
    ToneInKey
);
any_enum!(
    #[derive(Clone)]
    AnyContextPolicy,
    ContextPolicy
);

/// A chord read in a key. Every tone knows the degree it is written on and its alteration from
/// that degree (zero in the key); a diatonic chord has a numeral. Three ways to move it to
/// another key: `reread` (the same notes, new labels), `transfer` (the same degrees in the new
/// key), and the projections `snapped` and `diatonic_part`.
#[pyclass(name = "ChordInKey", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyChordInKey(pub AnyChordInKey);

impl PyChordInKey {
    pub fn new(x: impl Into<AnyChordInKey>) -> Self {
        PyChordInKey(x.into())
    }
}

#[pymethods]
impl PyChordInKey {
    /// The chord read in this key.
    #[new]
    fn py_new(chord: PyRef<'_, PyChord>, key: PyRef<'_, PyScale>) -> PyResult<Self> {
        dispatch!(AnyChord, &chord.0, |c, S| Ok(PyChordInKey::new(
            ChordInKey::new(c.clone(), of::<S, _>(&key.0)?.clone())
        )))
    }

    /// The system this value belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The chord.
    #[getter]
    fn chord(&self) -> PyChord {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyChord::new(
            c.chord().clone()
        ))
    }

    /// The key.
    #[getter]
    fn key(&self) -> PyScale {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyScale::new(c.key().clone()))
    }

    /// Where the root sits in the key.
    #[getter]
    fn root(&self) -> PyToneInKey {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyToneInKey::new(c.root()))
    }

    /// Every tone in role order, with its degree and alteration.
    #[getter]
    fn tones(&self) -> Vec<PyToneInKey> {
        dispatch!(AnyChordInKey, &self.0, |c, S| c
            .tones()
            .into_iter()
            .map(PyToneInKey::new)
            .collect())
    }

    /// True when every tone, and the root, is in the key.
    #[getter]
    fn is_diatonic(&self) -> bool {
        dispatch!(AnyChordInKey, &self.0, |c, S| c.is_diatonic())
    }

    /// The tones that are in the key.
    #[getter]
    fn notes_in_key(&self) -> PyPitchClassSet {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyPitchClassSet::new(
            c.in_key()
        ))
    }

    /// The tones that are not in the key.
    #[getter]
    fn notes_out_of_key(&self) -> PyPitchClassSet {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyPitchClassSet::new(
            c.out_of_key()
        ))
    }

    /// The Roman numeral when the chord is diatonic: the root's degree and each tone's steps
    /// above it. None otherwise.
    #[getter]
    fn numeral(&self) -> Option<PyRomanNumeral> {
        dispatch!(AnyChordInKey, &self.0, |c, S| c
            .numeral()
            .map(PyRomanNumeral))
    }

    /// The numeral as musicians write it: ii7, ♭VI, V7, viiø7 (note names only). Altered
    /// degrees carry their accidental and the case follows the third.
    #[getter]
    fn symbol(&self) -> PyResult<String> {
        match &self.0 {
            AnyChordInKey::NoteNames(c) => Ok(roman_numeral_text(c)),
            _ => Err(only_note_names("symbol")),
        }
    }

    /// The same notes read in another key: only the labels change (Am is vi in C and ii in G).
    fn reread(&self, key: PyRef<'_, PyScale>) -> PyResult<PyChordInKey> {
        dispatch!(AnyChordInKey, &self.0, |c, S| Ok(PyChordInKey::new(
            c.reread(of::<S, _>(&key.0)?)
        )))
    }

    /// The same degrees and alterations realized in another key: ii in C becomes ii in E♭.
    fn transfer(&self, key: PyRef<'_, PyScale>) -> PyResult<PyChordInKey> {
        dispatch!(AnyChordInKey, &self.0, |c, S| Ok(PyChordInKey::new(
            c.transfer(of::<S, _>(&key.0)?)
        )))
    }

    /// Each altered tone moved to the key's note on its degree (E7 in C snaps to Em7).
    fn snapped(&self) -> PyChordInKey {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyChordInKey::new(
            c.snapped()
        ))
    }

    /// The chord without its altered tones.
    fn diatonic_part(&self) -> PyChordInKey {
        dispatch!(AnyChordInKey, &self.0, |c, S| PyChordInKey::new(
            c.diatonic_part()
        ))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyChordInKey, &self.0, |c, S| c.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

/// How one tone sits in a key: its degree, and its alteration from that degree.
#[pyclass(name = "ToneInKey", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyToneInKey(pub AnyToneInKey);

impl PyToneInKey {
    pub fn new(x: impl Into<AnyToneInKey>) -> Self {
        PyToneInKey(x.into())
    }
}

#[pymethods]
impl PyToneInKey {
    /// The system this value belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The note.
    #[getter]
    fn note(&self) -> PyPitchClass {
        dispatch!(AnyToneInKey, &self.0, |t, S| PyPitchClass::new(
            t.pitch_class
        ))
    }

    /// Its role in the chord (0 is the root), or None (the root of a rootless chord).
    #[getter]
    fn role(&self) -> Option<usize> {
        dispatch!(AnyToneInKey, &self.0, |t, S| t.role)
    }

    /// The key's degree it is written on.
    #[getter]
    fn degree(&self) -> PyDegree {
        dispatch!(AnyToneInKey, &self.0, |t, S| PyDegree(t.degree))
    }

    /// Its distance from the key's note on that degree: zero in the key.
    #[getter]
    fn alteration(&self) -> PyIntervalClass {
        dispatch!(AnyToneInKey, &self.0, |t, S| PyIntervalClass::new(
            t.alteration
        ))
    }

    /// True when the note is in the key.
    #[getter]
    fn in_key(&self) -> bool {
        dispatch!(AnyToneInKey, &self.0, |t, S| t.in_key())
    }

    /// The degree as musicians write it: 3, ♭6, ♯4 (note names only).
    #[getter]
    fn symbol(&self) -> PyResult<String> {
        match &self.0 {
            AnyToneInKey::NoteNames(t) => Ok(degree_text(t)),
            _ => Err(only_note_names("symbol")),
        }
    }

    pub fn __repr__(&self) -> String {
        shown(
            self.0.system(),
            dispatch!(AnyToneInKey, &self.0, |t, S| format!("{t:?}")),
        )
    }
}

// ------------------------------------------------------------------ placement

/// Which contexts `Scale.place` tries when a chord does not fit the key, and what each costs.
#[pyclass(name = "ContextPolicy", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyContextPolicy(pub AnyContextPolicy);

#[pymethods]
impl PyContextPolicy {
    /// A policy: modes to borrow from (same tonic) with their costs, modes for tonicized degrees
    /// with their costs, the degree a chord must sit on in a tonicized scale, transpositions of the
    /// key to modulate to with their costs, the cost per chord note outside the key (when the key
    /// itself is used), and the cost per note of a context that is not in the key.
    #[new]
    #[pyo3(signature = (*, parallel_modes, tonicizations, tonicization_function, modulations, note_outside_key, note_changed))]
    fn py_new(
        parallel_modes: &Bound<'_, PyAny>,
        tonicizations: &Bound<'_, PyAny>,
        tonicization_function: PyRef<'_, PyDegree>,
        modulations: &Bound<'_, PyAny>,
        note_outside_key: f64,
        note_changed: f64,
    ) -> PyResult<Self> {
        let modes_with_costs = |obj: &Bound<'_, PyAny>| -> PyResult<Vec<(AnyMode, f64)>> {
            each(obj, |x| {
                let (mode, cost): (Bound<'_, PyAny>, f64) = x.extract()?;
                Ok((mode.cast::<PyMode>()?.get().0.clone(), cost))
            })
        };
        let parallel = modes_with_costs(parallel_modes)?;
        let tonic = modes_with_costs(tonicizations)?;
        let moves: Vec<(AnyIntervalClass, f64)> = each(modulations, |x| {
            let (interval, cost): (Bound<'_, PyAny>, f64) = x.extract()?;
            Ok((interval.extract::<IntervalLike<'_>>()?.class(), cost))
        })?;
        let first = parallel
            .first()
            .map(|(m, _)| m.system())
            .or_else(|| tonic.first().map(|(m, _)| m.system()))
            .or_else(|| moves.first().map(|(i, _)| i.system()))
            .ok_or_else(|| {
                pyo3::exceptions::PyValueError::new_err("a policy needs at least one context")
            })?;
        dispatch_id!(first, |S| {
            let modes = |list: &[(AnyMode, f64)]| -> PyResult<Vec<_>> {
                list.iter()
                    .map(|(m, c)| Ok((of::<S, _>(m)?.clone(), *c)))
                    .collect()
            };
            Ok(PyContextPolicy(AnyContextPolicy::from(
                ContextPolicy::<S> {
                    parallel_modes: modes(&parallel)?,
                    tonicizations: modes(&tonic)?,
                    tonicization_function: tonicization_function.0,
                    modulations: moves
                        .iter()
                        .map(|(i, c)| Ok((*of::<S, _>(i)?, *c)))
                        .collect::<PyResult<_>>()?,
                    note_outside_key,
                    note_changed,
                },
            )))
        })
    }

    /// The note-name vocabulary's default policy: the parallel minor first, then the modes one
    /// note away; applied chords as dominants of tonicized degrees; modulation up to three fifths
    /// either way.
    #[staticmethod]
    fn standard() -> Self {
        PyContextPolicy(AnyContextPolicy::from(
            theory_engine::vocab::note_names::standard_context_policy(),
        ))
    }

    /// The system this policy belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// Modes to borrow from, with their costs.
    #[getter]
    fn parallel_modes(&self) -> Vec<(PyMode, f64)> {
        dispatch!(AnyContextPolicy, &self.0, |p, S| p
            .parallel_modes
            .iter()
            .map(|(m, c)| (PyMode::new(m.clone()), *c))
            .collect())
    }

    /// Modes for tonicized degrees, with their costs.
    #[getter]
    fn tonicizations(&self) -> Vec<(PyMode, f64)> {
        dispatch!(AnyContextPolicy, &self.0, |p, S| p
            .tonicizations
            .iter()
            .map(|(m, c)| (PyMode::new(m.clone()), *c))
            .collect())
    }

    /// The degree a chord must sit on in a tonicized scale.
    #[getter]
    fn tonicization_function(&self) -> PyDegree {
        dispatch!(AnyContextPolicy, &self.0, |p, S| PyDegree(
            p.tonicization_function
        ))
    }

    /// Transpositions of the key to modulate to, with their costs.
    #[getter]
    fn modulations(&self) -> Vec<(PyIntervalClass, f64)> {
        dispatch!(AnyContextPolicy, &self.0, |p, S| p
            .modulations
            .iter()
            .map(|(i, c)| (PyIntervalClass::new(*i), *c))
            .collect())
    }

    /// Cost per chord note outside the key, when the key itself is used.
    #[getter]
    fn note_outside_key(&self) -> f64 {
        dispatch!(AnyContextPolicy, &self.0, |p, S| p.note_outside_key)
    }

    /// Cost per note of a context that is not in the key.
    #[getter]
    fn note_changed(&self) -> f64 {
        dispatch!(AnyContextPolicy, &self.0, |p, S| p.note_changed)
    }
}

/// How the context changed to let a chord exist.
#[pyclass(name = "ContextChange", module = "theory", frozen, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyContextChange {
    kind: &'static str,
    degree: Option<PyDegree>,
}

#[pymethods]
impl PyContextChange {
    /// "key" (no change), "borrowed" (a parallel mode), "tonicized" (a scale on a degree of the
    /// key: an applied chord) or "modulated" (a transposed key).
    #[getter]
    fn kind(&self) -> &'static str {
        self.kind
    }

    /// The tonicized degree, for "tonicized".
    #[getter]
    fn degree(&self) -> Option<PyDegree> {
        self.degree
    }

    pub fn __str__(&self) -> String {
        match &self.degree {
            Some(d) => format!("{} {}", self.kind, d.0),
            None => self.kind.to_string(),
        }
    }

    pub fn __repr__(&self) -> String {
        format!("ContextChange({})", self.__str__())
    }
}

impl PyContextChange {
    fn from_core(c: ContextChange) -> Self {
        match c {
            ContextChange::None => PyContextChange {
                kind: "key",
                degree: None,
            },
            ContextChange::Borrowed => PyContextChange {
                kind: "borrowed",
                degree: None,
            },
            ContextChange::Tonicized(d) => PyContextChange {
                kind: "tonicized",
                degree: Some(PyDegree(d)),
            },
            ContextChange::Modulated => PyContextChange {
                kind: "modulated",
                degree: None,
            },
        }
    }
}

/// A chord placed in a context, with its cost.
#[pyclass(name = "Placement", module = "theory", frozen, get_all, generic)]
pub struct PyPlacement {
    /// The chord.
    pub chord: PyChord,
    /// The context it was read in.
    pub context: PyScale,
    /// How that context relates to the key.
    pub change: PyContextChange,
    /// The root's degree in the context, when the root is in it.
    pub root_degree: Option<PyDegree>,
    /// The cost; lower is closer to the key.
    pub cost: f64,
}

impl PyPlacement {
    pub fn from_core<S: crate::systems::Sys>(p: Placement<S>) -> Self
    where
        crate::chord::AnyChord: From<theory_engine::chord::Chord<S>>,
        crate::scale::AnyScale: From<theory_engine::scale::Scale<S>>,
    {
        PyPlacement {
            chord: PyChord::new(p.chord),
            context: PyScale::new(p.context),
            change: PyContextChange::from_core(p.change),
            root_degree: p.root_degree.map(PyDegree),
            cost: p.cost,
        }
    }
}

#[pymethods]
impl PyPlacement {
    pub fn __repr__(&self) -> String {
        format!(
            "Placement({} in {}, {}, cost {})",
            self.chord.__repr__(),
            self.context.__repr__(),
            self.change.__str__(),
            self.cost
        )
    }
}
