//! Chord shapes, pitch-class sets, rooted chords and chords over a bass.
//!
//! The levels, each forgetting something about the one before:
//!
//! - a `Voicing` (actual pitches; voicing.rs) forgets octaves and spacing to give
//! - a `SlashChord` (a chord over a bass note: C/E), which forgets the bass to give
//! - a `Chord` (a root and a shape: C6, Am7), which forgets the root to give
//! - a `PitchClassSet` (the notes: C6 and Am7 are the same set).
//!
//! Inversions live at the slash-chord level: C, C/E and C/G are three slash chords over one chord.

use crate::pitch::{Interval, IntervalClass, PitchClass};
use crate::system::{self, System};
use std::collections::BTreeSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, BitAnd, BitOr, Sub};

/// Interval classes above a reference point (the root), in order. The order gives tone roles:
/// role 0, role 1, and so on. A shape need not contain the unison (a rootless shape).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ChordShape<S: System> {
    tones: Vec<IntervalClass<S>>,
}

impl<S: System> ChordShape<S> {
    /// A shape from its tones above the root, in role order.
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

    /// The tones placed with the root at `root`, in role order.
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

/// A set of pitch classes: notes with no root, bass or octave. A scale's notes are a
/// [`Collection`], the same type.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PitchClassSet<S: System> {
    notes: BTreeSet<PitchClass<S>>,
}

/// The notes of a scale with its tonic forgotten.
pub type Collection<S> = PitchClassSet<S>;

impl<S: System> PitchClassSet<S> {
    /// A set from its notes (duplicates collapse).
    pub fn from_notes(notes: impl IntoIterator<Item = PitchClass<S>>) -> Self {
        PitchClassSet {
            notes: notes.into_iter().collect(),
        }
    }

    /// The empty set.
    pub fn empty() -> Self {
        PitchClassSet {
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

    /// True when the set has no notes.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    /// True when the set contains `pc`.
    pub fn contains(&self, pc: &PitchClass<S>) -> bool {
        self.notes.contains(pc)
    }

    /// True when every note of `self` is in `other`.
    pub fn is_subset(&self, other: &PitchClassSet<S>) -> bool {
        self.notes.is_subset(&other.notes)
    }

    /// Every chord symbol the system's vocabulary has for these notes (C6 and Am7 for one set).
    pub fn symbols(&self) -> Vec<String> {
        let vs: Vec<_> = self.notes.iter().map(|p| p.vector()).collect();
        S::chord_symbols(&vs)
    }

    pub(crate) fn map(&self, f: impl Fn(PitchClass<S>) -> PitchClass<S>) -> PitchClassSet<S> {
        PitchClassSet {
            notes: self.notes.iter().map(|&p| f(p)).collect(),
        }
    }
}

impl<S: System> FromIterator<PitchClass<S>> for PitchClassSet<S> {
    fn from_iter<I: IntoIterator<Item = PitchClass<S>>>(it: I) -> Self {
        PitchClassSet::from_notes(it)
    }
}

impl<'a, S: System> IntoIterator for &'a PitchClassSet<S> {
    type Item = &'a PitchClass<S>;
    type IntoIter = std::collections::btree_set::Iter<'a, PitchClass<S>>;
    fn into_iter(self) -> Self::IntoIter {
        self.notes.iter()
    }
}

impl<S: System> fmt::Display for PitchClassSet<S> {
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

impl<S: System> fmt::Debug for PitchClassSet<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

macro_rules! set_transposition {
    ($rhs:ty) => {
        impl<S: System> Add<$rhs> for PitchClassSet<S> {
            type Output = PitchClassSet<S>;
            fn add(self, i: $rhs) -> PitchClassSet<S> {
                self.map(|p| p + i)
            }
        }
        impl<S: System> Add<$rhs> for &PitchClassSet<S> {
            type Output = PitchClassSet<S>;
            fn add(self, i: $rhs) -> PitchClassSet<S> {
                self.map(|p| p + i)
            }
        }
        impl<S: System> Sub<$rhs> for PitchClassSet<S> {
            type Output = PitchClassSet<S>;
            fn sub(self, i: $rhs) -> PitchClassSet<S> {
                self.map(|p| p - i)
            }
        }
        impl<S: System> Sub<$rhs> for &PitchClassSet<S> {
            type Output = PitchClassSet<S>;
            fn sub(self, i: $rhs) -> PitchClassSet<S> {
                self.map(|p| p - i)
            }
        }
    };
}
set_transposition!(Interval<S>);
set_transposition!(IntervalClass<S>);

impl<S: System> BitOr<PitchClass<S>> for PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn bitor(mut self, p: PitchClass<S>) -> PitchClassSet<S> {
        self.notes.insert(p);
        self
    }
}
impl<S: System> BitOr<&PitchClassSet<S>> for &PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn bitor(self, o: &PitchClassSet<S>) -> PitchClassSet<S> {
        PitchClassSet {
            notes: &self.notes | &o.notes,
        }
    }
}
impl<S: System> BitOr for PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn bitor(self, o: PitchClassSet<S>) -> PitchClassSet<S> {
        &self | &o
    }
}
impl<S: System> BitAnd<&PitchClassSet<S>> for &PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn bitand(self, o: &PitchClassSet<S>) -> PitchClassSet<S> {
        PitchClassSet {
            notes: &self.notes & &o.notes,
        }
    }
}
impl<S: System> BitAnd for PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn bitand(self, o: PitchClassSet<S>) -> PitchClassSet<S> {
        &self & &o
    }
}
impl<S: System> Sub<PitchClass<S>> for PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn sub(mut self, p: PitchClass<S>) -> PitchClassSet<S> {
        self.notes.remove(&p);
        self
    }
}
impl<S: System> Sub<&PitchClassSet<S>> for &PitchClassSet<S> {
    type Output = PitchClassSet<S>;
    fn sub(self, o: &PitchClassSet<S>) -> PitchClassSet<S> {
        PitchClassSet {
            notes: &self.notes - &o.notes,
        }
    }
}

/// A root and a shape: C6 and Am7 are different chords with the same notes. Two chords are equal
/// when they have the same root and the same notes; the order of the shape's tones only assigns
/// roles. Transposition moves the root with the notes. Forgetting the root gives the
/// [`PitchClassSet`].
#[derive(Clone)]
pub struct Chord<S: System> {
    root: PitchClass<S>,
    shape: ChordShape<S>,
}

impl<S: System> Chord<S> {
    /// The chord with this root and shape.
    pub fn new(root: PitchClass<S>, shape: ChordShape<S>) -> Self {
        Chord { root, shape }
    }

    /// The root.
    pub fn root(&self) -> PitchClass<S> {
        self.root
    }

    /// The shape (intervals above the root, in role order).
    pub fn shape(&self) -> &ChordShape<S> {
        &self.shape
    }

    /// The tones in role order.
    pub fn tones(&self) -> Vec<PitchClass<S>> {
        self.shape.placed_at(self.root)
    }

    /// The notes with the root forgotten.
    pub fn pitch_class_set(&self) -> PitchClassSet<S> {
        PitchClassSet::from_notes(self.tones())
    }

    /// The role of a note in this chord, if it is a tone.
    pub fn role_of(&self, pc: PitchClass<S>) -> Option<usize> {
        self.tones().iter().position(|&t| t == pc)
    }

    /// The chord with one more tone, given as an interval above the root.
    pub fn with_tone(&self, tone: impl Into<IntervalClass<S>>) -> Chord<S> {
        Chord {
            root: self.root,
            shape: self.shape.clone() | tone.into(),
        }
    }

    /// The chord without the tone in `role` (the root stays the reference even if it is omitted).
    pub fn without_role(&self, role: usize) -> Chord<S> {
        let tones = self
            .shape
            .tones()
            .iter()
            .enumerate()
            .filter(|&(k, _)| k != role)
            .map(|(_, &t)| t);
        Chord {
            root: self.root,
            shape: ChordShape::from_intervals(tones),
        }
    }

    /// This chord over a bass note (a chord tone gives an inversion; another note, a slash chord).
    pub fn over(&self, bass: PitchClass<S>) -> SlashChord<S> {
        SlashChord {
            chord: self.clone(),
            bass,
        }
    }

    /// The inversion with the tone of `role` in the bass: 0 is root position for a shape that
    /// starts at the root, 1 the first inversion, and so on. None when there is no such role.
    pub fn inversion(&self, role: usize) -> Option<SlashChord<S>> {
        self.tones().get(role).map(|&bass| self.over(bass))
    }

    /// Every inversion, one per role, in role order.
    pub fn inversions(&self) -> Vec<SlashChord<S>> {
        self.tones()
            .into_iter()
            .map(|bass| self.over(bass))
            .collect()
    }

    /// The chord symbol for this root, if the system's vocabulary has one.
    pub fn symbol(&self) -> Option<String> {
        let notes: Vec<_> = self.pitch_class_set().iter().map(|p| p.vector()).collect();
        S::rooted_chord_symbol(&self.root.vector(), &notes)
    }

    pub(crate) fn transposed(&self, i: IntervalClass<S>) -> Chord<S> {
        Chord {
            root: self.root + i,
            shape: self.shape.clone(),
        }
    }
}

impl<S: System> PartialEq for Chord<S> {
    fn eq(&self, other: &Chord<S>) -> bool {
        self.root == other.root && self.pitch_class_set() == other.pitch_class_set()
    }
}
impl<S: System> Eq for Chord<S> {}
impl<S: System> Hash for Chord<S> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.root.hash(h);
        self.pitch_class_set().hash(h);
    }
}

impl<S: System> fmt::Display for Chord<S> {
    /// The chord symbol when the vocabulary has one; otherwise the root and the shape.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.symbol() {
            Some(s) => write!(f, "{s}"),
            None => write!(f, "{}{}", self.root, self.shape),
        }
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
        Chord::new(self, shape)
    }
}
impl<S: System> Add<&ChordShape<S>> for PitchClass<S> {
    type Output = Chord<S>;
    fn add(self, shape: &ChordShape<S>) -> Chord<S> {
        Chord::new(self, shape.clone())
    }
}

macro_rules! chord_transposition {
    ($ty:ident, $rhs:ty) => {
        impl<S: System> Add<$rhs> for $ty<S> {
            type Output = $ty<S>;
            fn add(self, i: $rhs) -> $ty<S> {
                self.transposed(i.into())
            }
        }
        impl<S: System> Add<$rhs> for &$ty<S> {
            type Output = $ty<S>;
            fn add(self, i: $rhs) -> $ty<S> {
                self.transposed(i.into())
            }
        }
        impl<S: System> Sub<$rhs> for $ty<S> {
            type Output = $ty<S>;
            fn sub(self, i: $rhs) -> $ty<S> {
                self.transposed(-IntervalClass::from(i))
            }
        }
        impl<S: System> Sub<$rhs> for &$ty<S> {
            type Output = $ty<S>;
            fn sub(self, i: $rhs) -> $ty<S> {
                self.transposed(-IntervalClass::from(i))
            }
        }
    };
}
chord_transposition!(Chord, Interval<S>);
chord_transposition!(Chord, IntervalClass<S>);
chord_transposition!(SlashChord, Interval<S>);
chord_transposition!(SlashChord, IntervalClass<S>);

impl<S: System> BitOr<Interval<S>> for Chord<S> {
    type Output = Chord<S>;
    /// Add a tone at this interval above the root.
    fn bitor(self, i: Interval<S>) -> Chord<S> {
        self.with_tone(i)
    }
}
impl<S: System> BitOr<IntervalClass<S>> for Chord<S> {
    type Output = Chord<S>;
    /// Add a tone at this interval class above the root.
    fn bitor(self, i: IntervalClass<S>) -> Chord<S> {
        self.with_tone(i)
    }
}
impl<S: System> BitOr<PitchClass<S>> for Chord<S> {
    type Output = Chord<S>;
    /// Add a note.
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn bitor(self, p: PitchClass<S>) -> Chord<S> {
        let interval = p - self.root;
        self.with_tone(interval)
    }
}
impl<S: System> Sub<PitchClass<S>> for Chord<S> {
    type Output = Chord<S>;
    /// Omit a note (the root stays the reference).
    fn sub(self, p: PitchClass<S>) -> Chord<S> {
        match self.role_of(p) {
            Some(role) => self.without_role(role),
            None => self,
        }
    }
}
impl<S: System> BitAnd<&Chord<S>> for &Chord<S> {
    type Output = PitchClassSet<S>;
    /// Common tones.
    fn bitand(self, o: &Chord<S>) -> PitchClassSet<S> {
        &self.pitch_class_set() & &o.pitch_class_set()
    }
}

/// A chord over a bass note. When the bass is a chord tone this is an inversion (C/E is the first
/// inversion of C); otherwise it is a slash chord (C/D). Forgetting the bass gives the chord.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct SlashChord<S: System> {
    chord: Chord<S>,
    bass: PitchClass<S>,
}

impl<S: System> SlashChord<S> {
    /// The chord with the bass forgotten.
    pub fn chord(&self) -> &Chord<S> {
        &self.chord
    }

    /// The bass note.
    pub fn bass(&self) -> PitchClass<S> {
        self.bass
    }

    /// Which role is in the bass (0 is root position for a shape starting at the root), or None
    /// when the bass is not a chord tone.
    pub fn inversion(&self) -> Option<usize> {
        self.chord.role_of(self.bass)
    }

    /// The notes, bass included, with the root and bass forgotten.
    pub fn pitch_class_set(&self) -> PitchClassSet<S> {
        self.chord.pitch_class_set() | self.bass
    }

    fn transposed(&self, i: IntervalClass<S>) -> SlashChord<S> {
        SlashChord {
            chord: self.chord.transposed(i),
            bass: self.bass + i,
        }
    }
}

impl<S: System> fmt::Display for SlashChord<S> {
    /// C, C/E, C/G, C/D: the bass is written when it is not the root.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.bass == self.chord.root {
            write!(f, "{}", self.chord)
        } else {
            write!(f, "{}/{}", self.chord, self.bass)
        }
    }
}
impl<S: System> fmt::Debug for SlashChord<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Every rooted reading of a set with the given shapes: each shape on each root whose notes are
/// exactly the set. {C E G A} with the sixth and minor-seventh shapes reads as C6 and Am7.
pub fn readings_of<S: System>(set: &PitchClassSet<S>, shapes: &[ChordShape<S>]) -> Vec<Chord<S>> {
    let mut out: Vec<Chord<S>> = Vec::new();
    for shape in shapes {
        for root in set.notes() {
            let chord = root + shape;
            if &chord.pitch_class_set() == set && !out.contains(&chord) {
                out.push(chord);
            }
        }
    }
    out
}
