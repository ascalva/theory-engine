//! The four pitch objects: intervals and interval classes (vectors), pitches and pitch classes
//! (points). Pitches are displacements from the system's origin, stored as coordinates.

use crate::error::Error;
use crate::lattice::Vector;
use crate::system::{self, System};
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Add, Mul, Neg, Sub};
use std::str::FromStr;

macro_rules! object {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name<S: System> {
            v: Vector,
            _s: PhantomData<S>,
        }

        impl<S: System> $name<S> {
            /// The coordinates, as stored (no reduction).
            pub const fn raw(v: Vector) -> Self {
                $name { v, _s: PhantomData }
            }
            /// The coordinates.
            pub fn vector(&self) -> Vector {
                self.v
            }
            /// The coordinates the system uses (the first `RANK`).
            pub fn coords(&self) -> &[i64] {
                &self.v.0[..S::RANK]
            }
        }
    };
}

object!(
    /// A vector: the difference between two pitches.
    Interval
);
object!(
    /// An interval with its period forgotten.
    IntervalClass
);
object!(
    /// A point: a pitch, stored as its displacement from the system's origin.
    Pitch
);
object!(
    /// A pitch with its period forgotten.
    PitchClass
);

impl<S: System> Interval<S> {
    /// An interval from coordinates.
    pub fn new(coords: &[i64]) -> Self {
        Self::raw(Vector::from_slice(coords))
    }
    /// The zero interval.
    pub fn zero() -> Self {
        Self::raw(Vector::ZERO)
    }
    /// The period (octave, tritave, ...).
    pub fn period() -> Self {
        Self::raw(system::period::<S>())
    }
    /// Forget the period.
    pub fn class(self) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v)
    }
    /// The system's size of this interval.
    pub fn size(&self) -> f64 {
        S::size(&self.v)
    }
    /// How many whole periods the interval spans (floor).
    pub fn periods(&self) -> i64 {
        system::periods::<S>(&self.v)
    }
}

impl<S: System> IntervalClass<S> {
    /// The class of a vector.
    pub fn from_vector(v: Vector) -> Self {
        Self::raw(system::reduce::<S>(v))
    }
    /// A class from coordinates.
    pub fn new(coords: &[i64]) -> Self {
        Self::from_vector(Vector::from_slice(coords))
    }
    /// The zero class.
    pub fn zero() -> Self {
        Self::raw(Vector::ZERO)
    }
    /// The member of this class that lies in the first period (size in [0, period)).
    pub fn lift(self) -> Interval<S> {
        Interval::raw(system::lift::<S>(self.v))
    }
}

impl<S: System> Pitch<S> {
    /// A pitch from coordinates (its displacement from the origin).
    pub fn new(coords: &[i64]) -> Self {
        Self::raw(Vector::from_slice(coords))
    }
    /// The system's origin.
    pub fn origin() -> Self {
        Self::raw(Vector::ZERO)
    }
    /// Forget the period.
    pub fn class(self) -> PitchClass<S> {
        PitchClass::from_vector(self.v)
    }
    /// Which period the pitch lies in, counted from the origin (the octave number for note names).
    pub fn period_number(&self) -> i64 {
        system::periods::<S>(&self.v)
    }
}

impl<S: System> PitchClass<S> {
    /// The class of a vector.
    pub fn from_vector(v: Vector) -> Self {
        Self::raw(system::reduce::<S>(v))
    }
    /// A class from coordinates.
    pub fn new(coords: &[i64]) -> Self {
        Self::from_vector(Vector::from_slice(coords))
    }
    /// The class of the origin.
    pub fn origin() -> Self {
        Self::raw(Vector::ZERO)
    }
    /// The pitch of this class in period `n` (C at 4 is C4 for note names).
    pub fn at(self, n: i64) -> Pitch<S> {
        Pitch::raw(system::lift::<S>(self.v) + system::period::<S>() * n)
    }
}

// ------------------------------------------------------------------ arithmetic

impl<S: System> Add for Interval<S> {
    type Output = Interval<S>;
    fn add(self, o: Interval<S>) -> Interval<S> {
        Interval::raw(self.v + o.v)
    }
}
impl<S: System> Sub for Interval<S> {
    type Output = Interval<S>;
    fn sub(self, o: Interval<S>) -> Interval<S> {
        Interval::raw(self.v - o.v)
    }
}
impl<S: System> Neg for Interval<S> {
    type Output = Interval<S>;
    fn neg(self) -> Interval<S> {
        Interval::raw(-self.v)
    }
}
impl<S: System> Mul<i64> for Interval<S> {
    type Output = Interval<S>;
    fn mul(self, n: i64) -> Interval<S> {
        Interval::raw(self.v * n)
    }
}
impl<S: System> Mul<Interval<S>> for i64 {
    type Output = Interval<S>;
    fn mul(self, i: Interval<S>) -> Interval<S> {
        Interval::raw(i.v * self)
    }
}

impl<S: System> Add for IntervalClass<S> {
    type Output = IntervalClass<S>;
    fn add(self, o: IntervalClass<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v + o.v)
    }
}
impl<S: System> Add<Interval<S>> for IntervalClass<S> {
    type Output = IntervalClass<S>;
    fn add(self, o: Interval<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v + o.v)
    }
}
impl<S: System> Add<IntervalClass<S>> for Interval<S> {
    type Output = IntervalClass<S>;
    fn add(self, o: IntervalClass<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v + o.v)
    }
}
impl<S: System> Sub for IntervalClass<S> {
    type Output = IntervalClass<S>;
    fn sub(self, o: IntervalClass<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v - o.v)
    }
}
impl<S: System> Neg for IntervalClass<S> {
    type Output = IntervalClass<S>;
    fn neg(self) -> IntervalClass<S> {
        IntervalClass::from_vector(-self.v)
    }
}
impl<S: System> Mul<i64> for IntervalClass<S> {
    type Output = IntervalClass<S>;
    fn mul(self, n: i64) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v * n)
    }
}
impl<S: System> Mul<IntervalClass<S>> for i64 {
    type Output = IntervalClass<S>;
    fn mul(self, i: IntervalClass<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(i.v * self)
    }
}

impl<S: System> Add<Interval<S>> for Pitch<S> {
    type Output = Pitch<S>;
    fn add(self, i: Interval<S>) -> Pitch<S> {
        Pitch::raw(self.v + i.v)
    }
}
impl<S: System> Sub<Interval<S>> for Pitch<S> {
    type Output = Pitch<S>;
    fn sub(self, i: Interval<S>) -> Pitch<S> {
        Pitch::raw(self.v - i.v)
    }
}
impl<S: System> Sub for Pitch<S> {
    type Output = Interval<S>;
    fn sub(self, o: Pitch<S>) -> Interval<S> {
        Interval::raw(self.v - o.v)
    }
}

impl<S: System> Add<IntervalClass<S>> for PitchClass<S> {
    type Output = PitchClass<S>;
    fn add(self, i: IntervalClass<S>) -> PitchClass<S> {
        PitchClass::from_vector(self.v + i.v)
    }
}
impl<S: System> Add<Interval<S>> for PitchClass<S> {
    type Output = PitchClass<S>;
    fn add(self, i: Interval<S>) -> PitchClass<S> {
        PitchClass::from_vector(self.v + i.v)
    }
}
impl<S: System> Sub<IntervalClass<S>> for PitchClass<S> {
    type Output = PitchClass<S>;
    fn sub(self, i: IntervalClass<S>) -> PitchClass<S> {
        PitchClass::from_vector(self.v - i.v)
    }
}
impl<S: System> Sub<Interval<S>> for PitchClass<S> {
    type Output = PitchClass<S>;
    fn sub(self, i: Interval<S>) -> PitchClass<S> {
        PitchClass::from_vector(self.v - i.v)
    }
}
impl<S: System> Sub for PitchClass<S> {
    type Output = IntervalClass<S>;
    fn sub(self, o: PitchClass<S>) -> IntervalClass<S> {
        IntervalClass::from_vector(self.v - o.v)
    }
}

// ------------------------------------------------------------------ text

macro_rules! text {
    ($name:ident, $write:ident, $parse:ident, $what:literal, $make:expr) => {
        impl<S: System> fmt::Display for $name<S> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                S::$write(&self.v, f)
            }
        }
        impl<S: System> fmt::Debug for $name<S> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                S::$write(&self.v, f)
            }
        }
        impl<S: System> FromStr for $name<S> {
            type Err = Error;
            fn from_str(s: &str) -> Result<Self, Error> {
                let make: fn(Vector) -> $name<S> = $make;
                S::$parse(s).map(make).ok_or_else(|| Error::Parse {
                    what: $what,
                    input: s.to_string(),
                })
            }
        }
    };
}

text!(
    Interval,
    write_interval,
    parse_interval,
    "an interval",
    Interval::raw
);
text!(
    IntervalClass,
    write_interval_class,
    parse_interval_class,
    "an interval class",
    IntervalClass::from_vector
);
text!(Pitch, write_pitch, parse_pitch, "a pitch", Pitch::raw);
text!(
    PitchClass,
    write_pitch_class,
    parse_pitch_class,
    "a pitch class",
    PitchClass::from_vector
);
