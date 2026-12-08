//! MIDI note numbers. A mapping ties one pitch to one note number and measures every other pitch
//! with a tuning. Cents that fall between note numbers come back as a pitch bend, so microtonal
//! systems can drive synths that accept per-note bends.

use crate::error::Error;
use crate::pitch::Pitch;
use crate::system::System;
use crate::systems::EqualDivision;
use crate::tuning::Tuning;
use crate::voicing::Voicing;

/// A note number and the bend, in cents, that tunes it exactly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MidiNote {
    /// The note number, 0 to 127.
    pub number: u8,
    /// Cents above (or below) the note number's equal-tempered pitch.
    pub bend_cents: f64,
}

/// Pitches to MIDI note numbers: `reference_pitch` is `reference_number`, and the tuning measures
/// the rest.
#[derive(Clone, Debug)]
pub struct MidiMapping<S: System, T: Tuning<S>> {
    reference_pitch: Pitch<S>,
    reference_number: u8,
    tuning: T,
}

impl<S: System, T: Tuning<S>> MidiMapping<S, T> {
    /// A mapping with one fixed pitch and a tuning.
    pub fn new(reference_pitch: Pitch<S>, reference_number: u8, tuning: T) -> Self {
        MidiMapping {
            reference_pitch,
            reference_number,
            tuning,
        }
    }

    /// The tuning.
    pub fn tuning(&self) -> &T {
        &self.tuning
    }

    /// The pitch tied to a note number.
    pub fn reference_pitch(&self) -> Pitch<S> {
        self.reference_pitch
    }

    /// The note number of the reference pitch.
    pub fn reference_number(&self) -> u8 {
        self.reference_number
    }

    /// The note number of a pitch, with the bend that tunes it. Fails outside 0 to 127.
    pub fn note(&self, pitch: &Pitch<S>) -> Result<MidiNote, Error> {
        let semitones = (self.tuning.pitch_cents(pitch)
            - self.tuning.pitch_cents(&self.reference_pitch))
            / 100.0;
        let exact = self.reference_number as f64 + semitones;
        let number = exact.round();
        if !(0.0..=127.0).contains(&number) {
            return Err(Error::OutOfRange(format!(
                "{pitch} is MIDI note {number}, outside 0 to 127"
            )));
        }
        Ok(MidiNote {
            number: number as u8,
            bend_cents: (exact - number) * 100.0,
        })
    }

    /// The note numbers of a voicing, lowest first.
    pub fn notes(&self, voicing: &Voicing<S>) -> Result<Vec<MidiNote>, Error> {
        voicing.pitches().iter().map(|p| self.note(p)).collect()
    }
}

/// A MIDI note number as a pitch of twelve equal steps, with step 0 at note 0.
pub fn equal_twelve_pitch(number: u8) -> Pitch<EqualDivision<12>> {
    Pitch::from_coordinates(&[number as i64])
}
