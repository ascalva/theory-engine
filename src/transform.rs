//! Maps: the `Apply` trait, affine maps on pitch classes (translations, inversions,
//! multiplications), and contextual moves whose action depends on the chord.

use crate::chord::{Chord, Shape};
use crate::error::Error;
use crate::lattice::{Matrix, Vector};
use crate::pitch::{IntervalClass, PitchClass};
use crate::scale::{Degree, Mode, Numeral, Scale};
use crate::system::{self, System};
use std::fmt;
use std::marker::PhantomData;
use std::ops::Mul;
use std::sync::Arc;

/// Anything that maps values to values: scales, affine maps, moves, temperaments.
pub trait Apply<X> {
    /// The result type.
    type Output;
    /// Apply the map.
    fn apply(&self, x: X) -> Self::Output;
}

impl<S: System> Apply<Degree> for Scale<S> {
    type Output = PitchClass<S>;
    fn apply(&self, d: Degree) -> PitchClass<S> {
        self.note(d)
    }
}
impl<S: System> Apply<&Numeral> for Scale<S> {
    type Output = Chord<S>;
    fn apply(&self, n: &Numeral) -> Chord<S> {
        self.chord(n)
    }
}
impl<S: System> Apply<Numeral> for Scale<S> {
    type Output = Chord<S>;
    fn apply(&self, n: Numeral) -> Chord<S> {
        self.chord(&n)
    }
}

/// x ↦ Lx + c on pitch-class coordinates (measured from the origin), reduced by the period.
/// L preserves the period and is a bijection on classes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Affine<S: System> {
    linear: Matrix,
    shift: Vector,
    _s: PhantomData<S>,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl<S: System> Affine<S> {
    /// The identity.
    pub fn identity() -> Self {
        Affine {
            linear: Matrix::identity(S::RANK),
            shift: Vector::ZERO,
            _s: PhantomData,
        }
    }

    /// Transposition by an interval class.
    pub fn translation(i: impl Into<IntervalClass<S>>) -> Self {
        Affine {
            shift: i.into().vector(),
            ..Self::identity()
        }
    }

    /// The inversion that swaps a and b: p ↦ a + (b − p).
    pub fn inversion(a: PitchClass<S>, b: PitchClass<S>) -> Self {
        let shift = system::reduce::<S>(a.vector() + b.vector());
        Affine {
            linear: Matrix::scalar(S::RANK, -1),
            shift,
            _s: PhantomData,
        }
    }

    /// x ↦ Lx. Fails unless L sends the period to a multiple of itself and is a bijection on classes.
    pub fn linear(m: Matrix) -> Result<Self, Error> {
        let r = S::RANK;
        if m.rows() != r || m.cols() != r {
            return Err(Error::InvalidMap(format!(
                "{} needs a {r} × {r} matrix",
                S::NAME
            )));
        }
        let a = S::PERIOD_AXIS;
        let s = S::PERIOD_STEPS;
        if s != 0 && (0..r).any(|row| row != a && m.get(row, a) != 0) {
            return Err(Error::InvalidMap(
                "the period must map to a multiple of itself".into(),
            ));
        }
        let others: Vec<usize> = (0..r).filter(|&k| s == 0 || k != a).collect();
        let sub: Vec<Vec<i64>> = others
            .iter()
            .map(|&i| others.iter().map(|&j| m.get(i, j)).collect())
            .collect();
        let sub_rows: Vec<&[i64]> = sub.iter().map(|v| v.as_slice()).collect();
        let det = if others.is_empty() {
            1
        } else {
            Matrix::from_rows(&sub_rows).determinant()
        };
        let cyclic_ok = s <= 1 || gcd(m.get(a, a), s) == 1;
        if det.abs() != 1 || !cyclic_ok {
            return Err(Error::InvalidMap("not a bijection on pitch classes".into()));
        }
        Ok(Affine {
            linear: m,
            shift: Vector::ZERO,
            _s: PhantomData,
        })
    }

    /// x ↦ kx (for example ×7 in Equal<12>, which sends the chromatic circle to the circle of fifths).
    pub fn multiply(k: i64) -> Result<Self, Error> {
        Self::linear(Matrix::scalar(S::RANK, k))
    }

    /// The linear part.
    pub fn linear_part(&self) -> &Matrix {
        &self.linear
    }

    /// The shift (the image of the origin).
    pub fn shift(&self) -> IntervalClass<S> {
        IntervalClass::from_vector(self.shift)
    }

    fn map_vector(&self, v: &Vector) -> Vector {
        system::reduce::<S>(self.linear.apply(v) + self.shift)
    }
}

impl<S: System> Mul for Affine<S> {
    type Output = Affine<S>;
    /// Composition: (f * g) applies g first, then f.
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn mul(self, g: Affine<S>) -> Affine<S> {
        Affine {
            linear: self.linear.compose(&g.linear),
            shift: system::reduce::<S>(self.linear.apply(&g.shift) + self.shift),
            _s: PhantomData,
        }
    }
}

impl<S: System> Apply<PitchClass<S>> for Affine<S> {
    type Output = PitchClass<S>;
    fn apply(&self, p: PitchClass<S>) -> PitchClass<S> {
        PitchClass::raw(self.map_vector(&p.vector()))
    }
}
impl<S: System> Apply<&Chord<S>> for Affine<S> {
    type Output = Chord<S>;
    fn apply(&self, c: &Chord<S>) -> Chord<S> {
        c.iter().map(|&p| self.apply(p)).collect()
    }
}
impl<S: System> Apply<Chord<S>> for Affine<S> {
    type Output = Chord<S>;
    fn apply(&self, c: Chord<S>) -> Chord<S> {
        self.apply(&c)
    }
}
impl<S: System> Apply<&Scale<S>> for Affine<S> {
    type Output = Scale<S>;
    /// The image scale: its tonic is the image of the tonic, and its notes are the images of the
    /// notes, reordered by size above the new tonic.
    fn apply(&self, sc: &Scale<S>) -> Scale<S> {
        let tonic = self.apply(sc.tonic());
        let mut steps: Vec<Vector> = sc
            .notes()
            .iter()
            .map(|&p| system::lift::<S>((self.apply(p) - tonic).vector()))
            .collect();
        system::sort_by_order::<S>(&mut steps);
        let mode = Mode::new(steps.into_iter().map(crate::pitch::Interval::raw))
            .expect("an affine bijection sends a mode to a mode");
        Scale::new(tonic, mode)
    }
}

impl<S: System> fmt::Debug for Affine<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = self.shift();
        if self.linear == Matrix::identity(S::RANK) {
            write!(f, "T({c})")
        } else if self.linear == Matrix::scalar(S::RANK, -1) {
            write!(f, "I({c})")
        } else {
            write!(f, "x ↦ {:?}x + {c}", self.linear)
        }
    }
}
impl<S: System> fmt::Display for Affine<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Transposition by an interval or interval class.
pub fn transpose<S: System>(i: impl Into<IntervalClass<S>>) -> Affine<S> {
    Affine::translation(i)
}

/// The inversion that swaps a and b: p ↦ a + (b − p). Negative harmony in C is `inv(C, G)`.
pub fn inv<S: System>(a: PitchClass<S>, b: PitchClass<S>) -> Affine<S> {
    Affine::inversion(a, b)
}

type MoveFn<S> = dyn Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync;

/// A map on chords whose action may depend on the chord, and which can fail.
#[derive(Clone)]
pub struct Move<S: System> {
    name: Arc<str>,
    f: Arc<MoveFn<S>>,
}

impl<S: System> Move<S> {
    /// A move from a name and a function.
    pub fn new(
        name: impl Into<String>,
        f: impl Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync + 'static,
    ) -> Self {
        Move {
            name: Arc::from(name.into()),
            f: Arc::new(f),
        }
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<S: System> From<Affine<S>> for Move<S> {
    fn from(a: Affine<S>) -> Move<S> {
        Move::new(format!("{a}"), move |c| Ok(a.apply(c)))
    }
}

impl<S: System> Mul for Move<S> {
    type Output = Move<S>;
    /// Composition: (f * g) applies g first, then f.
    fn mul(self, g: Move<S>) -> Move<S> {
        let name = format!("{}{}", self.name, g.name);
        Move::new(name, move |c| (self.f)(&(g.f)(c)?))
    }
}
impl<S: System> Mul<Affine<S>> for Move<S> {
    type Output = Move<S>;
    fn mul(self, g: Affine<S>) -> Move<S> {
        self * Move::from(g)
    }
}
impl<S: System> Mul<Move<S>> for Affine<S> {
    type Output = Move<S>;
    fn mul(self, g: Move<S>) -> Move<S> {
        Move::from(self) * g
    }
}

impl<S: System> Apply<&Chord<S>> for Move<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: &Chord<S>) -> Result<Chord<S>, Error> {
        (self.f)(c)
    }
}
impl<S: System> Apply<Chord<S>> for Move<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: Chord<S>) -> Result<Chord<S>, Error> {
        (self.f)(&c)
    }
}

impl<S: System> fmt::Debug for Move<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}
impl<S: System> fmt::Display for Move<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// The tones of `chord` in the role order of `genus`: the single transposed or inverted copy of
/// the genus that equals the chord. Fails when there is none, or more than one (a symmetric
/// chord, whose roles are ambiguous).
pub fn roles<S: System>(chord: &Chord<S>, genus: &Shape<S>) -> Result<Vec<PitchClass<S>>, Error> {
    let tones = genus.tones();
    let Some(&first) = tones.first() else {
        return Err(Error::NotInGenus);
    };
    let mut found: Vec<Vec<PitchClass<S>>> = Vec::new();
    for &q in chord {
        let up: Vec<_> = tones.iter().map(|&t| (q - first) + t).collect();
        let down: Vec<_> = tones.iter().map(|&t| (q + first) - t).collect();
        for seq in [up, down] {
            if !found.contains(&seq) && Chord::new(seq.iter().copied()) == *chord {
                found.push(seq);
            }
        }
    }
    match found.len() {
        0 => Err(Error::NotInGenus),
        1 => Ok(found.pop().expect("one match")),
        _ => Err(Error::AmbiguousRoles),
    }
}

/// The contextual inversion about the tones in roles i and j of `genus`. With a major-triad genus,
/// (0, 2) is P, (1, 2) is L and (0, 1) is R, in any system.
pub fn contextual<S: System>(i: usize, j: usize, genus: &Shape<S>) -> Move<S> {
    assert!(
        i < genus.len() && j < genus.len(),
        "roles {i} and {j} must be tones of the genus"
    );
    let g = genus.clone();
    Move::new(format!("K{i}{j}"), move |c| {
        let r = roles(c, &g)?;
        Ok(inv(r[i], r[j]).apply(c))
    })
}

/// P, L and R for a major-triad genus (root, third, fifth).
pub fn plr<S: System>(major_triad: &Shape<S>) -> [Move<S>; 3] {
    let named = |i, j, n: &str| {
        let k = contextual(i, j, major_triad);
        Move {
            name: Arc::from(n),
            f: k.f,
        }
    };
    [named(0, 2, "P"), named(1, 2, "L"), named(0, 1, "R")]
}
