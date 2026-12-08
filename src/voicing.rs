//! Voicings: pitches with octaves, the most specific level of a chord. A voicing forgets down to a
//! slash chord (its bass), a chord and a set of notes. The solver voices one chord at a time given
//! the previous voicing and never looks ahead, so it can run live.

use crate::chord::{Chord, PitchClassSet, SlashChord};
use crate::error::Error;
use crate::pitch::{Interval, Pitch, PitchClass};
use crate::system::{self, System};
use crate::tuning::Tuning;
use std::cmp::Ordering;
use std::fmt;
use std::ops::Add;

/// Pitches with octaves, lowest first. Doublings in different octaves are allowed.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Voicing<S: System> {
    pitches: Vec<Pitch<S>>,
}

impl<S: System> Voicing<S> {
    /// A voicing from its pitches, in any order.
    pub fn from_pitches(pitches: impl IntoIterator<Item = Pitch<S>>) -> Self {
        let mut pitches: Vec<Pitch<S>> = pitches.into_iter().collect();
        pitches.sort_by(|a, b| {
            let (ka, kb) = (
                system::display_order_key::<S>(&a.vector()),
                system::display_order_key::<S>(&b.vector()),
            );
            ka.partial_cmp(&kb)
                .unwrap_or(Ordering::Equal)
                .then(a.cmp(b))
        });
        Voicing { pitches }
    }

    /// The pitches, lowest first.
    pub fn pitches(&self) -> &[Pitch<S>] {
        &self.pitches
    }

    /// Number of pitches.
    pub fn len(&self) -> usize {
        self.pitches.len()
    }

    /// True when there are no pitches.
    pub fn is_empty(&self) -> bool {
        self.pitches.is_empty()
    }

    /// The lowest pitch.
    pub fn bass(&self) -> Option<Pitch<S>> {
        self.pitches.first().copied()
    }

    /// The notes with octaves forgotten.
    pub fn pitch_class_set(&self) -> PitchClassSet<S> {
        self.pitches.iter().map(|p| p.pitch_class()).collect()
    }

    /// The chord over this voicing's bass, when every pitch is a tone of the chord or the bass.
    pub fn as_slash_chord(&self, chord: &Chord<S>) -> Option<SlashChord<S>> {
        let bass = self.bass()?.pitch_class();
        let allowed = chord.pitch_class_set() | bass;
        self.pitch_class_set()
            .is_subset(&allowed)
            .then(|| chord.over(bass))
    }
}

impl<S: System> Add<Interval<S>> for &Voicing<S> {
    type Output = Voicing<S>;
    fn add(self, i: Interval<S>) -> Voicing<S> {
        Voicing::from_pitches(self.pitches.iter().map(|&p| p + i))
    }
}
impl<S: System> Add<Interval<S>> for Voicing<S> {
    type Output = Voicing<S>;
    fn add(self, i: Interval<S>) -> Voicing<S> {
        &self + i
    }
}

impl<S: System> fmt::Display for Voicing<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (k, p) in self.pitches.iter().enumerate() {
            write!(f, "{}{p}", if k > 0 { " " } else { "" })?;
        }
        write!(f, "]")
    }
}
impl<S: System> fmt::Debug for Voicing<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Weights of the solver's cost terms. Motion, register and span are measured in semitones
/// (hundreds of cents); a missing role costs its role weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoicingWeights {
    /// Cost per unit of role weight left out.
    pub missing_roles: f64,
    /// Cost per semitone of motion from the previous voicing.
    pub motion: f64,
    /// Cost per semitone between the voicing's average pitch and the requested center.
    pub register: f64,
    /// Cost per semitone between the span and the preferred span.
    pub span: f64,
}

impl Default for VoicingWeights {
    fn default() -> Self {
        VoicingWeights {
            missing_roles: 10.0,
            motion: 1.0,
            register: 0.5,
            span: 0.3,
        }
    }
}

/// What the voicing solver is asked for.
#[derive(Clone, Debug)]
pub struct VoicingRequest<S: System> {
    /// How many pitches.
    pub note_count: usize,
    /// The lowest allowed pitch.
    pub lowest: Pitch<S>,
    /// The highest allowed pitch.
    pub highest: Pitch<S>,
    /// The widest allowed distance from bass to top, in cents.
    pub max_span_cents: f64,
    /// The span to aim for, in cents (None: no preference).
    pub preferred_span_cents: Option<f64>,
    /// Where the voicing's average pitch should sit, in cents (None: no pull).
    pub center_cents: Option<f64>,
    /// How much each role matters when there are fewer pitches than tones; a missing role costs its
    /// weight. Empty means every role weighs 1.
    pub role_weights: Vec<f64>,
    /// Low interval limits: (below this many cents, adjacent pitches at least this many cents apart).
    pub low_interval_limits: Vec<(f64, f64)>,
    /// Weights of the cost terms.
    pub weights: VoicingWeights,
}

impl<S: System> VoicingRequest<S> {
    /// A request with no preferences beyond count, range and span.
    pub fn new(
        note_count: usize,
        lowest: Pitch<S>,
        highest: Pitch<S>,
        max_span_cents: f64,
    ) -> Self {
        VoicingRequest {
            note_count,
            lowest,
            highest,
            max_span_cents,
            preferred_span_cents: None,
            center_cents: None,
            role_weights: Vec::new(),
            low_interval_limits: Vec::new(),
            weights: VoicingWeights::default(),
        }
    }
}

/// Voice a chord with a given role in the bass (an inversion), or any tone when `bass_role` is None.
pub fn voice_chord<S: System, T: Tuning<S>>(
    chord: &Chord<S>,
    bass_role: Option<usize>,
    request: &VoicingRequest<S>,
    previous: Option<&Voicing<S>>,
    tuning: &T,
) -> Result<Voicing<S>, Error> {
    let bass = match bass_role {
        Some(role) => Some(
            *chord
                .tones()
                .get(role)
                .ok_or_else(|| Error::NoVoicing(format!("the chord has no role {role}")))?,
        ),
        None => None,
    };
    voice_with_bass(chord, bass, request, previous, tuning)
}

/// Voice a slash chord: its bass is the lowest pitch, whether or not it is a chord tone.
pub fn voice_slash_chord<S: System, T: Tuning<S>>(
    slash: &SlashChord<S>,
    request: &VoicingRequest<S>,
    previous: Option<&Voicing<S>>,
    tuning: &T,
) -> Result<Voicing<S>, Error> {
    voice_with_bass(slash.chord(), Some(slash.bass()), request, previous, tuning)
}

const COMBINATION_LIMIT: usize = 2_000_000;

struct Candidate<S: System> {
    pitch: Pitch<S>,
    cents: f64,
    role: Option<usize>,
}

fn voice_with_bass<S: System, T: Tuning<S>>(
    chord: &Chord<S>,
    bass: Option<PitchClass<S>>,
    request: &VoicingRequest<S>,
    previous: Option<&Voicing<S>>,
    tuning: &T,
) -> Result<Voicing<S>, Error> {
    let tones = chord.tones();
    if tones.is_empty() || request.note_count == 0 {
        return Err(Error::NoVoicing("nothing to voice".into()));
    }
    // One role per distinct note, in role order.
    let mut roles: Vec<(usize, PitchClass<S>)> = Vec::new();
    for (role, &pc) in tones.iter().enumerate() {
        if !roles.iter().any(|&(_, q)| q == pc) {
            roles.push((role, pc));
        }
    }
    let weight = |role: usize| request.role_weights.get(role).copied().unwrap_or(1.0);
    let (low, high) = (
        tuning.pitch_cents(&request.lowest),
        tuning.pitch_cents(&request.highest),
    );
    let periods = (request.lowest.period_number() - 1)..=(request.highest.period_number() + 1);
    let mut candidates: Vec<Candidate<S>> = Vec::new();
    let mut add = |pc: PitchClass<S>, role: Option<usize>| {
        for n in periods.clone() {
            let pitch = pc.in_period(n);
            let cents = tuning.pitch_cents(&pitch);
            if cents >= low - 1e-6 && cents <= high + 1e-6 {
                candidates.push(Candidate { pitch, cents, role });
            }
        }
    };
    for &(role, pc) in &roles {
        add(pc, Some(role));
    }
    if let Some(b) = bass
        && !roles.iter().any(|&(_, q)| q == b)
    {
        add(b, None);
    }
    candidates.sort_by(|a, b| a.cents.partial_cmp(&b.cents).unwrap_or(Ordering::Equal));
    let previous_cents: Vec<f64> = previous
        .map(|v| v.pitches().iter().map(|p| tuning.pitch_cents(p)).collect())
        .unwrap_or_default();

    let need = request.note_count - 1;
    let mut best: Option<(f64, Vec<usize>)> = None;
    let mut examined = 0usize;
    for (bi, b) in candidates.iter().enumerate() {
        let bass_ok = match bass {
            Some(pc) => b.pitch.pitch_class() == pc,
            None => b.role.is_some(),
        };
        if !bass_ok {
            continue;
        }
        let upper: Vec<usize> = (bi + 1..candidates.len())
            .filter(|&k| {
                let c = &candidates[k];
                c.role.is_some()
                    && c.cents > b.cents + 1e-6
                    && c.cents <= b.cents + request.max_span_cents + 1e-6
            })
            .collect();
        if upper.len() < need {
            continue;
        }
        let mut combo: Vec<usize> = (0..need).collect();
        loop {
            examined += 1;
            if examined > COMBINATION_LIMIT {
                return Err(Error::TooLarge(format!(
                    "more than {COMBINATION_LIMIT} voicings to compare"
                )));
            }
            let chosen: Vec<usize> = std::iter::once(bi)
                .chain(combo.iter().map(|&j| upper[j]))
                .collect();
            let cents: Vec<f64> = chosen.iter().map(|&k| candidates[k].cents).collect();
            if low_limits_hold(&cents, &request.low_interval_limits) {
                let missing: f64 = roles
                    .iter()
                    .filter(|&&(role, _)| !chosen.iter().any(|&k| candidates[k].role == Some(role)))
                    .map(|&(role, _)| weight(role))
                    .sum();
                let span = cents[cents.len() - 1] - cents[0];
                let mean = cents.iter().sum::<f64>() / cents.len() as f64;
                let motion = chamfer(&cents, &previous_cents);
                let register = request.center_cents.map_or(0.0, |c| (mean - c).abs());
                let span_miss = request
                    .preferred_span_cents
                    .map_or(0.0, |p| (span - p).abs());
                let w = &request.weights;
                let cost = w.missing_roles * missing
                    + (w.motion * motion + w.register * register + w.span * span_miss) / 100.0;
                if best.as_ref().is_none_or(|(c, _)| cost < c - 1e-9) {
                    best = Some((cost, chosen));
                }
            }
            if !next_combination(&mut combo, upper.len()) {
                break;
            }
        }
    }
    let (_, chosen) =
        best.ok_or_else(|| Error::NoVoicing("no voicing fits the range, span and limits".into()))?;
    Ok(Voicing::from_pitches(
        chosen.iter().map(|&k| candidates[k].pitch),
    ))
}

/// Advance a k-combination of 0..n in lexicographic order; false when it was the last.
fn next_combination(combo: &mut [usize], n: usize) -> bool {
    let k = combo.len();
    let mut i = k;
    while i > 0 {
        i -= 1;
        if combo[i] < n - k + i {
            combo[i] += 1;
            for j in i + 1..k {
                combo[j] = combo[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

fn low_limits_hold(cents: &[f64], limits: &[(f64, f64)]) -> bool {
    cents.windows(2).all(|w| {
        limits
            .iter()
            .all(|&(below, at_least)| w[0] >= below || w[1] - w[0] >= at_least - 1e-6)
    })
}

/// Symmetric nearest-pitch distance between two sets of pitches, in cents: each pitch's distance to
/// the nearest pitch of the other set, summed both ways. Zero when either set is empty.
fn chamfer(a: &[f64], b: &[f64]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let nearest = |x: f64, ys: &[f64]| ys.iter().map(|y| (x - y).abs()).fold(f64::MAX, f64::min);
    a.iter().map(|&x| nearest(x, b)).sum::<f64>() + b.iter().map(|&y| nearest(y, a)).sum::<f64>()
}
