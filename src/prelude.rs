//! The core types and functions: `use theory_engine::prelude::*;`. Vocabularies are separate
//! (`theory_engine::vocab::note_names`), so names like C, MAJOR_THIRD or major_triad() are
//! imported on purpose.

pub use crate::chord::{Chord, ChordShape, Collection, PitchClassSet, SlashChord, readings_of};
pub use crate::chord_in_key::{ChordInKey, ToneInKey, place_in_key};
pub use crate::context::{ChordRequest, ContextChange, ContextPolicy, Placement, place_chord};
pub use crate::error::Error;
pub use crate::geometry::{
    CircleView, FourierCoefficient, VoiceLeading, circle_view, fourier_coefficients,
    maximally_even_set, minimal_voice_leading,
};
pub use crate::midi::{MidiMapping, MidiNote, equal_twelve_pitch};
pub use crate::pitch::{Interval, IntervalClass, Pitch, PitchClass};
pub use crate::scale::{
    Mode, Modulation, RomanNumeral, Scale, ScaleDegree, ScaleStepShape, modulation_between,
    pivot_chords, scales_on_collection,
};
pub use crate::symmetry::{
    Equivalence, is_transpositionally_symmetric, normal_form, reflections_fixing, stabilizer,
    transpositions_fixing,
};
pub use crate::system::System;
pub use crate::systems::{EqualDivision, JustIntonation, NoteNames};
pub use crate::temper::Temperament;
pub use crate::transform::{
    AffineMap, Apply, ChordMove, NeoRiemannianMoves, affine_maps_between, contextual_reflection,
    neo_riemannian, reflection, shortest_move_sequence, tone_roles, transposition,
};
pub use crate::tuning::{LinearTuning, TableTuning, Tuning};
pub use crate::voicing::{Voicing, VoicingRequest, VoicingWeights, voice_chord, voice_slash_chord};
