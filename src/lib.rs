//! Music theory as a typed algebra, with geometry as a second view. See DESIGN.md.
//!
//! Points (pitches, pitch classes, degrees) and vectors (intervals, interval classes, steps) follow
//! the rules of an affine space: point + vector is a point, point − point is a vector, and
//! point + point does not compile. Shapes are placed on points to make chords, scales and Roman
//! numerals. Scales, transformations, tunings and temperaments are maps, applied with `apply`.
//!
//! ```
//! use theory_engine::prelude::*;
//!
//! assert_eq!(pitch("C4") + M3, pitch("E4"));
//! assert_eq!(pitch("E4") - pitch("C4"), M3);
//!
//! let cmaj = C + ionian();
//! assert_eq!(cmaj.apply(II + triad()), D + minor());          // a chord from a scale degree
//! assert_eq!((C + aeolian()).apply(VI + triad()), Ab + major()); // borrowed ♭VI
//! let v_of_v = cmaj.tonicize(V, &ionian()).apply(V + seventh());
//! assert_eq!(v_of_v.to_string(), "D7");                         // V7/V
//!
//! let [p, l, r] = plr();
//! assert_eq!(l.apply(&(C + major())).unwrap(), E + minor());
//! assert_eq!((l * p).apply(&(C + major())).unwrap(), Ab + major());
//! assert_eq!(inv(C, G).apply(&(G + dominant7())).to_string(), "Dø7/Fm6");
//! ```

#![forbid(unsafe_code)]

pub mod chord;
pub mod error;
pub mod geometry;
pub mod lattice;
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

pub use error::Error;
pub use system::System;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
