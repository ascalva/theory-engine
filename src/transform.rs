//! Maps: the `Apply` trait, affine maps on pitch classes (transpositions, reflections,
//! multiplications), and contextual moves whose action depends on the chord.

use crate::chord::{Chord, ChordShape};
use crate::error::Error;
use crate::lattice::{IntegerMatrix, LatticeVector};
use crate::pitch::{IntervalClass, PitchClass};
use crate::scale::{Mode, RomanNumeral, Scale, ScaleDegree};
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

impl<S: System> Apply<ScaleDegree> for Scale<S> {
    type Output = PitchClass<S>;
    fn apply(&self, d: ScaleDegree) -> PitchClass<S> {
        self.note_at(d)
    }
}
impl<S: System> Apply<&RomanNumeral> for Scale<S> {
    type Output = Chord<S>;
    fn apply(&self, n: &RomanNumeral) -> Chord<S> {
        self.chord_of(n)
    }
}
impl<S: System> Apply<RomanNumeral> for Scale<S> {
    type Output = Chord<S>;
    fn apply(&self, n: RomanNumeral) -> Chord<S> {
        self.chord_of(&n)
    }
}

/// x ↦ Lx + c on pitch-class coordinates (measured from the origin), reduced by the period.
/// L preserves the period and is a bijection on classes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AffineMap<S: System> {
    linear: IntegerMatrix,
    shift: LatticeVector,
    _s: PhantomData<S>,
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl<S: System> AffineMap<S> {
    /// The identity.
    pub fn identity() -> Self {
        AffineMap {
            linear: IntegerMatrix::identity(S::RANK),
            shift: LatticeVector::ZERO,
            _s: PhantomData,
        }
    }

    /// Transposition by an interval class.
    pub fn transposition(i: impl Into<IntervalClass<S>>) -> Self {
        AffineMap {
            shift: i.into().vector(),
            ..Self::identity()
        }
    }

    /// The reflection that swaps a and b: p ↦ a + (b − p). Set theory calls this an inversion; the
    /// name here keeps it apart from chord inversions (which note is in the bass).
    pub fn reflection(a: PitchClass<S>, b: PitchClass<S>) -> Self {
        let shift = system::class_representative::<S>(a.vector() + b.vector());
        AffineMap {
            linear: IntegerMatrix::scalar(S::RANK, -1),
            shift,
            _s: PhantomData,
        }
    }

    /// x ↦ Lx. Fails unless L sends the period to a multiple of itself and is a bijection on classes.
    pub fn from_linear_part(m: IntegerMatrix) -> Result<Self, Error> {
        let r = S::RANK;
        if m.rows() != r || m.cols() != r {
            return Err(Error::InvalidMap(format!(
                "{} needs a {r} × {r} matrix",
                S::NAME
            )));
        }
        let a = S::PERIOD_AXIS;
        let s = S::PERIOD_STEPS;
        if s != 0 && (0..r).any(|row| row != a && m.entry(row, a) != 0) {
            return Err(Error::InvalidMap(
                "the period must map to a multiple of itself".into(),
            ));
        }
        let others: Vec<usize> = (0..r).filter(|&k| s == 0 || k != a).collect();
        let sub: Vec<Vec<i64>> = others
            .iter()
            .map(|&i| others.iter().map(|&j| m.entry(i, j)).collect())
            .collect();
        let sub_rows: Vec<&[i64]> = sub.iter().map(|v| v.as_slice()).collect();
        let det = if others.is_empty() {
            1
        } else {
            IntegerMatrix::from_rows(&sub_rows).determinant()
        };
        let cyclic_ok = s <= 1 || gcd(m.entry(a, a), s) == 1;
        if det.abs() != 1 || !cyclic_ok {
            return Err(Error::InvalidMap("not a bijection on pitch classes".into()));
        }
        Ok(AffineMap {
            linear: m,
            shift: LatticeVector::ZERO,
            _s: PhantomData,
        })
    }

    /// x ↦ kx (for example ×7 in EqualDivision<12>, which sends the chromatic circle to the circle of fifths).
    pub fn multiplication(k: i64) -> Result<Self, Error> {
        Self::from_linear_part(IntegerMatrix::scalar(S::RANK, k))
    }

    /// The linear part.
    pub fn linear_part(&self) -> &IntegerMatrix {
        &self.linear
    }

    /// The shift (the image of the origin).
    pub fn shift(&self) -> IntervalClass<S> {
        IntervalClass::from_vector(self.shift)
    }

    fn map_vector(&self, v: &LatticeVector) -> LatticeVector {
        system::class_representative::<S>(self.linear.apply(v) + self.shift)
    }
}

impl<S: System> Mul for AffineMap<S> {
    type Output = AffineMap<S>;
    /// Composition: (f * g) applies g first, then f.
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn mul(self, g: AffineMap<S>) -> AffineMap<S> {
        AffineMap {
            linear: self.linear.compose(&g.linear),
            shift: system::class_representative::<S>(self.linear.apply(&g.shift) + self.shift),
            _s: PhantomData,
        }
    }
}

impl<S: System> Apply<PitchClass<S>> for AffineMap<S> {
    type Output = PitchClass<S>;
    fn apply(&self, p: PitchClass<S>) -> PitchClass<S> {
        PitchClass::raw(self.map_vector(&p.vector()))
    }
}
impl<S: System> Apply<&Chord<S>> for AffineMap<S> {
    type Output = Chord<S>;
    fn apply(&self, c: &Chord<S>) -> Chord<S> {
        c.iter().map(|&p| self.apply(p)).collect()
    }
}
impl<S: System> Apply<Chord<S>> for AffineMap<S> {
    type Output = Chord<S>;
    fn apply(&self, c: Chord<S>) -> Chord<S> {
        self.apply(&c)
    }
}
impl<S: System> Apply<&Scale<S>> for AffineMap<S> {
    type Output = Scale<S>;
    /// The image scale: its tonic is the image of the tonic, and its notes are the images of the
    /// notes, reordered by size above the new tonic.
    fn apply(&self, sc: &Scale<S>) -> Scale<S> {
        let tonic = self.apply(sc.tonic());
        let mut steps: Vec<LatticeVector> = sc
            .notes()
            .iter()
            .map(|&p| system::lift_into_first_period::<S>((self.apply(p) - tonic).vector()))
            .collect();
        system::sort_for_display::<S>(&mut steps);
        let mode = Mode::from_intervals(steps.into_iter().map(crate::pitch::Interval::raw))
            .expect("an affine bijection sends a mode to a mode");
        Scale::new(tonic, mode)
    }
}

impl<S: System> fmt::Debug for AffineMap<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = self.shift();
        if self.linear == IntegerMatrix::identity(S::RANK) {
            write!(f, "transposition({c})")
        } else if self.linear == IntegerMatrix::scalar(S::RANK, -1) {
            write!(f, "reflection({c})")
        } else {
            write!(f, "x ↦ {:?}x + {c}", self.linear)
        }
    }
}
impl<S: System> fmt::Display for AffineMap<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Transposition by an interval or interval class.
pub fn transposition<S: System>(i: impl Into<IntervalClass<S>>) -> AffineMap<S> {
    AffineMap::transposition(i)
}

/// The reflection that swaps a and b: p ↦ a + (b − p). Negative harmony in C is `reflection(C, G)`.
pub fn reflection<S: System>(a: PitchClass<S>, b: PitchClass<S>) -> AffineMap<S> {
    AffineMap::reflection(a, b)
}

type ChordMoveFn<S> = dyn Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync;

/// A map on chords whose action may depend on the chord, and which can fail.
#[derive(Clone)]
pub struct ChordMove<S: System> {
    name: Arc<str>,
    f: Arc<ChordMoveFn<S>>,
}

impl<S: System> ChordMove<S> {
    /// A move from a name and a function.
    pub fn new(
        name: impl Into<String>,
        f: impl Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync + 'static,
    ) -> Self {
        ChordMove {
            name: Arc::from(name.into()),
            f: Arc::new(f),
        }
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<S: System> From<AffineMap<S>> for ChordMove<S> {
    fn from(a: AffineMap<S>) -> ChordMove<S> {
        ChordMove::new(format!("{a}"), move |c| Ok(a.apply(c)))
    }
}

impl<S: System> Mul for ChordMove<S> {
    type Output = ChordMove<S>;
    /// Composition: (f * g) applies g first, then f.
    fn mul(self, g: ChordMove<S>) -> ChordMove<S> {
        let name = format!("{} ∘ {}", self.name, g.name);
        ChordMove::new(name, move |c| (self.f)(&(g.f)(c)?))
    }
}
impl<S: System> Mul<AffineMap<S>> for ChordMove<S> {
    type Output = ChordMove<S>;
    fn mul(self, g: AffineMap<S>) -> ChordMove<S> {
        self * ChordMove::from(g)
    }
}
impl<S: System> Mul<ChordMove<S>> for AffineMap<S> {
    type Output = ChordMove<S>;
    fn mul(self, g: ChordMove<S>) -> ChordMove<S> {
        ChordMove::from(self) * g
    }
}

impl<S: System> Apply<&Chord<S>> for ChordMove<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: &Chord<S>) -> Result<Chord<S>, Error> {
        (self.f)(c)
    }
}
impl<S: System> Apply<Chord<S>> for ChordMove<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: Chord<S>) -> Result<Chord<S>, Error> {
        (self.f)(&c)
    }
}

impl<S: System> fmt::Debug for ChordMove<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}
impl<S: System> fmt::Display for ChordMove<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// The tones of `chord` in the role order of `genus`: the single transposed or reflected copy of
/// the genus that equals the chord. Fails when there is none, or more than one (a symmetric
/// chord, whose roles are ambiguous).
pub fn tone_roles<S: System>(
    chord: &Chord<S>,
    genus: &ChordShape<S>,
) -> Result<Vec<PitchClass<S>>, Error> {
    let tones = genus.tones();
    let Some(&first) = tones.first() else {
        return Err(Error::NotInGenus);
    };
    let mut found: Vec<Vec<PitchClass<S>>> = Vec::new();
    for &q in chord {
        let up: Vec<_> = tones.iter().map(|&t| (q - first) + t).collect();
        let down: Vec<_> = tones.iter().map(|&t| (q + first) - t).collect();
        for seq in [up, down] {
            if !found.contains(&seq) && Chord::from_notes(seq.iter().copied()) == *chord {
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

/// The contextual reflection about the tones in roles i and j of `genus` (neo-Riemannian theory
/// calls it a contextual inversion). With a major-triad genus, (0, 2) is parallel, (1, 2)
/// leading-tone exchange and (0, 1) relative, in any system.
pub fn contextual_reflection<S: System>(i: usize, j: usize, genus: &ChordShape<S>) -> ChordMove<S> {
    assert!(
        i < genus.len() && j < genus.len(),
        "tone_roles {i} and {j} must be tones of the genus"
    );
    let g = genus.clone();
    ChordMove::new(format!("contextual_reflection({i}, {j})"), move |c| {
        let r = tone_roles(c, &g)?;
        Ok(reflection(r[i], r[j]).apply(c))
    })
}

/// The neo-Riemannian moves on triads: each fixes two tones and moves the third.
#[derive(Clone, Debug)]
pub struct NeoRiemannianMoves<S: System> {
    /// Parallel: fixes the root and fifth (C major and C minor).
    pub parallel: ChordMove<S>,
    /// Leading-tone exchange: fixes the third and fifth of a major triad (C major and E minor).
    pub leading_tone_exchange: ChordMove<S>,
    /// Relative: fixes the root and third of a major triad (C major and A minor).
    pub relative: ChordMove<S>,
}

/// The neo-Riemannian moves for a major-triad genus (root, third, fifth), in any system: contextual
/// reflections about roles (0, 2), (1, 2) and (0, 1).
pub fn neo_riemannian<S: System>(major_triad: &ChordShape<S>) -> NeoRiemannianMoves<S> {
    let named = |i, j, name: &str| {
        let k = contextual_reflection(i, j, major_triad);
        ChordMove {
            name: Arc::from(name),
            f: k.f,
        }
    };
    NeoRiemannianMoves {
        parallel: named(0, 2, "parallel"),
        leading_tone_exchange: named(1, 2, "leading_tone_exchange"),
        relative: named(0, 1, "relative"),
    }
}
