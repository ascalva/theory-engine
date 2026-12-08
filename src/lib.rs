//! Music theory as a typed algebra, with geometry as a second view. See DESIGN.md.
//!
//! Points (pitches, pitch classes, degrees) and vectors (intervals, interval classes, steps) follow
//! the rules of an affine space: point + vector is a point, point − point is a vector, and
//! point + point does not compile. Shapes are placed on points to make chords, scales and Roman
//! numerals. Scales, transformations, tunings and temperaments are maps, applied with `apply`.
//! Names here are explicit (MAJOR_THIRD, major_triad, ScaleDegree::from_ordinal); the Python
//! interface is where short musical names (M3, maj, II) belong.
//!
//! ```
//! use theory_engine::prelude::*;
//! use theory_engine::vocab::note_names::{chords::*, intervals::*, modes::*, notes::*, step_shapes::*};
//! use theory_engine::vocab::note_names::neo_riemannian_moves;
//!
//! let c4 = C.in_period(4);
//! assert_eq!(c4 + MAJOR_THIRD, E.in_period(4));
//! assert_eq!(E.in_period(4) - c4, MAJOR_THIRD);
//!
//! let c_major = C + ionian();
//! let (second, fifth, sixth) = (
//!     ScaleDegree::from_ordinal(2),
//!     ScaleDegree::from_ordinal(5),
//!     ScaleDegree::from_ordinal(6),
//! );
//! // A chord from a scale degree, and the same numeral borrowed from the parallel minor.
//! assert_eq!(c_major.chord_of(&(second + triad())), D + minor_triad());
//! assert_eq!(c_major.parallel(&aeolian()).chord_of(&(sixth + triad())), A_FLAT + major_triad());
//! // The dominant seventh of the dominant.
//! let applied = c_major.tonicized_at(fifth, &ionian()).chord_of(&(fifth + seventh_chord()));
//! assert_eq!(applied, D + dominant_seventh());
//!
//! let moves = neo_riemannian_moves();
//! let c = C + major_triad();
//! assert_eq!(moves.leading_tone_exchange.apply(&c).unwrap(), E + minor_triad());
//! let hexatonic_step = moves.leading_tone_exchange * moves.parallel;
//! assert_eq!(hexatonic_step.apply(&c).unwrap(), A_FLAT + major_triad());
//! // Negative harmony reflects the notes: G7 becomes the set read as Dø7 or Fm6.
//! let g7_notes = (G + dominant_seventh()).pitch_class_set();
//! assert_eq!(reflection(C, G).apply(&g7_notes).to_string(), "Dø7/Fm6");
//!
//! // C6 and Am7 are two chords with one set of notes; C/E is C major over a different bass.
//! assert_ne!(C + major_sixth(), A + minor_seventh());
//! assert_eq!((C + major_sixth()).pitch_class_set(), (A + minor_seventh()).pitch_class_set());
//! assert_eq!((C + major_triad()).inversion(1).unwrap().to_string(), "C/E");
//! ```

#![forbid(unsafe_code)]

pub mod chord;
pub mod chord_in_key;
pub mod context;
pub mod error;
pub mod geometry;
pub mod lattice;
pub mod midi;
pub mod pitch;
pub mod prelude;
pub mod scale;
pub mod symmetry;
pub mod system;
pub mod systems;
pub mod temper;
pub mod transform;
pub mod tuning;
pub mod vocab;
pub mod voicing;

pub use error::Error;
pub use system::System;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
