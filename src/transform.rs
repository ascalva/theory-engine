//! Maps: the `Apply` trait, affine maps on pitch classes (transpositions, reflections,
//! multiplications), and contextual moves whose action depends on the chord.

use crate::chord::{Chord, ChordShape, PitchClassSet, SlashChord, readings_of};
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
impl<S: System> Apply<&PitchClassSet<S>> for AffineMap<S> {
    type Output = PitchClassSet<S>;
    fn apply(&self, c: &PitchClassSet<S>) -> PitchClassSet<S> {
        c.map(|p| self.apply(p))
    }
}
impl<S: System> Apply<PitchClassSet<S>> for AffineMap<S> {
    type Output = PitchClassSet<S>;
    fn apply(&self, c: PitchClassSet<S>) -> PitchClassSet<S> {
        self.apply(&c)
    }
}
impl<S: System> Apply<&Chord<S>> for AffineMap<S> {
    type Output = Chord<S>;
    /// The root follows the map and the shape's intervals go through its linear part: a
    /// transposition keeps the shape, a reflection mirrors it. A reflected major triad is rooted on
    /// the image of its root (its dual root); re-read the notes with `readings_of` for the
    /// conventional root.
    fn apply(&self, c: &Chord<S>) -> Chord<S> {
        let shape = ChordShape::from_intervals(
            c.shape()
                .tones()
                .iter()
                .map(|t| IntervalClass::from_vector(self.linear.apply(&t.vector()))),
        );
        Chord::new(self.apply(c.root()), shape)
    }
}
impl<S: System> Apply<&SlashChord<S>> for AffineMap<S> {
    type Output = SlashChord<S>;
    fn apply(&self, c: &SlashChord<S>) -> SlashChord<S> {
        self.apply(c.chord()).over(self.apply(c.bass()))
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

type SetMoveFn<S> = dyn Fn(&PitchClassSet<S>) -> Result<PitchClassSet<S>, Error> + Send + Sync;
type RootedMoveFn<S> = dyn Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync;

/// A map whose action may depend on the chord, and which can fail. It acts on pitch-class sets and
/// on rooted chords. A contextual move re-reads its result with a family of shapes (major and minor
/// for P, L and R), which gives the result its root.
#[derive(Clone)]
pub struct ChordMove<S: System> {
    name: Arc<str>,
    on_sets: Arc<SetMoveFn<S>>,
    on_chords: Arc<RootedMoveFn<S>>,
}

impl<S: System> ChordMove<S> {
    /// A move from its action on sets and its action on rooted chords.
    pub fn new(
        name: impl Into<String>,
        on_sets: impl Fn(&PitchClassSet<S>) -> Result<PitchClassSet<S>, Error> + Send + Sync + 'static,
        on_chords: impl Fn(&Chord<S>) -> Result<Chord<S>, Error> + Send + Sync + 'static,
    ) -> Self {
        ChordMove {
            name: Arc::from(name.into()),
            on_sets: Arc::new(on_sets),
            on_chords: Arc::new(on_chords),
        }
    }

    /// A move given by its action on sets. On a rooted chord it acts on the chord's notes and
    /// re-reads the result with `family`, which must give exactly one reading.
    pub fn rerooted_by(
        name: impl Into<String>,
        on_sets: impl Fn(&PitchClassSet<S>) -> Result<PitchClassSet<S>, Error> + Send + Sync + 'static,
        family: Vec<ChordShape<S>>,
    ) -> Self {
        let on_sets: Arc<SetMoveFn<S>> = Arc::new(on_sets);
        let sets = on_sets.clone();
        let on_chords: Arc<RootedMoveFn<S>> = Arc::new(move |c: &Chord<S>| {
            let image = sets(&c.pitch_class_set())?;
            let mut readings = readings_of(&image, &family);
            match readings.len() {
                1 => Ok(readings.pop().expect("one reading")),
                0 => Err(Error::NotInGenus),
                _ => Err(Error::AmbiguousRoles),
            }
        });
        ChordMove {
            name: Arc::from(name.into()),
            on_sets,
            on_chords,
        }
    }

    /// The name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl<S: System> From<AffineMap<S>> for ChordMove<S> {
    fn from(a: AffineMap<S>) -> ChordMove<S> {
        ChordMove::new(
            format!("{a}"),
            move |c: &PitchClassSet<S>| Ok(a.apply(c)),
            move |c: &Chord<S>| Ok(a.apply(c)),
        )
    }
}

impl<S: System> Mul for ChordMove<S> {
    type Output = ChordMove<S>;
    /// Composition: (f * g) applies g first, then f.
    fn mul(self, g: ChordMove<S>) -> ChordMove<S> {
        let name = format!("{} ∘ {}", self.name, g.name);
        let (f_sets, g_sets) = (self.on_sets.clone(), g.on_sets.clone());
        let (f_chords, g_chords) = (self.on_chords, g.on_chords);
        ChordMove {
            name: Arc::from(name),
            on_sets: Arc::new(move |c: &PitchClassSet<S>| f_sets(&g_sets(c)?)),
            on_chords: Arc::new(move |c: &Chord<S>| f_chords(&g_chords(c)?)),
        }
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

impl<S: System> Apply<&PitchClassSet<S>> for ChordMove<S> {
    type Output = Result<PitchClassSet<S>, Error>;
    fn apply(&self, c: &PitchClassSet<S>) -> Result<PitchClassSet<S>, Error> {
        (self.on_sets)(c)
    }
}
impl<S: System> Apply<PitchClassSet<S>> for ChordMove<S> {
    type Output = Result<PitchClassSet<S>, Error>;
    fn apply(&self, c: PitchClassSet<S>) -> Result<PitchClassSet<S>, Error> {
        (self.on_sets)(&c)
    }
}
impl<S: System> Apply<&Chord<S>> for ChordMove<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: &Chord<S>) -> Result<Chord<S>, Error> {
        (self.on_chords)(c)
    }
}
impl<S: System> Apply<Chord<S>> for ChordMove<S> {
    type Output = Result<Chord<S>, Error>;
    fn apply(&self, c: Chord<S>) -> Result<Chord<S>, Error> {
        (self.on_chords)(&c)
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

/// The tones of `set` in the role order of `genus`: the single transposed or reflected copy of the
/// genus that equals the set. Fails when there is none, or more than one (a symmetric set, whose
/// roles are ambiguous).
pub fn tone_roles<S: System>(
    set: &PitchClassSet<S>,
    genus: &ChordShape<S>,
) -> Result<Vec<PitchClass<S>>, Error> {
    let tones = genus.tones();
    let Some(&first) = tones.first() else {
        return Err(Error::NotInGenus);
    };
    let mut found: Vec<Vec<PitchClass<S>>> = Vec::new();
    for &q in set {
        let up: Vec<_> = tones.iter().map(|&t| (q - first) + t).collect();
        let down: Vec<_> = tones.iter().map(|&t| (q + first) - t).collect();
        for seq in [up, down] {
            if !found.contains(&seq) && PitchClassSet::from_notes(seq.iter().copied()) == *set {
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
/// calls it a contextual inversion). On rooted chords the result is re-read with the genus and its
/// mirror image.
pub fn contextual_reflection<S: System>(i: usize, j: usize, genus: &ChordShape<S>) -> ChordMove<S> {
    contextual_reflection_rerooted_by(i, j, genus, vec![genus.clone(), genus.mirrored()])
}

fn contextual_reflection_rerooted_by<S: System>(
    i: usize,
    j: usize,
    genus: &ChordShape<S>,
    family: Vec<ChordShape<S>>,
) -> ChordMove<S> {
    assert!(
        i < genus.len() && j < genus.len(),
        "roles {i} and {j} must be tones of the genus"
    );
    let g = genus.clone();
    ChordMove::rerooted_by(
        format!("contextual_reflection({i}, {j})"),
        move |c: &PitchClassSet<S>| {
            let r = tone_roles(c, &g)?;
            Ok(reflection(r[i], r[j]).apply(c))
        },
        family,
    )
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
/// reflections about roles (0, 2), (1, 2) and (0, 1). On rooted chords the results are read as
/// major or minor triads, so the parallel of C major is C minor rooted on C.
pub fn neo_riemannian<S: System>(
    major_triad: &ChordShape<S>,
    minor_triad: &ChordShape<S>,
) -> NeoRiemannianMoves<S> {
    let family = vec![major_triad.clone(), minor_triad.clone()];
    let named = |i, j, name: &str| {
        let k = contextual_reflection_rerooted_by(i, j, major_triad, family.clone());
        ChordMove {
            name: Arc::from(name),
            on_sets: k.on_sets,
            on_chords: k.on_chords,
        }
    };
    NeoRiemannianMoves {
        parallel: named(0, 2, "parallel"),
        leading_tone_exchange: named(1, 2, "leading_tone_exchange"),
        relative: named(0, 1, "relative"),
    }
}

/// Every transposition and reflection that sends `a` onto `b`. This is the global description of a
/// motion; `shortest_move_sequence` gives the contextual one.
pub fn affine_maps_between<S: System>(
    a: &PitchClassSet<S>,
    b: &PitchClassSet<S>,
) -> Vec<AffineMap<S>> {
    let Some(&p0) = a.iter().next() else {
        return Vec::new();
    };
    let mut out: Vec<AffineMap<S>> = Vec::new();
    for &q in b {
        for f in [
            AffineMap::transposition(q - p0),
            AffineMap::reflection(p0, q),
        ] {
            if &f.apply(a) == b && !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

/// The shortest sequence of moves (indices into `moves`, in the order applied) taking `start` to
/// `target`, searched breadth-first up to `max_length` moves. It is a shortest path in the graph
/// whose nodes are sets and whose edges are the moves; for P, L and R on triads that graph is the
/// dual of the Tonnetz. None when no such sequence exists within the limit.
pub fn shortest_move_sequence<S: System>(
    start: &PitchClassSet<S>,
    target: &PitchClassSet<S>,
    moves: &[ChordMove<S>],
    max_length: usize,
) -> Option<Vec<usize>> {
    use std::collections::{HashMap, VecDeque};
    if start == target {
        return Some(Vec::new());
    }
    let mut came_from: HashMap<PitchClassSet<S>, (PitchClassSet<S>, usize)> = HashMap::new();
    let mut frontier = VecDeque::from([(start.clone(), 0usize)]);
    while let Some((set, depth)) = frontier.pop_front() {
        if depth == max_length {
            continue;
        }
        for (k, m) in moves.iter().enumerate() {
            let Ok(next) = m.apply(&set) else { continue };
            if &next == start || came_from.contains_key(&next) {
                continue;
            }
            came_from.insert(next.clone(), (set.clone(), k));
            if &next == target {
                let mut path = Vec::new();
                let mut at = next;
                while let Some((before, k)) = came_from.get(&at) {
                    path.push(*k);
                    at = before.clone();
                }
                path.reverse();
                return Some(path);
            }
            frontier.push_back((next, depth + 1));
        }
    }
    None
}
