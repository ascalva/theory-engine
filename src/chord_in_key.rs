//! A chord read in a key. Every tone gets the degree it is written on and its alteration from
//! that degree (zero when the tone is in the key), and a diatonic chord gets its Roman numeral.
//!
//! Three ways to move a chord to another key, which keep different things:
//!
//! - `reread`: the same notes with new labels (a cast). Am is vi in C and ii in G. Nothing is
//!   dropped; tones outside the new key are labelled as altered degrees.
//! - `transfer`: the same degrees and alterations realized in the new key. ii in C becomes ii in
//!   E♭, and I in C ionian becomes i in C aeolian.
//! - `snapped` and `diatonic_part`: projections onto the key. Snapping moves each altered tone to
//!   the key's note on its degree; the diatonic part drops altered tones. Both lose information,
//!   so they are explicit.
//!
//! Alterations are about the key; extensions (ninths, elevenths) are roles in the chord. They are
//! separate fields of each tone.

use crate::chord::{Chord, ChordShape, PitchClassSet};
use crate::pitch::{IntervalClass, PitchClass};
use crate::scale::{RomanNumeral, Scale, ScaleDegree, ScaleStepShape};
use crate::system::{self, System};
use std::fmt;

/// How one note sits in a key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToneInKey<S: System> {
    /// The note.
    pub pitch_class: PitchClass<S>,
    /// Its role in the chord, if it is a chord tone (the root of a rootless chord has none).
    pub role: Option<usize>,
    /// The key's degree it is written on.
    pub degree: ScaleDegree,
    /// Its distance from the key's note on that degree: zero in the key, a flat or sharp outside.
    pub alteration: IntervalClass<S>,
}

impl<S: System> ToneInKey<S> {
    /// True when the note is in the key.
    pub fn in_key(&self) -> bool {
        self.alteration == IntervalClass::zero()
    }
}

impl<S: System> fmt::Debug for ToneInKey<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} on {}", self.pitch_class, self.degree)?;
        if !self.in_key() {
            write!(f, " altered by {}", self.alteration)?;
        }
        Ok(())
    }
}

/// The key degree a note is written on, and its alteration from that degree. The degree is the one
/// whose note is nearest by the system's size (for note names, the same letter); ties go to the
/// degree above, so the note reads as a lowered degree.
pub fn place_in_key<S: System>(
    pc: PitchClass<S>,
    key: &Scale<S>,
) -> (ScaleDegree, IntervalClass<S>) {
    let mut best: Option<(f64, bool, ScaleDegree)> = None;
    for k in 0..key.len() as i64 {
        let degree = ScaleDegree::from_index(k);
        let signed = system::signed_size::<S>((pc - key.note_at(degree)).vector());
        let candidate = (signed.abs(), signed > 0.0, degree);
        let better = match best {
            None => true,
            Some((d, sharp, _)) => {
                candidate.0 < d - 1e-9 || ((candidate.0 - d).abs() <= 1e-9 && sharp && !candidate.1)
            }
        };
        if better {
            best = Some(candidate);
        }
    }
    let (_, _, degree) = best.expect("a scale has at least one degree");
    (degree, pc - key.note_at(degree))
}

/// A chord and the key it is read in.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct ChordInKey<S: System> {
    chord: Chord<S>,
    key: Scale<S>,
}

impl<S: System> ChordInKey<S> {
    /// The chord read in this key.
    pub fn new(chord: Chord<S>, key: Scale<S>) -> Self {
        ChordInKey { chord, key }
    }

    /// The chord.
    pub fn chord(&self) -> &Chord<S> {
        &self.chord
    }

    /// The key.
    pub fn key(&self) -> &Scale<S> {
        &self.key
    }

    fn tone(&self, pc: PitchClass<S>, role: Option<usize>) -> ToneInKey<S> {
        let (degree, alteration) = place_in_key(pc, &self.key);
        ToneInKey {
            pitch_class: pc,
            role,
            degree,
            alteration,
        }
    }

    /// Where the root sits in the key.
    pub fn root(&self) -> ToneInKey<S> {
        let root = self.chord.root();
        self.tone(root, self.chord.role_of(root))
    }

    /// Every tone, in role order, with its degree and alteration.
    pub fn tones(&self) -> Vec<ToneInKey<S>> {
        self.chord
            .tones()
            .into_iter()
            .enumerate()
            .map(|(role, pc)| self.tone(pc, Some(role)))
            .collect()
    }

    /// True when every tone (and the root) is in the key.
    pub fn is_diatonic(&self) -> bool {
        self.root().in_key() && self.tones().iter().all(ToneInKey::in_key)
    }

    /// The tones that are in the key.
    pub fn in_key(&self) -> PitchClassSet<S> {
        self.chord.pitch_class_set() & self.key.collection()
    }

    /// The tones that are not in the key.
    pub fn out_of_key(&self) -> PitchClassSet<S> {
        &self.chord.pitch_class_set() - &self.key.collection()
    }

    /// The Roman numeral, when the chord is diatonic: the root's degree and each tone's steps above
    /// it, in role order (a ninth chord is steps 0, 2, 4, 6, 8).
    pub fn numeral(&self) -> Option<RomanNumeral> {
        if !self.is_diatonic() {
            return None;
        }
        let n = self.key.len() as i64;
        let root = self.root().degree;
        let mut steps = Vec::new();
        let mut previous = 0;
        for tone in self.tones() {
            let offset = (tone.degree - root).rem_euclid(n);
            let step = if steps.is_empty() {
                offset
            } else {
                previous + (offset - previous).rem_euclid(n)
            };
            steps.push(step);
            previous = step;
        }
        Some(root + ScaleStepShape::from_steps(steps))
    }

    /// The same notes read in another key: only the labels change.
    pub fn reread(&self, key: &Scale<S>) -> ChordInKey<S> {
        ChordInKey::new(self.chord.clone(), key.clone())
    }

    /// The same degrees and alterations realized in another key: the chord keeps its function.
    pub fn transfer(&self, key: &Scale<S>) -> ChordInKey<S> {
        let moved = |t: ToneInKey<S>| key.note_at(t.degree) + t.alteration;
        let root = moved(self.root());
        let shape = ChordShape::from_intervals(self.tones().into_iter().map(|t| moved(t) - root));
        ChordInKey::new(Chord::new(root, shape), key.clone())
    }

    /// Each altered tone moved to the key's note on its degree (a projection onto the key; tones
    /// that land on the same note merge). Applying it twice changes nothing more.
    pub fn snapped(&self) -> ChordInKey<S> {
        let root = self.key.note_at(self.root().degree);
        let mut notes: Vec<PitchClass<S>> = Vec::new();
        for tone in self.tones() {
            let pc = self.key.note_at(tone.degree);
            if !notes.contains(&pc) {
                notes.push(pc);
            }
        }
        let shape = ChordShape::from_intervals(notes.into_iter().map(|pc| pc - root));
        ChordInKey::new(Chord::new(root, shape), self.key.clone())
    }

    /// The chord without its altered tones (the root stays the reference even if it is dropped).
    pub fn diatonic_part(&self) -> ChordInKey<S> {
        let root = self.chord.root();
        let shape = ChordShape::from_intervals(
            self.tones()
                .into_iter()
                .filter(ToneInKey::in_key)
                .map(|t| t.pitch_class - root),
        );
        ChordInKey::new(Chord::new(root, shape), self.key.clone())
    }
}

impl<S: System> fmt::Debug for ChordInKey<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} in {}", self.chord, self.key)
    }
}

impl<S: System> fmt::Display for ChordInKey<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

impl<S: System> Chord<S> {
    /// This chord read in a key.
    pub fn in_key(&self, key: &Scale<S>) -> ChordInKey<S> {
        ChordInKey::new(self.clone(), key.clone())
    }
}
