//! Note names: the meantone lattice. Coordinates are (fifths, octaves); the origin is C0.
//! Intervals print as M3, m7, A4, d5, M9; pitches as C♯4; pitch classes as E♭.

use crate::lattice::Vector;
use crate::system::System;
use std::fmt;

/// Spelled note names. Size is letter steps, so B♯3 and C4 are different notes in different octaves.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct Names;

/// Fifths of the major or perfect interval in each letter-step class (P1 M2 M3 P4 P5 M6 M7).
const REF: [i64; 7] = [0, 2, 4, -1, 1, 3, 5];
const PERFECT: [bool; 7] = [true, false, false, true, true, false, false];
const LETTER_BY_FIFTH: [char; 7] = ['F', 'C', 'G', 'D', 'A', 'E', 'B'];
const STEP_OF_LETTER: [(char, i64, i64); 7] = [
    ('C', 0, 0),
    ('D', 1, 2),
    ('E', 2, 4),
    ('F', 3, -1),
    ('G', 4, 1),
    ('A', 5, 3),
    ('B', 6, 5),
];

fn steps(v: &Vector) -> i64 {
    4 * v.0[0] + 7 * v.0[1]
}

fn semitones(v: &Vector) -> i64 {
    7 * v.0[0] + 12 * v.0[1]
}

fn quality(g: usize, d: i64) -> String {
    match (PERFECT[g], d) {
        (true, 0) => "P".into(),
        (false, 0) => "M".into(),
        (false, -1) => "m".into(),
        (_, d) if d > 0 => "A".repeat(d as usize),
        (true, d) => "d".repeat((-d) as usize),
        (false, d) => "d".repeat((-d - 1) as usize),
    }
}

fn interval_text(fifths: i64, steps: i64) -> String {
    let g = steps.rem_euclid(7) as usize;
    let d = (fifths - REF[g]).div_euclid(7);
    format!("{}{}", quality(g, d), steps + 1)
}

fn accidentals(n: i64) -> String {
    if n >= 0 {
        "♯".repeat(n as usize)
    } else {
        "♭".repeat((-n) as usize)
    }
}

/// The letter and accidental count of a pitch class given by its fifths.
fn spell(fifths: i64) -> (char, i64) {
    let (acc, r) = ((fifths + 1).div_euclid(7), (fifths + 1).rem_euclid(7));
    (LETTER_BY_FIFTH[r as usize], acc)
}

fn parse_accidentals(s: &str) -> Option<(i64, &str)> {
    let mut n = 0;
    let mut rest = s;
    while let Some(c) = rest.chars().next() {
        let d = match c {
            '#' | '♯' => 1,
            'x' | '𝄪' => 2,
            'b' | '♭' => -1,
            '𝄫' => -2,
            _ => break,
        };
        n += d;
        rest = &rest[c.len_utf8()..];
    }
    Some((n, rest))
}

/// (fifths, letter step, remaining text) of a note name.
fn parse_note(s: &str) -> Option<(i64, i64, &str)> {
    let s = s.trim();
    let first = s.chars().next()?.to_ascii_uppercase();
    let &(_, step, f) = STEP_OF_LETTER.iter().find(|(c, _, _)| *c == first)?;
    let (acc, rest) = parse_accidentals(&s[1..])?;
    Some((f + 7 * acc, step, rest))
}

fn parse_interval_name(s: &str) -> Option<Vector> {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix('-') {
        return parse_interval_name(rest).map(|v| -v);
    }
    let split = s.find(|c: char| c.is_ascii_digit())?;
    let (q, n) = s.split_at(split);
    let number: i64 = n.parse().ok()?;
    if number < 1 {
        return None;
    }
    let st = number - 1;
    let g = st.rem_euclid(7) as usize;
    let d = match (PERFECT[g], q) {
        (true, "P") | (false, "M") => 0,
        (false, "m") => -1,
        (_, q) if !q.is_empty() && q.chars().all(|c| c == 'A') => q.len() as i64,
        (true, q) if !q.is_empty() && q.chars().all(|c| c == 'd') => -(q.len() as i64),
        (false, q) if !q.is_empty() && q.chars().all(|c| c == 'd') => -(q.len() as i64) - 1,
        _ => return None,
    };
    let f = REF[g] + 7 * d;
    let o = st - 4 * f;
    (o % 7 == 0).then(|| Vector::from_slice(&[f, o / 7]))
}

impl System for Names {
    const RANK: usize = 2;
    const PERIOD_AXIS: usize = 1;
    const PERIOD_STEPS: i64 = 1;
    const NAME: &'static str = "names";

    fn size(v: &Vector) -> f64 {
        steps(v) as f64
    }

    fn tiebreak(v: &Vector) -> f64 {
        semitones(v) as f64
    }

    fn write_interval(v: &Vector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if steps(v) < 0 {
            write!(f, "-{}", interval_text(-v.0[0], -steps(v)))
        } else {
            write!(f, "{}", interval_text(v.0[0], steps(v)))
        }
    }

    fn write_interval_class(v: &Vector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", interval_text(v.0[0], (4 * v.0[0]).rem_euclid(7)))
    }

    fn write_pitch(v: &Vector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (letter, acc) = spell(v.0[0]);
        write!(f, "{letter}{}{}", accidentals(acc), steps(v).div_euclid(7))
    }

    fn write_pitch_class(v: &Vector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (letter, acc) = spell(v.0[0]);
        write!(f, "{letter}{}", accidentals(acc))
    }

    fn chord_symbol(notes: &[Vector]) -> Option<String> {
        let names = crate::vocab::names::symbols_of(notes);
        (!names.is_empty()).then(|| names.join("/"))
    }

    fn mode_name(steps: &[Vector]) -> Option<String> {
        crate::vocab::names::mode_name_of(steps)
    }

    fn parse_interval(s: &str) -> Option<Vector> {
        parse_interval_name(s)
    }

    fn parse_pitch(s: &str) -> Option<Vector> {
        let (fifths, step, rest) = parse_note(s)?;
        let octave: i64 = rest.trim().parse().ok()?;
        let o = 7 * octave + step - 4 * fifths;
        (o % 7 == 0).then(|| Vector::from_slice(&[fifths, o / 7]))
    }

    fn parse_pitch_class(s: &str) -> Option<Vector> {
        let (fifths, _, rest) = parse_note(s)?;
        rest.trim()
            .is_empty()
            .then(|| Vector::from_slice(&[fifths, 0]))
    }
}
