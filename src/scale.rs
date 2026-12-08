//! Modes, scales, scale degrees, scale step shapes and Roman numerals. A scale is a map from
//! degrees to notes. Forgetting its tonic gives its collection; modulation moves between scales.

use crate::chord::{Chord, ChordShape, Collection};
use crate::error::Error;
use crate::pitch::{Interval, IntervalClass, Pitch, PitchClass};
use crate::system::{self, System};
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, Sub};

/// Intervals above a tonic, within one period, starting at the unison and strictly increasing in
/// size.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Mode<S: System> {
    intervals: Vec<Interval<S>>,
}

impl<S: System> Mode<S> {
    /// A mode from its intervals above the tonic. They must start at the unison, increase in the
    /// system's size, and stay below one period.
    pub fn from_intervals(intervals: impl IntoIterator<Item = Interval<S>>) -> Result<Self, Error> {
        let intervals: Vec<_> = intervals.into_iter().collect();
        let first = intervals
            .first()
            .ok_or_else(|| Error::InvalidMode("no intervals".into()))?;
        if !first.vector().is_zero() {
            return Err(Error::InvalidMode(format!(
                "starts at {first}, not the unison"
            )));
        }
        let key = |i: &Interval<S>| system::display_order_key::<S>(&i.vector());
        if intervals.windows(2).any(|w| key(&w[0]) >= key(&w[1])) {
            return Err(Error::InvalidMode("intervals must increase".into()));
        }
        if S::PERIOD_STEPS != 0 {
            let period = S::size(&system::period::<S>());
            if let Some(i) = intervals
                .iter()
                .find(|i| i.size() >= period || i.size() < 0.0)
            {
                return Err(Error::InvalidMode(format!(
                    "{i} is outside the first period"
                )));
            }
        }
        Ok(Mode { intervals })
    }

    /// The intervals above the tonic, one per degree.
    pub fn intervals_above_tonic(&self) -> &[Interval<S>] {
        &self.intervals
    }

    /// Number of degrees per period.
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    /// Always false: a mode has at least its tonic.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The interval from the tonic to a degree, for any degree (crossing periods).
    pub fn interval_to_degree(&self, degree: ScaleDegree) -> Interval<S> {
        let n = self.intervals.len() as i64;
        let k = degree.index();
        self.intervals[k.rem_euclid(n) as usize] + Interval::period() * k.div_euclid(n)
    }

    /// The mode that starts on the given degree of this one.
    pub fn rotated_to(&self, degree: ScaleDegree) -> Mode<S> {
        let base = self.interval_to_degree(degree);
        let intervals = (0..self.intervals.len() as i64)
            .map(|k| self.interval_to_degree(degree + k) - base)
            .collect();
        Mode { intervals }
    }
}

impl<S: System> fmt::Debug for Mode<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let vs: Vec<_> = self.intervals.iter().map(|i| i.vector()).collect();
        if let Some(name) = S::mode_name(&vs) {
            return write!(f, "{name}");
        }
        write!(f, "(")?;
        for (k, i) in self.intervals.iter().enumerate() {
            write!(f, "{}{i}", if k > 0 { " " } else { "" })?;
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
/// and `rotated_to` moves between them, a modulation that keeps every note. As scales they are
/// distinct values because that move changes every note's degree (D is the second degree of C
/// ionian and the first of D dorian); if they were one value the modulation would be the identity.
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

    /// The tonic.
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

    /// The note on a degree.
    pub fn note_at(&self, degree: ScaleDegree) -> PitchClass<S> {
        self.tonic + self.mode.interval_to_degree(degree)
    }

    /// The pitch on a degree, with the tonic placed in period `period` (the octave for note names).
    pub fn pitch_at(&self, degree: ScaleDegree, period: i64) -> Pitch<S> {
        self.tonic.in_period(period) + self.mode.interval_to_degree(degree)
    }

    /// The notes of one period, in degree order.
    pub fn notes(&self) -> Vec<PitchClass<S>> {
        (0..self.len() as i64)
            .map(|k| self.note_at(ScaleDegree::from_index(k)))
            .collect()
    }

    /// The chord a Roman numeral names in this scale, rooted on the numeral's degree.
    pub fn chord_of(&self, numeral: &RomanNumeral) -> Chord<S> {
        let root = self.note_at(numeral.root());
        let shape = ChordShape::from_intervals(
            numeral
                .degrees()
                .into_iter()
                .map(|d| self.note_at(d) - root),
        );
        Chord::new(root, shape)
    }

    /// The degree (within one period) that carries `pc`, if any.
    pub fn degree_of(&self, pc: PitchClass<S>) -> Option<ScaleDegree> {
        (0..self.len() as i64)
            .map(ScaleDegree::from_index)
            .find(|&d| self.note_at(d) == pc)
    }

    /// Read a chord back as a Roman numeral: the first degree and shape (in the order given) that
    /// realize it. None when the chord is not built from this scale with those shapes.
    pub fn roman_numeral_of(
        &self,
        chord: &Chord<S>,
        shapes: &[ScaleStepShape],
    ) -> Option<RomanNumeral> {
        for shape in shapes {
            for k in 0..self.len() as i64 {
                let numeral = RomanNumeral::new(ScaleDegree::from_index(k), shape.clone());
                if &self.chord_of(&numeral) == chord {
                    return Some(numeral);
                }
            }
        }
        None
    }

    /// The scale that starts on a degree of this one: the same notes with a new tonic (C ionian
    /// rotated to its second degree is D dorian). One of the three kinds of modulation, with
    /// `+ interval` and `parallel`.
    pub fn rotated_to(&self, degree: ScaleDegree) -> Scale<S> {
        Scale {
            tonic: self.note_at(degree),
            mode: self.mode.rotated_to(degree),
        }
    }

    /// The same tonic with another mode (C ionian to C aeolian).
    pub fn parallel(&self, mode: &Mode<S>) -> Scale<S> {
        Scale {
            tonic: self.tonic,
            mode: mode.clone(),
        }
    }

    /// The scale whose tonic is a degree of this one, with the given mode. Applied chords use it:
    /// the dominant seventh of the dominant is the dominant seventh of the scale tonicized at the
    /// dominant.
    pub fn tonicized_at(&self, degree: ScaleDegree, mode: &Mode<S>) -> Scale<S> {
        Scale {
            tonic: self.note_at(degree),
            mode: mode.clone(),
        }
    }

    /// The notes with the tonic forgotten.
    pub fn collection(&self) -> Collection<S> {
        self.notes().into_iter().collect()
    }

    /// Every scale on this scale's collection, one per degree, starting with this one.
    pub fn rotations(&self) -> Vec<Scale<S>> {
        (0..self.len() as i64)
            .map(|k| self.rotated_to(ScaleDegree::from_index(k)))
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
        let mut intervals: Vec<_> = collection
            .iter()
            .map(|&p| system::lift_into_first_period::<S>((p - tonic).vector()))
            .collect();
        system::sort_for_display::<S>(&mut intervals);
        Ok(Scale {
            tonic,
            mode: Mode::from_intervals(intervals.into_iter().map(Interval::raw))?,
        })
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
pub fn scales_on_collection<S: System>(collection: &Collection<S>) -> Vec<Scale<S>> {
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
pub fn modulation_between<S: System>(from: &Scale<S>, to: &Scale<S>) -> Modulation<S> {
    let (a, b) = (from.collection(), to.collection());
    Modulation {
        tonic_motion: to.tonic() - from.tonic(),
        kept: &a & &b,
        left: &a - &b,
        entered: &b - &a,
    }
}

/// Pivot chords: every chord built (with one of `shapes`) in both scales, with its numeral in each.
pub fn pivot_chords<S: System>(
    from: &Scale<S>,
    to: &Scale<S>,
    shapes: &[ScaleStepShape],
) -> Vec<(RomanNumeral, RomanNumeral, Chord<S>)> {
    let mut out = Vec::new();
    for shape in shapes {
        for k in 0..from.len() as i64 {
            let numeral = RomanNumeral::new(ScaleDegree::from_index(k), shape.clone());
            let chord = from.chord_of(&numeral);
            if let Some(other) = to.roman_numeral_of(&chord, std::slice::from_ref(shape)) {
                out.push((numeral, other, chord));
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

macro_rules! scale_transposition {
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
scale_transposition!(Interval<S>);
scale_transposition!(IntervalClass<S>);

/// A scale degree: a point in ℤ, counted from the tonic. In an n-note scale, index k + n is index k
/// one period up. Musicians count from 1, so `from_ordinal(5)` is the dominant of a seven-note
/// scale and `from_index(4)` is the same degree.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScaleDegree(i64);

impl ScaleDegree {
    /// The tonic.
    pub const TONIC: ScaleDegree = ScaleDegree(0);

    /// The degree k steps above the tonic (0 is the tonic; negative is below it).
    pub const fn from_index(k: i64) -> ScaleDegree {
        ScaleDegree(k)
    }

    /// The degree in musicians' numbering: 1 is the tonic, 2 the next degree up.
    pub const fn from_ordinal(n: i64) -> ScaleDegree {
        assert!(n >= 1, "ordinals start at 1 (the tonic)");
        ScaleDegree(n - 1)
    }

    /// Steps above the tonic.
    pub const fn index(self) -> i64 {
        self.0
    }
}

impl Add<i64> for ScaleDegree {
    type Output = ScaleDegree;
    fn add(self, steps: i64) -> ScaleDegree {
        ScaleDegree(self.0 + steps)
    }
}
impl Sub<i64> for ScaleDegree {
    type Output = ScaleDegree;
    fn sub(self, steps: i64) -> ScaleDegree {
        ScaleDegree(self.0 - steps)
    }
}
impl Sub for ScaleDegree {
    type Output = i64;
    fn sub(self, other: ScaleDegree) -> i64 {
        self.0 - other.0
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

impl fmt::Debug for ScaleDegree {
    /// Roman numerals in musicians' numbering (the tonic prints as I).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 >= 0 {
            write!(f, "{}", roman(self.0 + 1))
        } else {
            write!(f, "degree({})", self.0)
        }
    }
}
impl fmt::Display for ScaleDegree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Scale steps above a root degree: a triad of every other degree is (0, 2, 4). The label only
/// affects display.
#[derive(Clone)]
pub struct ScaleStepShape {
    label: Option<String>,
    steps: Vec<i64>,
}

impl ScaleStepShape {
    /// A step shape from its steps above the root degree.
    pub fn from_steps(steps: impl IntoIterator<Item = i64>) -> Self {
        ScaleStepShape {
            label: None,
            steps: steps.into_iter().collect(),
        }
    }
    /// A step shape with a display label (the suffix after the numeral, such as "7").
    pub fn labeled(label: &str, steps: impl IntoIterator<Item = i64>) -> Self {
        ScaleStepShape {
            label: Some(label.to_string()),
            steps: steps.into_iter().collect(),
        }
    }
    /// `count` tones, each `step` scale steps above the last: stack(3, 2) is (0, 2, 4).
    pub fn stack(count: usize, step: i64) -> Self {
        ScaleStepShape::from_steps((0..count as i64).map(|k| k * step))
    }
    /// The steps above the root degree.
    pub fn steps(&self) -> &[i64] {
        &self.steps
    }
}

impl PartialEq for ScaleStepShape {
    fn eq(&self, other: &ScaleStepShape) -> bool {
        self.steps == other.steps
    }
}
impl Eq for ScaleStepShape {}
impl Hash for ScaleStepShape {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.steps.hash(h)
    }
}
impl fmt::Debug for ScaleStepShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.label {
            Some(l) => write!(f, "{l}"),
            None => write!(f, "{:?}", self.steps),
        }
    }
}

/// A step shape placed on a degree: a Roman numeral. It belongs to no key until a scale realizes it.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct RomanNumeral {
    root: ScaleDegree,
    shape: ScaleStepShape,
}

impl RomanNumeral {
    /// The numeral with this root degree and step shape.
    pub fn new(root: ScaleDegree, shape: ScaleStepShape) -> Self {
        RomanNumeral { root, shape }
    }
    /// The root degree.
    pub fn root(&self) -> ScaleDegree {
        self.root
    }
    /// The step shape.
    pub fn shape(&self) -> &ScaleStepShape {
        &self.shape
    }
    /// The degrees it occupies, in role order.
    pub fn degrees(&self) -> Vec<ScaleDegree> {
        self.shape.steps.iter().map(|&s| self.root + s).collect()
    }
}

impl Add<ScaleStepShape> for ScaleDegree {
    type Output = RomanNumeral;
    fn add(self, shape: ScaleStepShape) -> RomanNumeral {
        RomanNumeral::new(self, shape)
    }
}
impl Add<&ScaleStepShape> for ScaleDegree {
    type Output = RomanNumeral;
    fn add(self, shape: &ScaleStepShape) -> RomanNumeral {
        RomanNumeral::new(self, shape.clone())
    }
}
impl Add<i64> for RomanNumeral {
    type Output = RomanNumeral;
    /// Move the numeral along the scale: the numeral on the second degree, moved 3 steps, is the
    /// numeral on the fifth.
    fn add(self, steps: i64) -> RomanNumeral {
        RomanNumeral {
            root: self.root + steps,
            shape: self.shape,
        }
    }
}
impl Add<i64> for &RomanNumeral {
    type Output = RomanNumeral;
    fn add(self, steps: i64) -> RomanNumeral {
        RomanNumeral {
            root: self.root + steps,
            shape: self.shape.clone(),
        }
    }
}

impl fmt::Debug for RomanNumeral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{:?}", self.root, self.shape)
    }
}
impl fmt::Display for RomanNumeral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}
