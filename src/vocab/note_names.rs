//! Vocabulary for note names, with explicit names: intervals, notes, chord shapes, modes and scale
//! step shapes, plus chord symbols and the neo-Riemannian moves. None of this is in the core; it is
//! data built on it. A music-friendly layer (short names like M3 or I–VII) belongs to the Python
//! interface, not here.

use crate::chord::{Chord, ChordShape, PitchClassSet, readings_of};
use crate::lattice::LatticeVector;
use crate::pitch::PitchClass;
use crate::systems::NoteNames;
use crate::transform::{NeoRiemannianMoves, neo_riemannian};

/// Intervals by quality and number.
pub mod intervals {
    use crate::pitch::Interval;
    pub use crate::systems::note_names::{Quality, interval};
    use crate::systems::{NoteNames, note_names::Quality::*};

    const fn known(quality: Quality, number: i64) -> Interval<NoteNames> {
        match interval(quality, number) {
            Some(i) => i,
            None => panic!("not an interval"),
        }
    }

    /// Perfect unison.
    pub const UNISON: Interval<NoteNames> = known(Perfect, 1);
    /// Augmented unison: the chromatic semitone (C to C♯).
    pub const AUGMENTED_UNISON: Interval<NoteNames> = known(Augmented(1), 1);
    /// Minor second: the diatonic semitone (C to D♭).
    pub const MINOR_SECOND: Interval<NoteNames> = known(Minor, 2);
    /// Major second.
    pub const MAJOR_SECOND: Interval<NoteNames> = known(Major, 2);
    /// Augmented second.
    pub const AUGMENTED_SECOND: Interval<NoteNames> = known(Augmented(1), 2);
    /// Minor third.
    pub const MINOR_THIRD: Interval<NoteNames> = known(Minor, 3);
    /// Major third.
    pub const MAJOR_THIRD: Interval<NoteNames> = known(Major, 3);
    /// Diminished fourth.
    pub const DIMINISHED_FOURTH: Interval<NoteNames> = known(Diminished(1), 4);
    /// Perfect fourth.
    pub const PERFECT_FOURTH: Interval<NoteNames> = known(Perfect, 4);
    /// Augmented fourth.
    pub const AUGMENTED_FOURTH: Interval<NoteNames> = known(Augmented(1), 4);
    /// Diminished fifth.
    pub const DIMINISHED_FIFTH: Interval<NoteNames> = known(Diminished(1), 5);
    /// Perfect fifth.
    pub const PERFECT_FIFTH: Interval<NoteNames> = known(Perfect, 5);
    /// Augmented fifth.
    pub const AUGMENTED_FIFTH: Interval<NoteNames> = known(Augmented(1), 5);
    /// Minor sixth.
    pub const MINOR_SIXTH: Interval<NoteNames> = known(Minor, 6);
    /// Major sixth.
    pub const MAJOR_SIXTH: Interval<NoteNames> = known(Major, 6);
    /// Diminished seventh.
    pub const DIMINISHED_SEVENTH: Interval<NoteNames> = known(Diminished(1), 7);
    /// Minor seventh.
    pub const MINOR_SEVENTH: Interval<NoteNames> = known(Minor, 7);
    /// Major seventh.
    pub const MAJOR_SEVENTH: Interval<NoteNames> = known(Major, 7);
    /// Perfect octave.
    pub const OCTAVE: Interval<NoteNames> = known(Perfect, 8);
    /// Minor ninth.
    pub const MINOR_NINTH: Interval<NoteNames> = known(Minor, 9);
    /// Major ninth.
    pub const MAJOR_NINTH: Interval<NoteNames> = known(Major, 9);
    /// Augmented ninth.
    pub const AUGMENTED_NINTH: Interval<NoteNames> = known(Augmented(1), 9);
    /// Perfect eleventh.
    pub const PERFECT_ELEVENTH: Interval<NoteNames> = known(Perfect, 11);
    /// Augmented eleventh.
    pub const AUGMENTED_ELEVENTH: Interval<NoteNames> = known(Augmented(1), 11);
    /// Minor thirteenth.
    pub const MINOR_THIRTEENTH: Interval<NoteNames> = known(Minor, 13);
    /// Major thirteenth.
    pub const MAJOR_THIRTEENTH: Interval<NoteNames> = known(Major, 13);
}

/// Pitch classes by letter and accidental.
pub mod notes {
    use crate::pitch::PitchClass;
    use crate::systems::NoteNames;
    pub use crate::systems::note_names::{Letter, note};

    macro_rules! notes {
        ($($name:ident = $letter:ident $acc:expr, $doc:literal;)*) => {
            $(#[doc = $doc] pub const $name: PitchClass<NoteNames> = note(Letter::$letter, $acc);)*
        };
    }

    notes! {
        C = C 0, "C."; D = D 0, "D."; E = E 0, "E."; F = F 0, "F."; G = G 0, "G."; A = A 0, "A."; B = B 0, "B.";
        C_SHARP = C 1, "C♯."; D_SHARP = D 1, "D♯."; E_SHARP = E 1, "E♯."; F_SHARP = F 1, "F♯.";
        G_SHARP = G 1, "G♯."; A_SHARP = A 1, "A♯."; B_SHARP = B 1, "B♯.";
        C_FLAT = C -1, "C♭."; D_FLAT = D -1, "D♭."; E_FLAT = E -1, "E♭."; F_FLAT = F -1, "F♭.";
        G_FLAT = G -1, "G♭."; A_FLAT = A -1, "A♭."; B_FLAT = B -1, "B♭.";
    }
}

/// Chord shapes (qualities), as interval classes above the root in role order.
pub mod chords {
    use super::intervals::*;
    use crate::chord::ChordShape;
    use crate::pitch::Interval;
    use crate::systems::NoteNames;

    fn shape(tones: &[Interval<NoteNames>]) -> ChordShape<NoteNames> {
        ChordShape::from_intervals(tones.iter().copied())
    }

    /// Major triad: root, major third, perfect fifth.
    pub fn major_triad() -> ChordShape<NoteNames> {
        shape(&[UNISON, MAJOR_THIRD, PERFECT_FIFTH])
    }
    /// Minor triad: root, minor third, perfect fifth.
    pub fn minor_triad() -> ChordShape<NoteNames> {
        shape(&[UNISON, MINOR_THIRD, PERFECT_FIFTH])
    }
    /// Diminished triad.
    pub fn diminished_triad() -> ChordShape<NoteNames> {
        shape(&[UNISON, MINOR_THIRD, DIMINISHED_FIFTH])
    }
    /// Augmented triad.
    pub fn augmented_triad() -> ChordShape<NoteNames> {
        shape(&[UNISON, MAJOR_THIRD, AUGMENTED_FIFTH])
    }
    /// Suspended second.
    pub fn suspended_second() -> ChordShape<NoteNames> {
        shape(&[UNISON, MAJOR_SECOND, PERFECT_FIFTH])
    }
    /// Suspended fourth.
    pub fn suspended_fourth() -> ChordShape<NoteNames> {
        shape(&[UNISON, PERFECT_FOURTH, PERFECT_FIFTH])
    }
    /// Dominant seventh.
    pub fn dominant_seventh() -> ChordShape<NoteNames> {
        major_triad() | MINOR_SEVENTH
    }
    /// Major seventh.
    pub fn major_seventh() -> ChordShape<NoteNames> {
        major_triad() | MAJOR_SEVENTH
    }
    /// Minor seventh.
    pub fn minor_seventh() -> ChordShape<NoteNames> {
        minor_triad() | MINOR_SEVENTH
    }
    /// Half-diminished seventh.
    pub fn half_diminished_seventh() -> ChordShape<NoteNames> {
        diminished_triad() | MINOR_SEVENTH
    }
    /// Diminished seventh.
    pub fn diminished_seventh() -> ChordShape<NoteNames> {
        diminished_triad() | DIMINISHED_SEVENTH
    }
    /// Minor triad with a major seventh.
    pub fn minor_major_seventh() -> ChordShape<NoteNames> {
        minor_triad() | MAJOR_SEVENTH
    }
    /// Major triad with a major sixth.
    pub fn major_sixth() -> ChordShape<NoteNames> {
        major_triad() | MAJOR_SIXTH
    }
    /// Minor triad with a major sixth.
    pub fn minor_sixth() -> ChordShape<NoteNames> {
        minor_triad() | MAJOR_SIXTH
    }
    /// Dominant ninth.
    pub fn dominant_ninth() -> ChordShape<NoteNames> {
        dominant_seventh() | MAJOR_NINTH
    }
    /// Major ninth.
    pub fn major_ninth() -> ChordShape<NoteNames> {
        major_seventh() | MAJOR_NINTH
    }
    /// Minor ninth.
    pub fn minor_ninth() -> ChordShape<NoteNames> {
        minor_seventh() | MAJOR_NINTH
    }
    /// Major triad with an added ninth.
    pub fn added_ninth() -> ChordShape<NoteNames> {
        major_triad() | MAJOR_NINTH
    }
}

/// Modes, as intervals above the tonic.
pub mod modes {
    use super::intervals::*;
    use crate::pitch::Interval;
    use crate::scale::Mode;
    use crate::systems::NoteNames;

    fn mode(intervals: &[Interval<NoteNames>]) -> Mode<NoteNames> {
        Mode::from_intervals(intervals.iter().copied()).expect("vocabulary modes are valid")
    }

    /// Ionian (major).
    pub fn ionian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MAJOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
            MAJOR_SEVENTH,
        ])
    }
    /// Dorian.
    pub fn dorian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
            MINOR_SEVENTH,
        ])
    }
    /// Phrygian.
    pub fn phrygian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MINOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MINOR_SIXTH,
            MINOR_SEVENTH,
        ])
    }
    /// Lydian.
    pub fn lydian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MAJOR_THIRD,
            AUGMENTED_FOURTH,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
            MAJOR_SEVENTH,
        ])
    }
    /// Mixolydian.
    pub fn mixolydian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MAJOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
            MINOR_SEVENTH,
        ])
    }
    /// Aeolian (natural minor).
    pub fn aeolian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MINOR_SIXTH,
            MINOR_SEVENTH,
        ])
    }
    /// Locrian.
    pub fn locrian() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MINOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            DIMINISHED_FIFTH,
            MINOR_SIXTH,
            MINOR_SEVENTH,
        ])
    }
    /// Harmonic minor.
    pub fn harmonic_minor() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MINOR_SIXTH,
            MAJOR_SEVENTH,
        ])
    }
    /// Melodic minor (ascending).
    pub fn melodic_minor() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MINOR_THIRD,
            PERFECT_FOURTH,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
            MAJOR_SEVENTH,
        ])
    }
    /// Major pentatonic.
    pub fn major_pentatonic() -> Mode<NoteNames> {
        mode(&[
            UNISON,
            MAJOR_SECOND,
            MAJOR_THIRD,
            PERFECT_FIFTH,
            MAJOR_SIXTH,
        ])
    }

    /// Every named mode, with its name.
    pub fn all() -> Vec<(&'static str, Mode<NoteNames>)> {
        vec![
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
        ]
    }
}

/// Scale step shapes: which degrees above a root degree a Roman numeral takes.
pub mod step_shapes {
    use crate::scale::ScaleStepShape;

    /// Steps 0, 2, 4: a triad of every other degree (a tertian triad in a seven-note scale).
    pub fn triad() -> ScaleStepShape {
        ScaleStepShape::labeled("", [0, 2, 4])
    }
    /// Steps 0, 2, 4, 6.
    pub fn seventh_chord() -> ScaleStepShape {
        ScaleStepShape::labeled("7", [0, 2, 4, 6])
    }
    /// Steps 0, 2, 4, 6, 8.
    pub fn ninth_chord() -> ScaleStepShape {
        ScaleStepShape::labeled("9", [0, 2, 4, 6, 8])
    }
    /// Steps 0, 3, 6: stacked fourths in a seven-note scale.
    pub fn quartal_triad() -> ScaleStepShape {
        ScaleStepShape::labeled("q", [0, 3, 6])
    }
}

/// Parallel, leading-tone exchange and relative on note-name triads.
pub fn neo_riemannian_moves() -> NeoRiemannianMoves<NoteNames> {
    neo_riemannian(&chords::major_triad(), &chords::minor_triad())
}

fn named_qualities() -> Vec<(&'static str, ChordShape<NoteNames>)> {
    use chords::*;
    vec![
        ("", major_triad()),
        ("m", minor_triad()),
        ("dim", diminished_triad()),
        ("+", augmented_triad()),
        ("sus2", suspended_second()),
        ("sus4", suspended_fourth()),
        ("7", dominant_seventh()),
        ("maj7", major_seventh()),
        ("m7", minor_seventh()),
        ("ø7", half_diminished_seventh()),
        ("o7", diminished_seventh()),
        ("m(maj7)", minor_major_seventh()),
        ("6", major_sixth()),
        ("m6", minor_sixth()),
        ("9", dominant_ninth()),
        ("maj9", major_ninth()),
        ("m9", minor_ninth()),
        ("add9", added_ninth()),
    ]
}

/// Every named chord quality, as shapes (for `readings_of`).
pub fn chord_qualities() -> Vec<ChordShape<NoteNames>> {
    named_qualities().into_iter().map(|(_, q)| q).collect()
}

/// Every rooted reading of a set of notes with the named qualities: {C E G A} reads as Am7 and C6.
pub fn chord_readings(set: &PitchClassSet<NoteNames>) -> Vec<Chord<NoteNames>> {
    readings_of(set, &chord_qualities())
}

fn set_of(notes: &[LatticeVector]) -> PitchClassSet<NoteNames> {
    PitchClassSet::from_notes(notes.iter().map(|&v| PitchClass::from_vector(v)))
}

/// Every chord symbol that spells exactly these notes (C6 and Am7 are both returned for one set).
pub fn chord_symbols_of(notes: &[LatticeVector]) -> Vec<String> {
    let set = set_of(notes);
    let mut out = Vec::new();
    for (suffix, quality) in named_qualities() {
        for root in set.notes() {
            if (root + &quality).pitch_class_set() == set {
                out.push(format!("{root}{suffix}"));
            }
        }
    }
    out
}

/// The chord symbol for these notes read from `root`, if a named quality fits.
pub fn rooted_chord_symbol_of(root: &LatticeVector, notes: &[LatticeVector]) -> Option<String> {
    let set = set_of(notes);
    let root = PitchClass::<NoteNames>::from_vector(*root);
    named_qualities()
        .into_iter()
        .find(|(_, quality)| (root + quality).pitch_class_set() == set)
        .map(|(suffix, _)| format!("{root}{suffix}"))
}

/// The name of a mode given by its intervals above the tonic, if it is a named one.
pub fn mode_name_of(intervals: &[LatticeVector]) -> Option<String> {
    modes::all()
        .into_iter()
        .find(|(_, m)| {
            m.intervals_above_tonic()
                .iter()
                .map(|i| i.vector())
                .eq(intervals.iter().copied())
        })
        .map(|(name, _)| name.to_string())
}
