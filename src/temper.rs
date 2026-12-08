//! Temperaments: homomorphisms between systems, given by integer matrices.

use crate::chord::Chord;
use crate::error::Error;
use crate::lattice::Matrix;
use crate::pitch::{Interval, IntervalClass, Pitch, PitchClass};
use crate::scale::{Mode, Scale};
use crate::system::{self, System};
use crate::systems::{Equal, Ji, Names, ji::PRIMES};
use crate::transform::Apply;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Mul;

/// A homomorphism from A's intervals to B's. A's period must land on a multiple of B's period, so
/// the map also sends pitch classes to pitch classes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Temper<A: System, B: System> {
    m: Matrix,
    _p: PhantomData<(A, B)>,
}

impl<A: System, B: System> Temper<A, B> {
    /// A temperament from its matrix: one row per coordinate of B, one column per coordinate of A.
    pub fn new(rows: &[&[i64]]) -> Result<Self, Error> {
        Self::from_matrix(Matrix::from_rows(rows))
    }

    /// A temperament from a matrix.
    pub fn from_matrix(m: Matrix) -> Result<Self, Error> {
        if m.rows() != B::RANK || m.cols() != A::RANK {
            return Err(Error::InvalidMap(format!(
                "{} → {} needs {} rows and {} columns",
                A::NAME,
                B::NAME,
                B::RANK,
                A::RANK
            )));
        }
        if A::PERIOD_STEPS != 0 {
            let image = m.apply(&system::period::<A>());
            let ok = if B::PERIOD_STEPS == 0 {
                image.is_zero()
            } else {
                let lands_on_axis = (0..B::RANK).all(|k| k == B::PERIOD_AXIS || image.get(k) == 0);
                lands_on_axis && image.get(B::PERIOD_AXIS) % B::PERIOD_STEPS == 0
            };
            if !ok {
                return Err(Error::InvalidMap(format!(
                    "the period of {} must land on a multiple of the period of {}",
                    A::NAME,
                    B::NAME
                )));
            }
        }
        Ok(Temper { m, _p: PhantomData })
    }

    /// The matrix.
    pub fn matrix(&self) -> &Matrix {
        &self.m
    }

    /// A basis of the intervals the map sends to zero (the commas it tempers out).
    pub fn kernel(&self) -> Vec<Interval<A>> {
        self.m.kernel().into_iter().map(Interval::raw).collect()
    }

    /// True when the map sends a and b to the same interval.
    pub fn identifies(&self, a: &Interval<A>, b: &Interval<A>) -> bool {
        self.m.apply(&(a.vector() - b.vector())).is_zero()
    }
}

impl<A: System, B: System> fmt::Debug for Temper<A, B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} → {} {:?}", A::NAME, B::NAME, self.m)
    }
}

impl<A: System, B: System, C: System> Mul<Temper<A, B>> for Temper<B, C> {
    type Output = Temper<A, C>;
    /// Composition: (g * f) applies f first, then g.
    fn mul(self, f: Temper<A, B>) -> Temper<A, C> {
        Temper {
            m: self.m.compose(&f.m),
            _p: PhantomData,
        }
    }
}

impl<A: System, B: System> Apply<Interval<A>> for Temper<A, B> {
    type Output = Interval<B>;
    fn apply(&self, i: Interval<A>) -> Interval<B> {
        Interval::raw(self.m.apply(&i.vector()))
    }
}
impl<A: System, B: System> Apply<IntervalClass<A>> for Temper<A, B> {
    type Output = IntervalClass<B>;
    fn apply(&self, i: IntervalClass<A>) -> IntervalClass<B> {
        IntervalClass::from_vector(self.m.apply(&i.vector()))
    }
}
impl<A: System, B: System> Apply<Pitch<A>> for Temper<A, B> {
    type Output = Pitch<B>;
    fn apply(&self, p: Pitch<A>) -> Pitch<B> {
        Pitch::raw(self.m.apply(&p.vector()))
    }
}
impl<A: System, B: System> Apply<PitchClass<A>> for Temper<A, B> {
    type Output = PitchClass<B>;
    fn apply(&self, p: PitchClass<A>) -> PitchClass<B> {
        PitchClass::from_vector(self.m.apply(&p.vector()))
    }
}
impl<A: System, B: System> Apply<&Chord<A>> for Temper<A, B> {
    type Output = Chord<B>;
    fn apply(&self, c: &Chord<A>) -> Chord<B> {
        c.iter().map(|&p| self.apply(p)).collect()
    }
}
impl<A: System, B: System> Apply<&Scale<A>> for Temper<A, B> {
    type Output = Result<Scale<B>, Error>;
    /// The image scale. Fails when two notes become one or the order changes.
    fn apply(&self, s: &Scale<A>) -> Result<Scale<B>, Error> {
        let mode = Mode::new(s.mode().steps().iter().map(|&i| self.apply(i)))?;
        Ok(Scale::new(self.apply(s.tonic()), mode))
    }
}

impl<const N: i64> Temper<Names, Equal<N>> {
    /// Note names in N equal steps, with a fifth of `fifth` steps.
    pub fn with_fifth(fifth: i64) -> Self {
        Temper::new(&[&[fifth, N]]).expect("an octave of N steps")
    }
}

impl Temper<Ji<3>, Names> {
    /// Meantone: 5-limit just intonation to note names (2 → P8, 3 → P8 + P5, 5 → two octaves + M3).
    pub fn meantone() -> Self {
        Temper::new(&[&[0, 1, 4], &[1, 1, 0]]).expect("the octave maps to the octave")
    }
}

impl<const R: usize, const N: i64> Temper<Ji<R>, Equal<N>> {
    /// Each prime to its nearest number of steps (the patent val).
    pub fn patent() -> Self {
        let row: Vec<i64> = PRIMES[..R]
            .iter()
            .map(|&p| (N as f64 * (p as f64).log2()).round() as i64)
            .collect();
        Temper::new(&[&row]).expect("2 maps to N steps")
    }
}
