//! Shapes (intervals not yet placed) and chords (sets of pitch classes).

use crate::pitch::{Interval, IntervalClass, PitchClass};
use crate::system::{self, System};
use std::collections::BTreeSet;
use std::fmt;
use std::ops::{Add, BitAnd, BitOr, Sub};

/// Interval classes above a reference point, in order. The order gives tone roles.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ChordShape<S: System> {
    tones: Vec<IntervalClass<S>>,
}

impl<S: System> ChordShape<S> {
    /// A shape from its tones, in role order.
    pub fn from_intervals<I>(tones: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<IntervalClass<S>>,
    {
        ChordShape {
            tones: tones.into_iter().map(Into::into).collect(),
        }
    }

    /// The tones, in role order.
    pub fn tones(&self) -> &[IntervalClass<S>] {
        &self.tones
    }

    /// Number of tones.
    pub fn len(&self) -> usize {
        self.tones.len()
    }

    /// True when the shape has no tones.
    pub fn is_empty(&self) -> bool {
        self.tones.is_empty()
    }

    /// The tones placed with the reference point at `root`, in role order.
    pub fn placed_at(&self, root: PitchClass<S>) -> Vec<PitchClass<S>> {
        self.tones.iter().map(|&t| root + t).collect()
    }

    /// The mirror image: every interval negated.
    pub fn mirrored(&self) -> ChordShape<S> {
        ChordShape {
            tones: self.tones.iter().map(|&t| -t).collect(),
        }
    }
}

impl<S: System, T: Into<IntervalClass<S>>> BitOr<T> for ChordShape<S> {
    type Output = ChordShape<S>;
    /// The shape with one more tone.
    fn bitor(mut self, t: T) -> ChordShape<S> {
        self.tones.push(t.into());
        self
    }
}

impl<S: System> From<Interval<S>> for IntervalClass<S> {
    fn from(i: Interval<S>) -> IntervalClass<S> {
        i.interval_class()
    }
}

impl<S: System> fmt::Debug for ChordShape<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "(")?;
        for (k, t) in self.tones.iter().enumerate() {
            write!(f, "{}{t}", if k > 0 { " " } else { "" })?;
        }
        write!(f, ")")
    }
}

impl<S: System> fmt::Display for ChordShape<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// A set of pitch classes used as the notes of a scale. It is the same type as [`Chord`]: a
/// scale's collection is what is left when its tonic is forgotten.
pub type Collection<S> = Chord<S>;

/// A set of pitch classes. A chord is its notes: names and tone roles are derived from them.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Chord<S: System> {
    notes: BTreeSet<PitchClass<S>>,
}

impl<S: System> Chord<S> {
    /// A chord from its notes (duplicates collapse).
    pub fn from_notes(notes: impl IntoIterator<Item = PitchClass<S>>) -> Self {
        Chord {
            notes: notes.into_iter().collect(),
        }
    }

    /// The empty chord.
    pub fn empty() -> Self {
        Chord {
            notes: BTreeSet::new(),
        }
    }

    /// The notes in the system's display order (lifted into one period, ascending).
    pub fn notes(&self) -> Vec<PitchClass<S>> {
        let mut vs: Vec<_> = self
            .notes
            .iter()
            .map(|p| system::lift_into_first_period::<S>(p.vector()))
            .collect();
        system::sort_for_display::<S>(&mut vs);
        vs.into_iter().map(PitchClass::from_vector).collect()
    }

    /// The notes in storage order (not musically meaningful, but stable).
    pub fn iter(&self) -> impl Iterator<Item = &PitchClass<S>> {
        self.notes.iter()
    }

    /// Number of notes.
    pub fn len(&self) -> usize {
        self.notes.len()
    }

    /// True when the chord has no notes.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    /// True when the chord contains `pc`.
    pub fn contains(&self, pc: &PitchClass<S>) -> bool {
        self.notes.contains(pc)
    }

    /// True when every note of `self` is in `other`.
    pub fn is_subset(&self, other: &Chord<S>) -> bool {
        self.notes.is_subset(&other.notes)
    }

    /// Every chord symbol the system's vocabulary has for these notes (C6 and Am7 for one set).
    pub fn symbols(&self) -> Vec<String> {
        let vs: Vec<_> = self.notes.iter().map(|p| p.vector()).collect();
        S::chord_symbols(&vs)
    }

    fn map(&self, f: impl Fn(PitchClass<S>) -> PitchClass<S>) -> Chord<S> {
        Chord {
            notes: self.notes.iter().map(|&p| f(p)).collect(),
        }
    }
}

impl<S: System> FromIterator<PitchClass<S>> for Chord<S> {
    fn from_iter<I: IntoIterator<Item = PitchClass<S>>>(it: I) -> Self {
        Chord::from_notes(it)
    }
}

impl<'a, S: System> IntoIterator for &'a Chord<S> {
    type Item = &'a PitchClass<S>;
    type IntoIter = std::collections::btree_set::Iter<'a, PitchClass<S>>;
    fn into_iter(self) -> Self::IntoIter {
        self.notes.iter()
    }
}

impl<S: System> fmt::Display for Chord<S> {
    /// `{}` prints the chord symbols when the vocabulary has any, otherwise the notes.
    /// `{:#}` always prints the notes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let symbols = if f.alternate() {
            Vec::new()
        } else {
            self.symbols()
        };
        if !symbols.is_empty() {
            return write!(f, "{}", symbols.join("/"));
        }
        write!(f, "{{")?;
        for (k, p) in self.notes().iter().enumerate() {
            write!(f, "{}{p}", if k > 0 { " " } else { "" })?;
        }
        write!(f, "}}")
    }
}

impl<S: System> fmt::Debug for Chord<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

// Placing a shape: point + shape = chord.
impl<S: System> Add<ChordShape<S>> for PitchClass<S> {
    type Output = Chord<S>;
    fn add(self, shape: ChordShape<S>) -> Chord<S> {
        Chord::from_notes(shape.placed_at(self))
    }
}
impl<S: System> Add<&ChordShape<S>> for PitchClass<S> {
    type Output = Chord<S>;
    fn add(self, shape: &ChordShape<S>) -> Chord<S> {
        Chord::from_notes(shape.placed_at(self))
    }
}

// Transposition: chord ± interval.
macro_rules! transpose_ops {
    ($rhs:ty) => {
        impl<S: System> Add<$rhs> for Chord<S> {
            type Output = Chord<S>;
            fn add(self, i: $rhs) -> Chord<S> {
                self.map(|p| p + i)
            }
        }
        impl<S: System> Add<$rhs> for &Chord<S> {
            type Output = Chord<S>;
            fn add(self, i: $rhs) -> Chord<S> {
                self.map(|p| p + i)
            }
        }
        impl<S: System> Sub<$rhs> for Chord<S> {
            type Output = Chord<S>;
            fn sub(self, i: $rhs) -> Chord<S> {
                self.map(|p| p - i)
            }
        }
        impl<S: System> Sub<$rhs> for &Chord<S> {
            type Output = Chord<S>;
            fn sub(self, i: $rhs) -> Chord<S> {
                self.map(|p| p - i)
            }
        }
    };
}
transpose_ops!(Interval<S>);
transpose_ops!(IntervalClass<S>);

// Set operations: add a note, union, common tones, omit.
impl<S: System> BitOr<PitchClass<S>> for Chord<S> {
    type Output = Chord<S>;
    fn bitor(mut self, p: PitchClass<S>) -> Chord<S> {
        self.notes.insert(p);
        self
    }
}
impl<S: System> BitOr<&Chord<S>> for &Chord<S> {
    type Output = Chord<S>;
    fn bitor(self, o: &Chord<S>) -> Chord<S> {
        Chord {
            notes: &self.notes | &o.notes,
        }
    }
}
impl<S: System> BitOr for Chord<S> {
    type Output = Chord<S>;
    fn bitor(self, o: Chord<S>) -> Chord<S> {
        &self | &o
    }
}
impl<S: System> BitAnd<&Chord<S>> for &Chord<S> {
    type Output = Chord<S>;
    fn bitand(self, o: &Chord<S>) -> Chord<S> {
        Chord {
            notes: &self.notes & &o.notes,
        }
    }
}
impl<S: System> BitAnd for Chord<S> {
    type Output = Chord<S>;
    fn bitand(self, o: Chord<S>) -> Chord<S> {
        &self & &o
    }
}
impl<S: System> Sub<PitchClass<S>> for Chord<S> {
    type Output = Chord<S>;
    fn sub(mut self, p: PitchClass<S>) -> Chord<S> {
        self.notes.remove(&p);
        self
    }
}
impl<S: System> Sub<&Chord<S>> for &Chord<S> {
    type Output = Chord<S>;
    fn sub(self, o: &Chord<S>) -> Chord<S> {
        Chord {
            notes: &self.notes - &o.notes,
        }
    }
}
