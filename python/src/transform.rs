//! AffineMap (transpositions, reflections, multiplications) and ChordMove (moves that depend on
//! the chord, such as P, L and R).

use crate::chord::{
    AnyChordShape, AnyPitchClassSet, PyChord, PyChordShape, PyPitchClassSet, PySlashChord, each,
};
use crate::errors::err;
use crate::pitch::{AnyIntervalClass, AnyPitchClass, IntervalLike, PyIntervalClass, PyPitchClass};
use crate::scale::PyScale;
use crate::systems::{HasSystem, marker, of, shown, system_of};
use pyo3::prelude::*;
use pyo3::types::PyType;
use theory_engine::transform::{
    AffineMap, Apply, ChordMove, contextual_reflection, neo_riemannian, shortest_move_sequence,
};

any_enum!(
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    AnyAffineMap,
    AffineMap
);
any_enum!(
    #[derive(Clone)]
    AnyChordMove,
    ChordMove
);

/// A map x ↦ Lx + c on pitch classes: transpositions, reflections and multiplications. Maps
/// compose with `@` (`f @ g` applies g first) and apply to notes, sets, chords, slash chords and
/// scales by calling them.
#[pyclass(name = "AffineMap", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct PyAffineMap(pub AnyAffineMap);

impl PyAffineMap {
    pub fn new(x: impl Into<AnyAffineMap>) -> Self {
        PyAffineMap(x.into())
    }
}

#[derive(FromPyObject)]
pub enum MapArgument<'py> {
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
    #[pyo3(transparent)]
    Set(PyRef<'py, PyPitchClassSet>),
    #[pyo3(transparent)]
    Chord(PyRef<'py, PyChord>),
    #[pyo3(transparent)]
    Slash(PyRef<'py, PySlashChord>),
    #[pyo3(transparent)]
    Scale(PyRef<'py, PyScale>),
}

#[derive(IntoPyObject)]
pub enum MapImage {
    Note(PyPitchClass),
    Set(PyPitchClassSet),
    Chord(PyChord),
    Slash(PySlashChord),
    Scale(PyScale),
}

#[derive(FromPyObject)]
pub enum Composable<'py> {
    #[pyo3(transparent)]
    Map(PyRef<'py, PyAffineMap>),
    #[pyo3(transparent)]
    Move(PyRef<'py, PyChordMove>),
}

#[derive(IntoPyObject)]
#[allow(clippy::large_enum_variant)]
pub enum Composition {
    Map(PyAffineMap),
    Move(PyChordMove),
}

#[pymethods]
impl PyAffineMap {
    /// Transposition by an interval or interval class.
    #[staticmethod]
    fn transposition(interval: IntervalLike<'_>) -> PyAffineMap {
        let i = interval.class();
        dispatch!(AnyIntervalClass, &i, |i, S| PyAffineMap::new(
            AffineMap::transposition(*i)
        ))
    }

    /// The reflection that swaps a and b: p ↦ a + (b − p). Set theory calls it an inversion; the
    /// name keeps it apart from chord inversions. Negative harmony in C is reflection(C, G).
    #[staticmethod]
    fn reflection(a: PyRef<'_, PyPitchClass>, b: PyRef<'_, PyPitchClass>) -> PyResult<PyAffineMap> {
        dispatch!(AnyPitchClass, &a.0, |a, S| Ok(PyAffineMap::new(
            AffineMap::reflection(*a, *of::<S, _>(&b.0)?)
        )))
    }

    /// The identity map of a system.
    #[staticmethod]
    fn identity(system: &Bound<'_, PyAny>) -> PyResult<PyAffineMap> {
        dispatch_id!(system_of(system)?, |S| Ok(PyAffineMap::new(
            AffineMap::<S>::identity()
        )))
    }

    /// x ↦ kx (×7 in Edo12 sends the chromatic circle to the circle of fifths). Fails when it is
    /// not a bijection on pitch classes.
    #[staticmethod]
    fn multiplication(k: i64, system: &Bound<'_, PyAny>) -> PyResult<PyAffineMap> {
        dispatch_id!(system_of(system)?, |S| Ok(PyAffineMap::new(
            AffineMap::<S>::multiplication(k).map_err(err)?
        )))
    }

    /// The system this map belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The image of the origin.
    #[getter]
    fn shift(&self) -> PyIntervalClass {
        dispatch!(AnyAffineMap, &self.0, |f, S| PyIntervalClass::new(
            f.shift()
        ))
    }

    /// Apply the map. A chord keeps its root's image as its root (a reflected major triad sits on
    /// its dual root); read `.notes.readings()` for the conventional root.
    fn __call__(&self, x: MapArgument<'_>) -> PyResult<MapImage> {
        dispatch!(AnyAffineMap, &self.0, |f, S| Ok(match &x {
            MapArgument::Note(p) => MapImage::Note(PyPitchClass::new(f.apply(*of::<S, _>(&p.0)?))),
            MapArgument::Set(s) => MapImage::Set(PyPitchClassSet::new(f.apply(of::<S, _>(&s.0)?))),
            MapArgument::Chord(c) => MapImage::Chord(PyChord::new(f.apply(of::<S, _>(&c.0)?))),
            MapArgument::Slash(c) => MapImage::Slash(PySlashChord::new(f.apply(of::<S, _>(&c.0)?))),
            MapArgument::Scale(s) => MapImage::Scale(PyScale::new(f.apply(of::<S, _>(&s.0)?))),
        }))
    }

    /// Composition: `f @ g` applies g first, then f.
    fn __matmul__(&self, g: Composable<'_>) -> PyResult<Composition> {
        dispatch!(AnyAffineMap, &self.0, |f, S| Ok(match &g {
            Composable::Map(g) => Composition::Map(PyAffineMap::new(*f * *of::<S, _>(&g.0)?)),
            Composable::Move(g) =>
                Composition::Move(PyChordMove::new(*f * of::<S, _>(&g.0)?.clone())),
        }))
    }

    pub fn __str__(&self) -> String {
        dispatch!(AnyAffineMap, &self.0, |f, S| f.to_string())
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.__str__())
    }
}

/// A move whose action depends on the chord, and which can fail (raising MoveError): the
/// neo-Riemannian P, L and R, and any contextual reflection. Moves apply to pitch-class sets and
/// to chords, and compose with `@`.
#[pyclass(name = "ChordMove", module = "theory", frozen, generic)]
#[derive(Clone)]
pub struct PyChordMove(pub AnyChordMove);

impl PyChordMove {
    pub fn new(x: impl Into<AnyChordMove>) -> Self {
        PyChordMove(x.into())
    }
}

#[derive(FromPyObject)]
pub enum MoveArgument<'py> {
    #[pyo3(transparent)]
    Set(PyRef<'py, PyPitchClassSet>),
    #[pyo3(transparent)]
    Chord(PyRef<'py, PyChord>),
}

#[derive(IntoPyObject)]
pub enum MoveImage {
    Set(PyPitchClassSet),
    Chord(PyChord),
}

#[pymethods]
impl PyChordMove {
    /// The move that applies an affine map.
    #[staticmethod]
    fn from_map(map: PyRef<'_, PyAffineMap>) -> PyChordMove {
        dispatch!(AnyAffineMap, &map.0, |f, S| PyChordMove::new(
            ChordMove::from(*f)
        ))
    }

    /// The reflection about the tones in roles i and j of the genus (a contextual inversion).
    /// Results are re-read with the genus and its mirror image.
    #[staticmethod]
    fn contextual_reflection(
        i: usize,
        j: usize,
        genus: PyRef<'_, PyChordShape>,
    ) -> PyResult<PyChordMove> {
        dispatch!(AnyChordShape, &genus.0, |g, S| {
            if i >= g.len() || j >= g.len() {
                return Err(pyo3::exceptions::PyIndexError::new_err(format!(
                    "roles {i} and {j} must be tones of the genus"
                )));
            }
            Ok(PyChordMove::new(contextual_reflection(i, j, g)))
        })
    }

    /// The neo-Riemannian moves (parallel, leading-tone exchange, relative) for a major-triad
    /// genus, in any system; results are read as major or minor triads.
    #[staticmethod]
    fn neo_riemannian(
        major: PyRef<'_, PyChordShape>,
        minor: PyRef<'_, PyChordShape>,
    ) -> PyResult<(PyChordMove, PyChordMove, PyChordMove)> {
        dispatch!(AnyChordShape, &major.0, |maj, S| {
            if maj.len() < 3 {
                return Err(pyo3::exceptions::PyValueError::new_err(
                    "the genus needs three tones",
                ));
            }
            let moves = neo_riemannian(maj, of::<S, _>(&minor.0)?);
            Ok((
                PyChordMove::new(moves.parallel),
                PyChordMove::new(moves.leading_tone_exchange),
                PyChordMove::new(moves.relative),
            ))
        })
    }

    /// The fewest moves (from `moves`, in the order applied) that take `start` to `target`,
    /// searched breadth-first up to `max_length`; None when there is no such sequence. For P, L
    /// and R this is a shortest path in the dual of the Tonnetz.
    #[staticmethod]
    #[pyo3(signature = (start, target, moves, max_length = 12))]
    fn shortest_path(
        start: PyRef<'_, PyPitchClassSet>,
        target: PyRef<'_, PyPitchClassSet>,
        moves: &Bound<'_, PyAny>,
        max_length: usize,
    ) -> PyResult<Option<Vec<PyChordMove>>> {
        let moves: Vec<AnyChordMove> =
            each(moves, |x| Ok(x.cast::<PyChordMove>()?.get().0.clone()))?;
        dispatch!(AnyPitchClassSet, &start.0, |s, S| {
            let list = crate::chord::all_of::<S, _>(&moves)?;
            Ok(
                shortest_move_sequence(s, of::<S, _>(&target.0)?, &list, max_length).map(|path| {
                    path.into_iter()
                        .map(|k| PyChordMove::new(list[k].clone()))
                        .collect()
                }),
            )
        })
    }

    /// The system this move belongs to.
    #[getter]
    fn system(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.0.system())
    }

    /// The move's name.
    #[getter]
    fn name(&self) -> String {
        dispatch!(AnyChordMove, &self.0, |m, S| m.name().to_string())
    }

    /// Apply the move to a set or a chord. Raises MoveError when it does not apply.
    fn __call__(&self, x: MoveArgument<'_>) -> PyResult<MoveImage> {
        dispatch!(AnyChordMove, &self.0, |m, S| Ok(match &x {
            MoveArgument::Set(s) => MoveImage::Set(PyPitchClassSet::new(
                m.apply(of::<S, _>(&s.0)?).map_err(err)?
            )),
            MoveArgument::Chord(c) =>
                MoveImage::Chord(PyChord::new(m.apply(of::<S, _>(&c.0)?).map_err(err)?)),
        }))
    }

    /// Composition: `f @ g` applies g first, then f.
    fn __matmul__(&self, g: Composable<'_>) -> PyResult<PyChordMove> {
        dispatch!(AnyChordMove, &self.0, |f, S| Ok(PyChordMove::new(
            match &g {
                Composable::Map(g) => f.clone() * *of::<S, _>(&g.0)?,
                Composable::Move(g) => f.clone() * of::<S, _>(&g.0)?.clone(),
            }
        )))
    }

    pub fn __str__(&self) -> String {
        self.name()
    }

    pub fn __repr__(&self) -> String {
        shown(self.0.system(), self.name())
    }
}
