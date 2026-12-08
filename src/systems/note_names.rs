//! Note names: the meantone lattice. Coordinates are (fifths, octaves); the origin is C0.
//! Explicit constructors build intervals from a quality and a number, and notes from a letter and
//! accidentals. The notation prints and parses the usual spellings (M3, m7, A4, d5, C♯4, E♭).

use crate::lattice::{LatticeVector, MAX_RANK};
use crate::pitch::{Interval, PitchClass};
use crate::system::System;
use std::fmt;

/// Spelled note names. Size is letter steps, so B♯3 and C4 are different notes in different octaves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct NoteNames;

/// Fifths of the major or perfect interval in each letter-step class (unison, second, ..., seventh).
const REFERENCE_FIFTHS: [i64; 7] = [0, 2, 4, -1, 1, 3, 5];
/// Whether each letter-step class is perfect (unison, fourth, fifth) or imperfect.
const IS_PERFECT: [bool; 7] = [true, false, false, true, true, false, false];
const LETTERS_BY_FIFTH: [char; 7] = ['F', 'C', 'G', 'D', 'A', 'E', 'B'];

/// The quality of a spelled interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quality {
    /// Perfect (unisons, fourths, fifths and their compounds).
    Perfect,
    /// Major (seconds, thirds, sixths, sevenths and their compounds).
    Major,
    /// Minor (one chromatic semitone below major).
    Minor,
    /// Augmented this many times (1 is augmented, 2 doubly augmented).
    Augmented(u32),
    /// Diminished this many times (1 is diminished, 2 doubly diminished).
    Diminished(u32),
}

/// The ascending interval with this quality and number (3 is a third, 10 a tenth). None when the
/// quality does not exist for the number, such as a major fifth or a perfect third.
pub const fn interval(quality: Quality, number: i64) -> Option<Interval<NoteNames>> {
    if number < 1 {
        return None;
    }
    let steps = number - 1;
    let class = steps.rem_euclid(7) as usize;
    let perfect = IS_PERFECT[class];
    let deviation = match (perfect, quality) {
        (true, Quality::Perfect) | (false, Quality::Major) => 0,
        (false, Quality::Minor) => -1,
        (_, Quality::Augmented(k)) if k >= 1 => k as i64,
        (true, Quality::Diminished(k)) if k >= 1 => -(k as i64),
        (false, Quality::Diminished(k)) if k >= 1 => -(k as i64) - 1,
        _ => return None,
    };
    let fifths = REFERENCE_FIFTHS[class] + 7 * deviation;
    let octaves = (steps - 4 * fifths) / 7;
    let mut c = [0; MAX_RANK];
    c[0] = fifths;
    c[1] = octaves;
    Some(Interval::raw(LatticeVector(c)))
}

/// A letter name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Letter {
    /// C.
    C,
    /// D.
    D,
    /// E.
    E,
    /// F.
    F,
    /// G.
    G,
    /// A.
    A,
    /// B.
    B,
}

impl Letter {
    /// Position on the line of fifths of the natural note.
    pub const fn fifths(self) -> i64 {
        match self {
            Letter::F => -1,
            Letter::C => 0,
            Letter::G => 1,
            Letter::D => 2,
            Letter::A => 3,
            Letter::E => 4,
            Letter::B => 5,
        }
    }

    /// Letter steps above C.
    pub const fn steps_above_c(self) -> i64 {
        match self {
            Letter::C => 0,
            Letter::D => 1,
            Letter::E => 2,
            Letter::F => 3,
            Letter::G => 4,
            Letter::A => 5,
            Letter::B => 6,
        }
    }

    fn from_char(c: char) -> Option<Letter> {
        Some(match c.to_ascii_uppercase() {
            'C' => Letter::C,
            'D' => Letter::D,
            'E' => Letter::E,
            'F' => Letter::F,
            'G' => Letter::G,
            'A' => Letter::A,
            'B' => Letter::B,
            _ => return None,
        })
    }
}

/// The pitch class with this letter and number of accidentals (positive sharps, negative flats).
pub const fn note(letter: Letter, accidentals: i64) -> PitchClass<NoteNames> {
    let mut c = [0; MAX_RANK];
    c[0] = letter.fifths() + 7 * accidentals;
    PitchClass::raw(LatticeVector(c))
}

fn letter_steps(v: &LatticeVector) -> i64 {
    4 * v.0[0] + 7 * v.0[1]
}

fn semitones(v: &LatticeVector) -> i64 {
    7 * v.0[0] + 12 * v.0[1]
}

fn quality_text(class: usize, deviation: i64) -> String {
    match (IS_PERFECT[class], deviation) {
        (true, 0) => "P".into(),
        (false, 0) => "M".into(),
        (false, -1) => "m".into(),
        (_, d) if d > 0 => "A".repeat(d as usize),
        (true, d) => "d".repeat((-d) as usize),
        (false, d) => "d".repeat((-d - 1) as usize),
    }
}

fn interval_text(fifths: i64, steps: i64) -> String {
    let class = steps.rem_euclid(7) as usize;
    let deviation = (fifths - REFERENCE_FIFTHS[class]).div_euclid(7);
    format!("{}{}", quality_text(class, deviation), steps + 1)
}

fn accidental_text(n: i64) -> String {
    if n >= 0 {
        "♯".repeat(n as usize)
    } else {
        "♭".repeat((-n) as usize)
    }
}

/// The letter and accidental count of a pitch class given by its fifths.
fn spell(fifths: i64) -> (char, i64) {
    let (accidentals, r) = ((fifths + 1).div_euclid(7), (fifths + 1).rem_euclid(7));
    (LETTERS_BY_FIFTH[r as usize], accidentals)
}

fn parse_accidentals(s: &str) -> (i64, &str) {
    let mut n = 0;
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        n += match c {
            '#' | '♯' => 1,
            'x' | '𝄪' => 2,
            'b' | '♭' => -1,
            '𝄫' => -2,
            _ => break,
        };
        rest = &rest[c.len_utf8()..];
    }
    (n, rest)
}

/// (letter, accidentals, remaining text) of a note name.
fn parse_note(s: &str) -> Option<(Letter, i64, &str)> {
    let s = s.trim();
    let letter = Letter::from_char(s.chars().next()?)?;
    let (accidentals, rest) = parse_accidentals(&s[1..]);
    Some((letter, accidentals, rest))
}

fn parse_quality(text: &str) -> Option<Quality> {
    match text {
        "P" => Some(Quality::Perfect),
        "M" => Some(Quality::Major),
        "m" => Some(Quality::Minor),
        q if !q.is_empty() && q.chars().all(|c| c == 'A') => {
            Some(Quality::Augmented(q.len() as u32))
        }
        q if !q.is_empty() && q.chars().all(|c| c == 'd') => {
            Some(Quality::Diminished(q.len() as u32))
        }
        _ => None,
    }
}

fn parse_interval_name(s: &str) -> Option<LatticeVector> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix('-') {
        return parse_interval_name(rest).map(|v| -v);
    }
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (quality, number) = s.split_at(split);
    interval(parse_quality(quality)?, number.parse().ok()?).map(|i| i.vector())
}

impl System for NoteNames {
    const RANK: usize = 2;
    const PERIOD_AXIS: usize = 1;
    const PERIOD_STEPS: i64 = 1;
    const NAME: &'static str = "note names";

    fn size(v: &LatticeVector) -> f64 {
        letter_steps(v) as f64
    }

    fn display_tiebreak(v: &LatticeVector) -> f64 {
        semitones(v) as f64
    }

    fn write_interval(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if letter_steps(v) < 0 {
            write!(f, "-{}", interval_text(-v.0[0], -letter_steps(v)))
        } else {
            write!(f, "{}", interval_text(v.0[0], letter_steps(v)))
        }
    }

    fn write_interval_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", interval_text(v.0[0], (4 * v.0[0]).rem_euclid(7)))
    }

    fn write_pitch(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (letter, accidentals) = spell(v.0[0]);
        write!(
            f,
            "{letter}{}{}",
            accidental_text(accidentals),
            letter_steps(v).div_euclid(7)
        )
    }

    fn write_pitch_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (letter, accidentals) = spell(v.0[0]);
        write!(f, "{letter}{}", accidental_text(accidentals))
    }

    fn chord_symbols(notes: &[LatticeVector]) -> Vec<String> {
        crate::vocab::note_names::chord_symbols_of(notes)
    }

    fn rooted_chord_symbol(root: &LatticeVector, notes: &[LatticeVector]) -> Option<String> {
        crate::vocab::note_names::rooted_chord_symbol_of(root, notes)
    }

    fn mode_name(intervals: &[LatticeVector]) -> Option<String> {
        crate::vocab::note_names::mode_name_of(intervals)
    }

    fn parse_interval(s: &str) -> Option<LatticeVector> {
        parse_interval_name(s)
    }

    fn parse_pitch(s: &str) -> Option<LatticeVector> {
        let (letter, accidentals, rest) = parse_note(s)?;
        let octave: i64 = rest.trim().parse().ok()?;
        let fifths = letter.fifths() + 7 * accidentals;
        let o = 7 * octave + letter.steps_above_c() - 4 * fifths;
        (o % 7 == 0).then(|| LatticeVector::from_coordinates(&[fifths, o / 7]))
    }

    fn parse_pitch_class(s: &str) -> Option<LatticeVector> {
        let (letter, accidentals, rest) = parse_note(s)?;
        rest.trim()
            .is_empty()
            .then(|| note(letter, accidentals).vector())
    }
}
