//! Temperament: a homomorphism from one system's intervals to another's, given by an integer
//! matrix. It is how values cross between systems.

use crate::chord::{PyChord, PyPitchClassSet};
use crate::errors::{err, only_equal_divisions};
use crate::pitch::{PyInterval, PyIntervalClass, PyPitch, PyPitchClass};
use crate::scale::PyScale;
use crate::systems::{SystemId, marker, of, system_of};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyType;
use theory_engine::lattice::{IntegerMatrix, MAX_RANK};
use theory_engine::temper::Temperament;
use theory_engine::transform::Apply;

/// A homomorphism from the source system's intervals to the target's, as an integer matrix (one
/// row per target coordinate, one column per source coordinate). The source's period must land
/// on a multiple of the target's. It maps intervals, pitches, classes, sets, chords and scales;
/// its kernel lists the commas it tempers out. `g @ f` composes (f first).
#[pyclass(name = "Temperament", module = "theory", frozen, generic, eq, hash)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyTemperament {
    matrix: IntegerMatrix,
    source: SystemId,
    target: SystemId,
}

fn checked(matrix: IntegerMatrix, source: SystemId, target: SystemId) -> PyResult<PyTemperament> {
    dispatch_id!(source, |A| dispatch_id!(target, |B| {
        Temperament::<A, B>::from_matrix(matrix).map_err(err)?;
        Ok(PyTemperament {
            matrix,
            source,
            target,
        })
    }))
}

#[derive(FromPyObject)]
pub enum TemperArgument<'py> {
    #[pyo3(transparent)]
    Interval(PyRef<'py, PyInterval>),
    #[pyo3(transparent)]
    Class(PyRef<'py, PyIntervalClass>),
    #[pyo3(transparent)]
    Pitch(PyRef<'py, PyPitch>),
    #[pyo3(transparent)]
    Note(PyRef<'py, PyPitchClass>),
    #[pyo3(transparent)]
    Set(PyRef<'py, PyPitchClassSet>),
    #[pyo3(transparent)]
    Chord(PyRef<'py, PyChord>),
    #[pyo3(transparent)]
    Scale(PyRef<'py, PyScale>),
}

#[derive(IntoPyObject)]
pub enum TemperImage {
    Interval(PyInterval),
    Class(PyIntervalClass),
    Pitch(PyPitch),
    Note(PyPitchClass),
    Set(PyPitchClassSet),
    Chord(PyChord),
    Scale(PyScale),
}

#[pymethods]
impl PyTemperament {
    /// A temperament from its matrix rows, from `source` to `target`.
    #[new]
    fn py_new(
        rows: Vec<Vec<i64>>,
        source: &Bound<'_, PyAny>,
        target: &Bound<'_, PyAny>,
    ) -> PyResult<Self> {
        let (source, target) = (system_of(source)?, system_of(target)?);
        if rows.len() != target.rank() || rows.iter().any(|r| r.len() != source.rank()) {
            return Err(PyValueError::new_err(format!(
                "{} → {} needs {} rows of {} entries",
                source.python_name(),
                target.python_name(),
                target.rank(),
                source.rank()
            )));
        }
        debug_assert!(source.rank() <= MAX_RANK && target.rank() <= MAX_RANK);
        let slices: Vec<&[i64]> = rows.iter().map(|r| r.as_slice()).collect();
        checked(IntegerMatrix::from_rows(&slices), source, target)
    }

    /// Note names in an equal division, with the fifth at the given number of steps (7 in Edo12,
    /// 11 in Edo19, 18 in Edo31).
    #[staticmethod]
    fn note_names_to(system: &Bound<'_, PyAny>, fifth: i64) -> PyResult<Self> {
        let target = system_of(system)?;
        dispatch_id_family!(
            edo,
            target,
            |B| {
                let t =
                    Temperament::<theory_engine::systems::NoteNames, B>::with_fifth_steps(fifth);
                Ok(PyTemperament {
                    matrix: *t.matrix(),
                    source: SystemId::NoteNames,
                    target,
                })
            },
            Err(only_equal_divisions("note_names_to"))
        )
    }

    /// Meantone: 5-limit just intonation to note names, tempering out 81/80.
    #[staticmethod]
    fn meantone() -> Self {
        let t = Temperament::meantone();
        PyTemperament {
            matrix: *t.matrix(),
            source: SystemId::Ji5,
            target: SystemId::NoteNames,
        }
    }

    /// Just intonation to an equal division, each prime to its nearest number of steps (the
    /// patent val).
    #[staticmethod]
    fn nearest_steps(source: &Bound<'_, PyAny>, target: &Bound<'_, PyAny>) -> PyResult<Self> {
        let (source, target) = (system_of(source)?, system_of(target)?);
        dispatch_id_family!(
            ji,
            source,
            |A| dispatch_id_family!(
                edo,
                target,
                |B| {
                    let t = Temperament::<A, B>::nearest_steps_per_prime();
                    Ok(PyTemperament {
                        matrix: *t.matrix(),
                        source,
                        target,
                    })
                },
                Err(only_equal_divisions("nearest_steps (target)"))
            ),
            Err(crate::errors::only_just_intonation(
                "nearest_steps (source)"
            ))
        )
    }

    /// The source system.
    #[getter]
    fn source(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.source)
    }

    /// The target system.
    #[getter]
    fn target(&self, py: Python<'_>) -> Py<PyType> {
        marker(py, self.target)
    }

    /// The matrix, as rows.
    #[getter]
    fn matrix(&self) -> Vec<Vec<i64>> {
        (0..self.matrix.rows())
            .map(|r| {
                (0..self.matrix.cols())
                    .map(|c| self.matrix.entry(r, c))
                    .collect()
            })
            .collect()
    }

    /// A basis of the source intervals sent to zero: the commas the temperament tempers out.
    #[getter]
    fn kernel(&self) -> PyResult<Vec<PyInterval>> {
        dispatch_id!(self.source, |A| dispatch_id!(self.target, |B| {
            let t = Temperament::<A, B>::from_matrix(self.matrix).map_err(err)?;
            Ok(t.kernel().into_iter().map(PyInterval::new).collect())
        }))
    }

    /// True when the temperament sends a and b to the same interval.
    fn identifies(&self, a: PyRef<'_, PyInterval>, b: PyRef<'_, PyInterval>) -> PyResult<bool> {
        dispatch_id!(self.source, |A| dispatch_id!(self.target, |B| {
            let t = Temperament::<A, B>::from_matrix(self.matrix).map_err(err)?;
            Ok(t.identifies(of::<A, _>(&a.0)?, of::<A, _>(&b.0)?))
        }))
    }

    /// Map a value of the source system into the target system. A scale fails when two of its
    /// notes become one or their order changes.
    fn __call__(&self, x: TemperArgument<'_>) -> PyResult<TemperImage> {
        dispatch_id!(self.source, |A| dispatch_id!(self.target, |B| {
            let t = Temperament::<A, B>::from_matrix(self.matrix).map_err(err)?;
            Ok(match &x {
                TemperArgument::Interval(i) => {
                    TemperImage::Interval(PyInterval::new(t.apply(*of::<A, _>(&i.0)?)))
                }
                TemperArgument::Class(i) => {
                    TemperImage::Class(PyIntervalClass::new(t.apply(*of::<A, _>(&i.0)?)))
                }
                TemperArgument::Pitch(p) => {
                    TemperImage::Pitch(PyPitch::new(t.apply(*of::<A, _>(&p.0)?)))
                }
                TemperArgument::Note(p) => {
                    TemperImage::Note(PyPitchClass::new(t.apply(*of::<A, _>(&p.0)?)))
                }
                TemperArgument::Set(s) => {
                    TemperImage::Set(PyPitchClassSet::new(t.apply(of::<A, _>(&s.0)?)))
                }
                TemperArgument::Chord(c) => {
                    TemperImage::Chord(PyChord::new(t.apply(of::<A, _>(&c.0)?)))
                }
                TemperArgument::Scale(s) => {
                    TemperImage::Scale(PyScale::new(t.apply(of::<A, _>(&s.0)?).map_err(err)?))
                }
            })
        }))
    }

    /// Composition: `g @ f` applies f first. f's target must be g's source.
    fn __matmul__(&self, f: PyRef<'_, PyTemperament>) -> PyResult<PyTemperament> {
        if f.target != self.source {
            return Err(crate::errors::mismatch(self.source, f.target));
        }
        checked(self.matrix.compose(&f.matrix), f.source, self.target)
    }

    pub fn __repr__(&self) -> String {
        format!(
            "Temperament({} → {}, {:?})",
            self.source.python_name(),
            self.target.python_name(),
            self.matrix
        )
    }
}
