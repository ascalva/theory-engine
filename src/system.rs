//! A system fixes what coordinates mean: rank, period (equivalence), size, and notation.

use crate::lattice::{LatticeVector, MAX_RANK};
use std::fmt;
use std::hash::Hash;

/// A pitch system. Implement it on a unit struct to add a system; every type in the crate is
/// generic over it, so values from different systems cannot be mixed without an explicit map.
pub trait System: Copy + Eq + Ord + Hash + fmt::Debug + Default + Send + Sync + 'static {
    /// Number of coordinates, at most [`MAX_RANK`].
    const RANK: usize;
    /// The coordinate axis that carries the period.
    const PERIOD_AXIS: usize;
    /// The period is this many steps along `PERIOD_AXIS`. Zero means no equivalence.
    const PERIOD_STEPS: i64;
    /// A short name for messages.
    const NAME: &'static str;

    /// The system's own measure of interval size. It must be linear and positive on the period.
    /// It numbers periods (octave numbers) and lifts a class into the first period.
    fn size(v: &LatticeVector) -> f64;

    /// A secondary order for display when sizes tie.
    fn display_tiebreak(_v: &LatticeVector) -> f64 {
        0.0
    }

    /// Print an interval.
    fn write_interval(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_coords::<Self>(v, f)
    }
    /// Print an interval class (given by its canonical representative).
    fn write_interval_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_coords::<Self>(v, f)
    }
    /// Print a pitch (given as its displacement from the system's origin).
    fn write_pitch(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_coords::<Self>(v, f)
    }
    /// Print a pitch class.
    fn write_pitch_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_coords::<Self>(v, f)
    }
    /// Every chord symbol the system's vocabulary has for a set of pitch classes.
    fn chord_symbols(_notes: &[LatticeVector]) -> Vec<String> {
        Vec::new()
    }
    /// The chord symbol for these notes read from this root, if the vocabulary has one.
    fn rooted_chord_symbol(_root: &LatticeVector, _notes: &[LatticeVector]) -> Option<String> {
        None
    }
    /// A name for a mode (given by its intervals above the tonic), if the vocabulary has one.
    fn mode_name(_intervals: &[LatticeVector]) -> Option<String> {
        None
    }

    /// Parse an interval.
    fn parse_interval(s: &str) -> Option<LatticeVector> {
        parse_coords::<Self>(s)
    }
    /// Parse an interval class.
    fn parse_interval_class(s: &str) -> Option<LatticeVector> {
        Self::parse_interval(s)
    }
    /// Parse a pitch.
    fn parse_pitch(s: &str) -> Option<LatticeVector> {
        parse_coords::<Self>(s)
    }
    /// Parse a pitch class.
    fn parse_pitch_class(s: &str) -> Option<LatticeVector> {
        Self::parse_pitch(s)
    }
}

/// The period as a vector.
pub fn period<S: System>() -> LatticeVector {
    LatticeVector::along_axis(S::PERIOD_AXIS, S::PERIOD_STEPS)
}

/// The canonical representative of v's class: the period coordinate reduced modulo the period.
pub fn class_representative<S: System>(v: LatticeVector) -> LatticeVector {
    if S::PERIOD_STEPS == 0 {
        return v;
    }
    let mut c = v.0;
    c[S::PERIOD_AXIS] = c[S::PERIOD_AXIS].rem_euclid(S::PERIOD_STEPS);
    LatticeVector(c)
}

/// How many whole periods v spans, by the system's size (floor). Zero without a period.
pub fn whole_periods<S: System>(v: &LatticeVector) -> i64 {
    if S::PERIOD_STEPS == 0 {
        return 0;
    }
    let p = S::size(&period::<S>());
    (S::size(v) / p + 1e-9).floor() as i64
}

/// The member of v's class whose size lies in [0, period): the class lifted into the first period.
pub fn lift_into_first_period<S: System>(v: LatticeVector) -> LatticeVector {
    v - period::<S>() * whole_periods::<S>(&v)
}

/// The size of v's class measured the short way round: from minus half a period to half a period
/// (just the size when the system has no period).
pub fn signed_size<S: System>(v: LatticeVector) -> f64 {
    if S::PERIOD_STEPS == 0 {
        return S::size(&v);
    }
    let period_size = S::size(&period::<S>());
    let s = S::size(&lift_into_first_period::<S>(v));
    if s > period_size / 2.0 {
        s - period_size
    } else {
        s
    }
}

/// Display order of a vector: size, then the tiebreak.
pub fn display_order_key<S: System>(v: &LatticeVector) -> (f64, f64) {
    (S::size(v), S::display_tiebreak(v))
}

/// Sort vectors by the system's display order.
pub fn sort_for_display<S: System>(vs: &mut [LatticeVector]) {
    vs.sort_by(|a, b| {
        let (ka, kb) = (display_order_key::<S>(a), display_order_key::<S>(b));
        ka.partial_cmp(&kb)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
}

fn write_coords<S: System>(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "[")?;
    for (k, x) in v.0.iter().take(S::RANK.min(MAX_RANK)).enumerate() {
        if k > 0 {
            write!(f, " ")?;
        }
        write!(f, "{x}")?;
    }
    write!(f, "]")
}

fn parse_coords<S: System>(s: &str) -> Option<LatticeVector> {
    let inner = s.trim().strip_prefix('[')?.strip_suffix(']')?;
    let xs: Vec<i64> = inner
        .split_whitespace()
        .map(|t| t.parse().ok())
        .collect::<Option<_>>()?;
    (xs.len() == S::RANK).then(|| LatticeVector::from_coordinates(&xs))
}
