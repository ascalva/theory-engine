//! Modes, scales, degrees, step shapes and Roman numerals. A scale is a map from degrees to notes.
//! Forgetting its tonic gives its collection; modulation moves between scales.

use crate::chord::{Chord, Collection};
use crate::error::Error;
use crate::pitch::{Interval, IntervalClass, Pitch, PitchClass};
use crate::system::{self, System};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Sub};

/// Intervals within one period, starting at the unison and strictly increasing in size.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Mode<S: System> {
    steps: Vec<Interval<S>>,
}

impl<S: System> Mode<S> {
    /// A mode from its intervals above the tonic. They must start at the unison, increase in the
    /// system's size, and stay below one period.
    pub fn new(steps: impl IntoIterator<Item = Interval<S>>) -> Result<Self, Error> {
        let steps: Vec<_> = steps.into_iter().collect();
        let first = steps
            .first()
            .ok_or_else(|| Error::InvalidMode("no steps".into()))?;
        if !first.vector().is_zero() {
            return Err(Error::InvalidMode(format!(
                "starts at {first}, not the unison"
            )));
        }
        let key = |i: &Interval<S>| system::order_key::<S>(&i.vector());
        if steps.windows(2).any(|w| key(&w[0]) >= key(&w[1])) {
            return Err(Error::InvalidMode("steps must increase".into()));
        }
        if S::PERIOD_STEPS != 0 {
            let p = S::size(&system::period::<S>());
            if let Some(i) = steps.iter().find(|i| i.size() >= p || i.size() < 0.0) {
                return Err(Error::InvalidMode(format!(
                    "{i} is outside the first period"
                )));
            }
        }
        Ok(Mode { steps })
    }

    /// The intervals above the tonic.
    pub fn steps(&self) -> &[Interval<S>] {
        &self.steps
    }

    /// Number of degrees per period.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Always false: a mode has at least its tonic.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The interval from degree 0 to degree d, for any integer d (crossing periods).
    pub fn interval(&self, d: i64) -> Interval<S> {
        let n = self.steps.len() as i64;
        self.steps[d.rem_euclid(n) as usize] + Interval::period() * d.div_euclid(n)
    }

    /// The mode that starts on degree d of this one.
    pub fn rotate(&self, d: i64) -> Mode<S> {
        let base = self.interval(d);
        let steps = (0..self.steps.len() as i64)
            .map(|k| self.interval(d + k) - base)
            .collect();
        Mode { steps }
    }
}

impl<S: System> fmt::Debug for Mode<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vs: Vec<_> = self.steps.iter().map(|i| i.vector()).collect();
        if let Some(name) = S::mode_name(&vs) {
            return write!(f, "{name}");
        }
        write!(f, "(")?;
        for (k, s) in self.steps.iter().enumerate() {
            write!(f, "{}{s}", if k > 0 { " " } else { "" })?;
        }
        write!(f, ")")
    }
}

impl<S: System> fmt::Display for Mode<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// A tonic and a mode, read as a map from degrees to notes.
///
/// Forgetting the tonic gives the scale's [`Collection`]: C ionian and D dorian have the same one,
/// and `rotate` moves between them, a modulation that keeps every note. As scales they are distinct
/// values because that move changes every note's degree (D is II in C ionian and I in D dorian); if
/// they were one value the modulation would be the identity.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Scale<S: System> {
    tonic: PitchClass<S>,
    mode: Mode<S>,
}

impl<S: System> Scale<S> {
    /// The scale with this tonic and mode.
    pub fn new(tonic: PitchClass<S>, mode: Mode<S>) -> Self {
        Scale { tonic, mode }
    }

    /// The tonic (degree 0).
    pub fn tonic(&self) -> PitchClass<S> {
        self.tonic
    }

    /// The mode.
    pub fn mode(&self) -> &Mode<S> {
        &self.mode
    }

    /// Number of degrees per period.
    pub fn len(&self) -> usize {
        self.mode.len()
    }

    /// Always false.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The note on degree d.
    pub fn note(&self, d: Degree) -> PitchClass<S> {
        self.tonic + self.mode.interval(d.0)
    }

    /// The pitch on degree d, with the tonic placed in period `n`.
    pub fn pitch(&self, d: Degree, n: i64) -> Pitch<S> {
        self.tonic.at(n) + self.mode.interval(d.0)
    }

    /// The notes of one period, in degree order.
    pub fn notes(&self) -> Vec<PitchClass<S>> {
        (0..self.len() as i64)
            .map(|d| self.note(Degree(d)))
            .collect()
    }

    /// The chord a Roman numeral names in this scale.
    pub fn chord(&self, n: &Numeral) -> Chord<S> {
        n.degrees().into_iter().map(|d| self.note(d)).collect()
    }

    /// The degree (in one period) that carries `pc`, if any.
    pub fn degree_of(&self, pc: PitchClass<S>) -> Option<Degree> {
        (0..self.len() as i64)
            .map(Degree)
            .find(|&d| self.note(d) == pc)
    }

    /// Read a chord back as a Roman numeral: the first degree and shape (in the order given) that
    /// realize it. None when the chord is not built from this scale with those shapes.
    pub fn analyze(&self, chord: &Chord<S>, shapes: &[StepShape]) -> Option<Numeral> {
        for shape in shapes {
            for d in 0..self.len() as i64 {
                let n = Numeral::new(Degree(d), shape.clone());
                if &self.chord(&n) == chord {
                    return Some(n);
                }
            }
        }
        None
    }

    /// The scale that starts on degree d: the same notes with a new tonic (C ionian rotated to II
    /// is D dorian). One of the three kinds of modulation, with `+ interval` and `parallel`.
    pub fn rotate(&self, d: Degree) -> Scale<S> {
        Scale {
            tonic: self.note(d),
            mode: self.mode.rotate(d.0),
        }
    }

    /// The same tonic with another mode (C ionian to C aeolian).
    pub fn parallel(&self, mode: &Mode<S>) -> Scale<S> {
        Scale {
            tonic: self.tonic,
            mode: mode.clone(),
        }
    }

    /// The notes with the tonic forgotten.
    pub fn collection(&self) -> Collection<S> {
        self.notes().into_iter().collect()
    }

    /// Every scale on this scale's collection, one per degree, starting with this one.
    pub fn relatives(&self) -> Vec<Scale<S>> {
        (0..self.len() as i64)
            .map(|d| self.rotate(Degree(d)))
            .collect()
    }

    /// The reading of a collection with the given tonic: its notes, ordered by size above the tonic.
    pub fn from_collection(
        tonic: PitchClass<S>,
        collection: &Collection<S>,
    ) -> Result<Scale<S>, Error> {
        if !collection.contains(&tonic) {
            return Err(Error::InvalidMode(format!(
                "{tonic} is not in the collection"
            )));
        }
        let mut steps: Vec<_> = collection
            .iter()
            .map(|&p| system::lift::<S>((p - tonic).vector()))
            .collect();
        system::sort_by_order::<S>(&mut steps);
        Ok(Scale {
            tonic,
            mode: Mode::new(steps.into_iter().map(Interval::raw))?,
        })
    }

    /// The scale with degree d as its tonic and the given mode, for applied chords:
    /// V7/V is `scale.tonicize(V, &ionian()).chord(&(V + seventh()))`.
    pub fn tonicize(&self, d: Degree, mode: &Mode<S>) -> Scale<S> {
        Scale {
            tonic: self.note(d),
            mode: mode.clone(),
        }
    }
}

impl<S: System> fmt::Debug for Scale<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.tonic, self.mode)
    }
}

impl<S: System> fmt::Display for Scale<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Every reading of a collection as a scale, one per possible tonic. From notes alone the tonic
/// is a matter of interpretation, so all readings are listed; choosing one is a separate step.
pub fn readings<S: System>(collection: &Collection<S>) -> Vec<Scale<S>> {
    collection
        .notes()
        .into_iter()
        .filter_map(|t| Scale::from_collection(t, collection).ok())
        .collect()
}

/// What a change of scale keeps and what it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modulation<S: System> {
    /// How far the tonic moves.
    pub tonic_motion: IntervalClass<S>,
    /// Notes in both scales.
    pub kept: Collection<S>,
    /// Notes only in the first scale.
    pub left: Collection<S>,
    /// Notes only in the second scale.
    pub entered: Collection<S>,
}

/// Compare two scales: the tonic's motion and the notes kept, left and entered. Rotating C ionian
/// to D dorian moves the tonic and keeps every note; C ionian to G ionian trades F for F♯.
pub fn modulation<S: System>(from: &Scale<S>, to: &Scale<S>) -> Modulation<S> {
    let (a, b) = (from.collection(), to.collection());
    Modulation {
        tonic_motion: to.tonic() - from.tonic(),
        kept: &a & &b,
        left: &a - &b,
        entered: &b - &a,
    }
}

/// Pivot chords: every chord built (with one of `shapes`) in both scales, with its numeral in each.
pub fn pivots<S: System>(
    from: &Scale<S>,
    to: &Scale<S>,
    shapes: &[StepShape],
) -> Vec<(Numeral, Numeral, Chord<S>)> {
    let mut out = Vec::new();
    for shape in shapes {
        for d in 0..from.len() as i64 {
            let n = Numeral::new(Degree(d), shape.clone());
            let c = from.chord(&n);
            if let Some(m) = to.analyze(&c, std::slice::from_ref(shape)) {
                out.push((n, m, c));
            }
        }
    }
    out
}

// Placing a mode: point + mode = scale.
impl<S: System> Add<Mode<S>> for PitchClass<S> {
    type Output = Scale<S>;
    fn add(self, mode: Mode<S>) -> Scale<S> {
        Scale::new(self, mode)
    }
}
impl<S: System> Add<&Mode<S>> for PitchClass<S> {
    type Output = Scale<S>;
    fn add(self, mode: &Mode<S>) -> Scale<S> {
        Scale::new(self, mode.clone())
    }
}

macro_rules! scale_transpose {
    ($rhs:ty) => {
        impl<S: System> Add<$rhs> for Scale<S> {
            type Output = Scale<S>;
            fn add(self, i: $rhs) -> Scale<S> {
                Scale {
                    tonic: self.tonic + i,
                    mode: self.mode,
                }
            }
        }
        impl<S: System> Add<$rhs> for &Scale<S> {
            type Output = Scale<S>;
            fn add(self, i: $rhs) -> Scale<S> {
                Scale {
                    tonic: self.tonic + i,
                    mode: self.mode.clone(),
                }
            }
        }
        impl<S: System> Sub<$rhs> for Scale<S> {
            type Output = Scale<S>;
            fn sub(self, i: $rhs) -> Scale<S> {
                Scale {
                    tonic: self.tonic - i,
                    mode: self.mode,
                }
            }
        }
    };
}
scale_transpose!(Interval<S>);
scale_transpose!(IntervalClass<S>);

/// A scale degree: a point in ℤ. Degree 0 is the tonic; in an n-note scale, d + n is d one period up.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Degree(pub i64);

impl Add<i64> for Degree {
    type Output = Degree;
    fn add(self, n: i64) -> Degree {
        Degree(self.0 + n)
    }
}
impl Sub<i64> for Degree {
    type Output = Degree;
    fn sub(self, n: i64) -> Degree {
        Degree(self.0 - n)
    }
}
impl Sub for Degree {
    type Output = i64;
    fn sub(self, o: Degree) -> i64 {
        self.0 - o.0
    }
}

fn roman(mut n: i64) -> String {
    const TABLE: [(i64, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut s = String::new();
    for (v, t) in TABLE {
        while n >= v {
            s.push_str(t);
            n -= v;
        }
    }
    s
}

impl fmt::Debug for Degree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 >= 0 {
            write!(f, "{}", roman(self.0 + 1))
        } else {
            write!(f, "degree({})", self.0)
        }
    }
}
impl fmt::Display for Degree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Scale steps above a degree: a triad is (0, 2, 4). The label is only for display.
#[derive(Clone)]
pub struct StepShape {
    label: Option<String>,
    steps: Vec<i64>,
}

impl StepShape {
    /// A step shape from its steps.
    pub fn new(steps: impl IntoIterator<Item = i64>) -> Self {
        StepShape {
            label: None,
            steps: steps.into_iter().collect(),
        }
    }
    /// A step shape with a display label (the suffix after the numeral, such as "7").
    pub fn labeled(label: &str, steps: impl IntoIterator<Item = i64>) -> Self {
        StepShape {
            label: Some(label.to_string()),
            steps: steps.into_iter().collect(),
        }
    }
    /// `count` tones, each `step` scale steps above the last: stack(3, 2) is a triad.
    pub fn stack(count: usize, step: i64) -> Self {
        StepShape::new((0..count as i64).map(|k| k * step))
    }
    /// The steps.
    pub fn steps(&self) -> &[i64] {
        &self.steps
    }
}

impl PartialEq for StepShape {
    fn eq(&self, o: &StepShape) -> bool {
        self.steps == o.steps
    }
}
impl Eq for StepShape {}
impl Hash for StepShape {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.steps.hash(h)
    }
}
impl fmt::Debug for StepShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.label {
            Some(l) => write!(f, "{l}"),
            None => write!(f, "{:?}", self.steps),
        }
    }
}

/// A step shape placed on a degree: a Roman numeral. It belongs to no key until a scale realizes it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Numeral {
    root: Degree,
    shape: StepShape,
}

impl Numeral {
    /// The numeral with this root degree and shape.
    pub fn new(root: Degree, shape: StepShape) -> Self {
        Numeral { root, shape }
    }
    /// The root degree.
    pub fn root(&self) -> Degree {
        self.root
    }
    /// The step shape.
    pub fn shape(&self) -> &StepShape {
        &self.shape
    }
    /// The degrees it occupies, in role order.
    pub fn degrees(&self) -> Vec<Degree> {
        self.shape.steps.iter().map(|&s| self.root + s).collect()
    }
}

impl Add<StepShape> for Degree {
    type Output = Numeral;
    fn add(self, shape: StepShape) -> Numeral {
        Numeral::new(self, shape)
    }
}
impl Add<&StepShape> for Degree {
    type Output = Numeral;
    fn add(self, shape: &StepShape) -> Numeral {
        Numeral::new(self, shape.clone())
    }
}
impl Add<i64> for Numeral {
    type Output = Numeral;
    /// Move along the scale: (II + triad) + 3 is V + triad.
    fn add(self, n: i64) -> Numeral {
        Numeral {
            root: self.root + n,
            shape: self.shape,
        }
    }
}
impl Add<i64> for &Numeral {
    type Output = Numeral;
    fn add(self, n: i64) -> Numeral {
        Numeral {
            root: self.root + n,
            shape: self.shape.clone(),
        }
    }
}

impl fmt::Debug for Numeral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:?}", self.root, self.shape)
    }
}
impl fmt::Display for Numeral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}
