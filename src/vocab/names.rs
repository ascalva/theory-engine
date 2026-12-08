//! Vocabulary for note names: interval and note constants, Roman numerals, chord qualities, modes,
//! step shapes, chord symbols and P, L, R. None of this is in the core; it is data on top of it.
#![allow(non_upper_case_globals)]

use crate::chord::{Chord, Shape};
use crate::lattice::{MAX_RANK, Vector};
use crate::pitch::{Interval, Pitch, PitchClass};
use crate::scale::{Degree, Mode, StepShape};
use crate::systems::Names;
use crate::transform::{Move, plr as plr_for};

const fn iv(fifths: i64, octaves: i64) -> Interval<Names> {
    let mut c = [0; MAX_RANK];
    c[0] = fifths;
    c[1] = octaves;
    Interval::raw(Vector(c))
}

const fn pc(fifths: i64) -> PitchClass<Names> {
    let mut c = [0; MAX_RANK];
    c[0] = fifths;
    PitchClass::raw(Vector(c))
}

/// Intervals, named as musicians write them (m3 is a minor third, M3 a major third).
pub const P1: Interval<Names> = iv(0, 0);
/// Minor second.
pub const m2: Interval<Names> = iv(-5, 3);
/// Major second.
pub const M2: Interval<Names> = iv(2, -1);
/// Minor third.
pub const m3: Interval<Names> = iv(-3, 2);
/// Major third.
pub const M3: Interval<Names> = iv(4, -2);
/// Perfect fourth.
pub const P4: Interval<Names> = iv(-1, 1);
/// Augmented fourth.
pub const A4: Interval<Names> = iv(6, -3);
/// Diminished fifth.
pub const d5: Interval<Names> = iv(-6, 4);
/// Perfect fifth.
pub const P5: Interval<Names> = iv(1, 0);
/// Augmented fifth.
pub const A5: Interval<Names> = iv(8, -4);
/// Minor sixth.
pub const m6: Interval<Names> = iv(-4, 3);
/// Major sixth.
pub const M6: Interval<Names> = iv(3, -1);
/// Diminished seventh.
pub const d7: Interval<Names> = iv(-9, 6);
/// Minor seventh.
pub const m7: Interval<Names> = iv(-2, 2);
/// Major seventh.
pub const M7: Interval<Names> = iv(5, -2);
/// Octave.
pub const P8: Interval<Names> = iv(0, 1);
/// Minor ninth.
pub const m9: Interval<Names> = iv(-5, 4);
/// Major ninth.
pub const M9: Interval<Names> = iv(2, 0);
/// Augmented ninth.
pub const A9: Interval<Names> = iv(9, -4);
/// Perfect eleventh.
pub const P11: Interval<Names> = iv(-1, 2);
/// Augmented eleventh.
pub const A11: Interval<Names> = iv(6, -2);
/// Minor thirteenth.
pub const m13: Interval<Names> = iv(-4, 4);
/// Major thirteenth.
pub const M13: Interval<Names> = iv(3, 0);

/// Pitch classes. Sharps end in `s` (Fs is F♯), flats in `b` (Bb is B♭).
pub const C: PitchClass<Names> = pc(0);
/// D.
pub const D: PitchClass<Names> = pc(2);
/// E.
pub const E: PitchClass<Names> = pc(4);
/// F.
pub const F: PitchClass<Names> = pc(-1);
/// G.
pub const G: PitchClass<Names> = pc(1);
/// A.
pub const A: PitchClass<Names> = pc(3);
/// B.
pub const B: PitchClass<Names> = pc(5);
/// C♯.
pub const Cs: PitchClass<Names> = pc(7);
/// D♯.
pub const Ds: PitchClass<Names> = pc(9);
/// E♯.
pub const Es: PitchClass<Names> = pc(11);
/// F♯.
pub const Fs: PitchClass<Names> = pc(6);
/// G♯.
pub const Gs: PitchClass<Names> = pc(8);
/// A♯.
pub const As: PitchClass<Names> = pc(10);
/// B♯.
pub const Bs: PitchClass<Names> = pc(12);
/// C♭.
pub const Cb: PitchClass<Names> = pc(-7);
/// D♭.
pub const Db: PitchClass<Names> = pc(-5);
/// E♭.
pub const Eb: PitchClass<Names> = pc(-3);
/// F♭.
pub const Fb: PitchClass<Names> = pc(-8);
/// G♭.
pub const Gb: PitchClass<Names> = pc(-6);
/// A♭.
pub const Ab: PitchClass<Names> = pc(-4);
/// B♭.
pub const Bb: PitchClass<Names> = pc(-2);

/// A pitch from its name, such as "C4" or "E♭3". Panics on bad input, so use it for literals;
/// `"C4".parse::<Pitch<Names>>()` returns a `Result` instead.
pub fn pitch(name: &str) -> Pitch<Names> {
    name.parse().unwrap_or_else(|e| panic!("{e}"))
}

/// Scale degrees as Roman numerals. I is degree 0.
pub const I: Degree = Degree(0);
/// Degree 1.
pub const II: Degree = Degree(1);
/// Degree 2.
pub const III: Degree = Degree(2);
/// Degree 3.
pub const IV: Degree = Degree(3);
/// Degree 4.
pub const V: Degree = Degree(4);
/// Degree 5.
pub const VI: Degree = Degree(5);
/// Degree 6.
pub const VII: Degree = Degree(6);

fn shape(tones: &[Interval<Names>]) -> Shape<Names> {
    Shape::new(tones.iter().copied())
}

/// Major triad (P1 M3 P5).
pub fn major() -> Shape<Names> {
    shape(&[P1, M3, P5])
}
/// Minor triad (P1 m3 P5).
pub fn minor() -> Shape<Names> {
    shape(&[P1, m3, P5])
}
/// Diminished triad.
pub fn diminished() -> Shape<Names> {
    shape(&[P1, m3, d5])
}
/// Augmented triad.
pub fn augmented() -> Shape<Names> {
    shape(&[P1, M3, A5])
}
/// Suspended second.
pub fn sus2() -> Shape<Names> {
    shape(&[P1, M2, P5])
}
/// Suspended fourth.
pub fn sus4() -> Shape<Names> {
    shape(&[P1, P4, P5])
}
/// Dominant seventh.
pub fn dominant7() -> Shape<Names> {
    major() | m7
}
/// Major seventh.
pub fn major7() -> Shape<Names> {
    major() | M7
}
/// Minor seventh.
pub fn minor7() -> Shape<Names> {
    minor() | m7
}
/// Half-diminished seventh.
pub fn half_diminished7() -> Shape<Names> {
    diminished() | m7
}
/// Diminished seventh.
pub fn diminished7() -> Shape<Names> {
    diminished() | d7
}
/// Minor triad with a major seventh.
pub fn minor_major7() -> Shape<Names> {
    minor() | M7
}
/// Major sixth.
pub fn major6() -> Shape<Names> {
    major() | M6
}
/// Minor sixth.
pub fn minor6() -> Shape<Names> {
    minor() | M6
}
/// Dominant ninth.
pub fn dominant9() -> Shape<Names> {
    dominant7() | M9
}
/// Major ninth.
pub fn major9() -> Shape<Names> {
    major7() | M9
}
/// Minor ninth.
pub fn minor9() -> Shape<Names> {
    minor7() | M9
}
/// Added ninth.
pub fn add9() -> Shape<Names> {
    major() | M9
}

fn mode(steps: &[Interval<Names>]) -> Mode<Names> {
    Mode::new(steps.iter().copied()).expect("vocabulary modes are valid")
}

/// Ionian (major).
pub fn ionian() -> Mode<Names> {
    mode(&[P1, M2, M3, P4, P5, M6, M7])
}
/// Dorian.
pub fn dorian() -> Mode<Names> {
    mode(&[P1, M2, m3, P4, P5, M6, m7])
}
/// Phrygian.
pub fn phrygian() -> Mode<Names> {
    mode(&[P1, m2, m3, P4, P5, m6, m7])
}
/// Lydian.
pub fn lydian() -> Mode<Names> {
    mode(&[P1, M2, M3, A4, P5, M6, M7])
}
/// Mixolydian.
pub fn mixolydian() -> Mode<Names> {
    mode(&[P1, M2, M3, P4, P5, M6, m7])
}
/// Aeolian (natural minor).
pub fn aeolian() -> Mode<Names> {
    mode(&[P1, M2, m3, P4, P5, m6, m7])
}
/// Locrian.
pub fn locrian() -> Mode<Names> {
    mode(&[P1, m2, m3, P4, d5, m6, m7])
}
/// Harmonic minor.
pub fn harmonic_minor() -> Mode<Names> {
    mode(&[P1, M2, m3, P4, P5, m6, M7])
}
/// Melodic minor (ascending).
pub fn melodic_minor() -> Mode<Names> {
    mode(&[P1, M2, m3, P4, P5, M6, M7])
}
/// Major pentatonic.
pub fn major_pentatonic() -> Mode<Names> {
    mode(&[P1, M2, M3, P5, M6])
}

/// Steps (0, 2, 4).
pub fn triad() -> StepShape {
    StepShape::labeled("", [0, 2, 4])
}
/// Steps (0, 2, 4, 6).
pub fn seventh() -> StepShape {
    StepShape::labeled("7", [0, 2, 4, 6])
}
/// Steps (0, 2, 4, 6, 8).
pub fn ninth() -> StepShape {
    StepShape::labeled("9", [0, 2, 4, 6, 8])
}
/// Steps (0, 3, 6): stacked fourths in a seven-note scale.
pub fn quartal() -> StepShape {
    StepShape::labeled("q", [0, 3, 6])
}

/// P, L and R on note-name triads: `let [p, l, r] = plr();`.
pub fn plr() -> [Move<Names>; 3] {
    plr_for(&major())
}

fn qualities() -> Vec<(&'static str, Shape<Names>)> {
    vec![
        ("", major()),
        ("m", minor()),
        ("dim", diminished()),
        ("+", augmented()),
        ("sus2", sus2()),
        ("sus4", sus4()),
        ("7", dominant7()),
        ("maj7", major7()),
        ("m7", minor7()),
        ("ø7", half_diminished7()),
        ("o7", diminished7()),
        ("m(maj7)", minor_major7()),
        ("6", major6()),
        ("m6", minor6()),
        ("9", dominant9()),
        ("maj9", major9()),
        ("m9", minor9()),
        ("add9", add9()),
    ]
}

/// Every chord symbol that spells exactly these notes (C6 and Am7 are both returned for one set).
pub fn symbols_of(notes: &[Vector]) -> Vec<String> {
    let chord: Chord<Names> = notes.iter().map(|&v| PitchClass::from_vector(v)).collect();
    let mut out = Vec::new();
    for (suffix, q) in qualities() {
        for root in chord.notes() {
            if root + &q == chord {
                out.push(format!("{root}{suffix}"));
            }
        }
    }
    out
}

/// The name of a mode given by its steps, if it is one of the vocabulary's.
pub fn mode_name_of(steps: &[Vector]) -> Option<String> {
    let named = [
        ("ionian", ionian()),
        ("dorian", dorian()),
        ("phrygian", phrygian()),
        ("lydian", lydian()),
        ("mixolydian", mixolydian()),
        ("aeolian", aeolian()),
        ("locrian", locrian()),
        ("harmonic minor", harmonic_minor()),
        ("melodic minor", melodic_minor()),
        ("major pentatonic", major_pentatonic()),
    ];
    named
        .into_iter()
        .find(|(_, m)| {
            m.steps()
                .iter()
                .map(|i| i.vector())
                .eq(steps.iter().copied())
        })
        .map(|(n, _)| n.to_string())
}
