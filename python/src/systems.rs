//! The systems the Python interface offers, and the machinery that carries a compile-time Rust
//! system into Python as a run-time tag.
//!
//! Rust values are generic over their system (`Pitch<NoteNames>`). A Python value holds one of
//! them in an enum with a variant per system (`AnyPitch`), and every method matches on the variant
//! to recover the concrete Rust type. The list of systems is written once, in `with_systems!`;
//! everything else is generated from it. Python sees the system as a type parameter
//! (`Pitch[NoteNames]`), and mixing systems raises `TypeError`.

use crate::errors::mismatch;
use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use pyo3::types::{PyDict, PyTuple, PyType};
use theory_engine::System;
use theory_engine::chord::ChordShape;
use theory_engine::context::ContextPolicy;
use theory_engine::tuning::LinearTuning;

/// Calls `$callback!` with `{ prefix }` and then one line per system: the variant, the Rust type,
/// the Python name, a description and the family (`names`, `edo` or `ji`).
macro_rules! with_systems {
    ($callback:ident ! { $($pre:tt)* }) => {
        $callback! {
            { $($pre)* }
            NoteNames, ::theory_engine::systems::NoteNames, "NoteNames", "note names: the meantone lattice of letter names and accidentals", names;
            Edo12, ::theory_engine::systems::EqualDivision<12>, "Edo12", "12 equal divisions of the period", edo;
            Edo19, ::theory_engine::systems::EqualDivision<19>, "Edo19", "19 equal divisions of the period", edo;
            Edo24, ::theory_engine::systems::EqualDivision<24>, "Edo24", "24 equal divisions of the period", edo;
            Edo31, ::theory_engine::systems::EqualDivision<31>, "Edo31", "31 equal divisions of the period", edo;
            Edo53, ::theory_engine::systems::EqualDivision<53>, "Edo53", "53 equal divisions of the period", edo;
            Ji5, ::theory_engine::systems::JustIntonation<3>, "Ji5", "5-limit just intonation (primes 2, 3, 5)", ji;
            Ji7, ::theory_engine::systems::JustIntonation<4>, "Ji7", "7-limit just intonation (primes 2, 3, 5, 7)", ji;
        }
    };
}

/// `$yes` for the given family, `$no` for the others.
macro_rules! if_family {
    (names, names, $yes:block, $no:block) => {
        $yes
    };
    (edo, edo, $yes:block, $no:block) => {
        $yes
    };
    (ji, ji, $yes:block, $no:block) => {
        $yes
    };
    ($want:ident, $have:ident, $yes:block, $no:block) => {
        $no
    };
}

macro_rules! define_systems {
    ({} $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        /// Which system a Python value belongs to.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum SystemId { $($v,)* }

        impl SystemId {
            /// Every system, in the order of `with_systems!`.
            pub const ALL: &'static [SystemId] = &[$(SystemId::$v,)*];
            /// Position in `ALL`.
            pub fn index(self) -> usize {
                self as usize
            }
            /// The Python class name (NoteNames, Edo12, ...).
            pub fn python_name(self) -> &'static str {
                match self { $(SystemId::$v => $py,)* }
            }
            /// A sentence for the class docstring.
            pub fn description(self) -> &'static str {
                match self { $(SystemId::$v => $desc,)* }
            }
            /// The family: "names", "edo" or "ji".
            pub fn family(self) -> &'static str {
                match self { $(SystemId::$v => stringify!($k),)* }
            }
            /// Number of coordinates.
            pub fn rank(self) -> usize {
                match self { $(SystemId::$v => <$t as System>::RANK,)* }
            }
            /// Steps in the period along its axis.
            pub fn period_steps(self) -> i64 {
                match self { $(SystemId::$v => <$t as System>::PERIOD_STEPS,)* }
            }
        }

        $(
            impl Sys for $t {
                const ID: SystemId = SystemId::$v;
                fn default_tuning() -> LinearTuning<Self> {
                    if_family!(names, $k,
                        { LinearTuning::twelve_tone_equal_temperament() },
                        { if_family!(edo, $k,
                            { LinearTuning::equal_division_of_octave() },
                            { LinearTuning::just_intonation() }) })
                }
                fn vocabulary_shapes() -> Vec<ChordShape<Self>> {
                    if_family!(names, $k,
                        { theory_engine::vocab::note_names::chord_qualities() },
                        { Vec::new() })
                }
                fn standard_policy() -> Option<ContextPolicy<Self>> {
                    if_family!(names, $k,
                        { Some(theory_engine::vocab::note_names::standard_context_policy()) },
                        { None })
                }
            }
        )*
    };
}

/// What the Python layer needs from a system beyond the core trait.
pub trait Sys: System {
    /// The run-time tag.
    const ID: SystemId;
    /// The tuning used when a call gives none: 12-TET for note names, N equal steps of 1200 cents
    /// for an equal division, pure primes for just intonation.
    fn default_tuning() -> LinearTuning<Self>;
    /// The chord shapes the system's vocabulary names (empty without a vocabulary).
    fn vocabulary_shapes() -> Vec<ChordShape<Self>>;
    /// The vocabulary's default context policy, if it has one.
    fn standard_policy() -> Option<ContextPolicy<Self>>;
}

with_systems!(define_systems! {});

/// A Python-side enum over systems.
pub trait HasSystem {
    /// The system of the value inside.
    fn system(&self) -> SystemId;
}

/// Access to the variant for system `S`.
pub trait Variant<S: Sys>: HasSystem {
    /// The Rust type held for `S`.
    type Inner;
    /// The value, if it belongs to `S`.
    fn variant(&self) -> Option<&Self::Inner>;
}

/// The value for system `S`, or a `TypeError` naming both systems.
pub fn of<S: Sys, E: Variant<S>>(e: &E) -> PyResult<&E::Inner> {
    e.variant().ok_or_else(|| mismatch(S::ID, e.system()))
}

/// Declares `$any`, an enum with one `$inner<System>` per system, with `From`, `HasSystem` and
/// `Variant` implementations.
macro_rules! any_enum {
    ($(#[$m:meta])* $any:ident, $inner:ident) => {
        with_systems!(any_enum_impl! { $(#[$m])* $any, $inner });
    };
}

macro_rules! any_enum_impl {
    ({ $(#[$m:meta])* $any:ident, $inner:ident } $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        $(#[$m])*
        #[allow(clippy::large_enum_variant)]
        pub enum $any { $($v($inner<$t>),)* }

        impl $crate::systems::HasSystem for $any {
            fn system(&self) -> $crate::systems::SystemId {
                match self { $($any::$v(_) => $crate::systems::SystemId::$v,)* }
            }
        }

        $(
            impl From<$inner<$t>> for $any {
                fn from(x: $inner<$t>) -> Self {
                    $any::$v(x)
                }
            }
            impl $crate::systems::Variant<$t> for $any {
                type Inner = $inner<$t>;
                fn variant(&self) -> Option<&$inner<$t>> {
                    #[allow(unreachable_patterns)]
                    match self {
                        $any::$v(x) => Some(x),
                        _ => None,
                    }
                }
            }
        )*
    };
}

/// Match on an `Any` enum: `dispatch!(AnyPitch, &self.0, |p, S| body)` runs `body` with `p` bound
/// to the concrete value and `S` to its system type.
macro_rules! dispatch {
    ($any:ident, $value:expr, |$x:ident, $S:ident| $body:expr) => {
        with_systems!(dispatch_impl! { $any, $value, $x, $S, $body })
    };
}

macro_rules! dispatch_impl {
    ({ $any:ident, $value:expr, $x:ident, $S:ident, $body:expr } $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        match $value {
            $($any::$v($x) => {
                #[allow(dead_code)]
                type $S = $t;
                $body
            })*
        }
    };
}

/// Like `dispatch!`, but only systems of one family run `body`; the others give `$otherwise`.
macro_rules! dispatch_family {
    ($family:ident, $any:ident, $value:expr, |$x:ident, $S:ident| $body:expr, $otherwise:expr) => {
        with_systems!(dispatch_family_impl! { $family, $any, $value, $x, $S, $body, $otherwise })
    };
}

macro_rules! dispatch_family_impl {
    ({ $family:ident, $any:ident, $value:expr, $x:ident, $S:ident, $body:expr, $otherwise:expr } $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        match $value {
            $($any::$v($x) => if_family!($family, $k,
                {
                    #[allow(dead_code)]
                    type $S = $t;
                    $body
                },
                {
                    let _ = $x;
                    $otherwise
                }),)*
        }
    };
}

/// Match on a `SystemId`: `dispatch_id!(id, |S| body)`.
macro_rules! dispatch_id {
    ($id:expr, |$S:ident| $body:expr) => {
        with_systems!(dispatch_id_impl! { $id, $S, $body })
    };
}

macro_rules! dispatch_id_impl {
    ({ $id:expr, $S:ident, $body:expr } $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        match $id {
            $($crate::systems::SystemId::$v => {
                #[allow(dead_code)]
                type $S = $t;
                $body
            })*
        }
    };
}

/// Like `dispatch_id!` for one family of systems.
macro_rules! dispatch_id_family {
    ($family:ident, $id:expr, |$S:ident| $body:expr, $otherwise:expr) => {
        with_systems!(dispatch_id_family_impl! { $family, $id, $S, $body, $otherwise })
    };
}

macro_rules! dispatch_id_family_impl {
    ({ $family:ident, $id:expr, $S:ident, $body:expr, $otherwise:expr } $($v:ident, $t:ty, $py:literal, $desc:literal, $k:ident;)*) => {
        match $id {
            $($crate::systems::SystemId::$v => if_family!($family, $k,
                {
                    #[allow(dead_code)]
                    type $S = $t;
                    $body
                },
                { $otherwise }),)*
        }
    };
}

// ------------------------------------------------------------------ the marker classes

/// The base class of the systems. A system is a type, never an instance: values are
/// parametrized by it (`Pitch[NoteNames]`), and constructors take it as an argument
/// (`Pitch("4@5", Edo12)`).
#[pyclass(name = "System", module = "theory", subclass, frozen)]
pub struct PySystem;

static MARKERS: PyOnceLock<Vec<Py<PyType>>> = PyOnceLock::new();

fn make_class<'py>(
    py: Python<'py>,
    name: &str,
    base: &Bound<'py, PyType>,
    attributes: &[(&str, Bound<'py, PyAny>)],
) -> PyResult<Bound<'py, PyType>> {
    let dict = PyDict::new(py);
    dict.set_item("__module__", "theory")?;
    for (key, value) in attributes {
        dict.set_item(key, value)?;
    }
    let bases = PyTuple::new(py, [base])?;
    py.get_type::<PyType>()
        .call1((name, bases, dict))?
        .cast_into::<PyType>()
        .map_err(PyErr::from)
}

/// Create the system classes (the families EqualDivision and JustIntonation, then one class per
/// system) and add them to the module.
pub fn add_system_classes(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let base = py.get_type::<PySystem>();
    let doc = |s: &str| -> PyResult<Bound<'_, PyAny>> { Ok(s.into_pyobject(py)?.into_any()) };
    let edo = make_class(
        py,
        "EqualDivision",
        &base,
        &[(
            "__doc__",
            doc(
                "Systems of N equal steps per period. Which interval the period is belongs to the tuning.",
            )?,
        )],
    )?;
    let ji = make_class(
        py,
        "JustIntonation",
        &base,
        &[(
            "__doc__",
            doc("Just intonation: intervals are products of prime powers, written as ratios.")?,
        )],
    )?;
    m.add("EqualDivision", &edo)?;
    m.add("JustIntonation", &ji)?;
    let mut markers = Vec::new();
    for &id in SystemId::ALL {
        let family_base = match id.family() {
            "edo" => &edo,
            "ji" => &ji,
            _ => &base,
        };
        let mut attributes = vec![
            ("__doc__", doc(id.description())?),
            ("description", doc(id.description())?),
            ("rank", id.rank().into_pyobject(py)?.into_any()),
        ];
        match id.family() {
            "edo" => {
                attributes.push(("divisions", id.period_steps().into_pyobject(py)?.into_any()))
            }
            "ji" => attributes.push((
                "primes",
                PyTuple::new(
                    py,
                    &theory_engine::systems::just_intonation::PRIMES[..id.rank()],
                )?
                .into_any(),
            )),
            _ => {}
        }
        let cls = make_class(py, id.python_name(), family_base, &attributes)?;
        m.add(id.python_name(), &cls)?;
        markers.push(cls.unbind());
    }
    let _ = MARKERS.set(py, markers);
    Ok(())
}

/// The Python class of a system.
pub fn marker(py: Python<'_>, id: SystemId) -> Py<PyType> {
    MARKERS
        .get(py)
        .expect("the module creates the system classes")[id.index()]
    .clone_ref(py)
}

/// The system named by a Python argument (a system class such as NoteNames).
pub fn system_of(obj: &Bound<'_, PyAny>) -> PyResult<SystemId> {
    let py = obj.py();
    let markers = MARKERS
        .get(py)
        .expect("the module creates the system classes");
    SystemId::ALL
        .iter()
        .copied()
        .find(|id| obj.is(markers[id.index()].bind(py)))
        .ok_or_else(|| {
            pyo3::exceptions::PyTypeError::new_err(format!(
                "expected a system class such as NoteNames or Edo12, got {}",
                obj.repr()
                    .map_or_else(|_| String::from("?"), |r| r.to_string())
            ))
        })
}

/// How a value of this system prints in `repr`: note names as they read, other systems tagged.
pub fn shown(id: SystemId, text: String) -> String {
    if id == SystemId::NoteNames {
        text
    } else {
        format!("<{} {}>", id.python_name(), text)
    }
}
