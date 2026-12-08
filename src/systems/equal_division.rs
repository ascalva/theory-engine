//! N equal steps per period. The system says nothing about which interval the period is; a tuning
//! decides that, so EqualDivision<12> with a 1200-cent period is 12-TET and EqualDivision<13> with a 1901.96-cent
//! period is Bohlen–Pierce.

use crate::lattice::LatticeVector;
use crate::system::System;
use std::fmt;

/// N equal steps per period. Coordinates are (steps); the origin is step 0.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct EqualDivision<const N: i64>;

fn parse_int(s: &str) -> Option<i64> {
    let s = s.trim();
    s.strip_prefix('+').unwrap_or(s).parse().ok()
}

impl<const N: i64> System for EqualDivision<N> {
    const RANK: usize = 1;
    const PERIOD_AXIS: usize = 0;
    const PERIOD_STEPS: i64 = {
        assert!(N > 0, "EqualDivision<N> needs N > 0");
        N
    };
    const NAME: &'static str = "equal";

    fn size(v: &LatticeVector) -> f64 {
        v.0[0] as f64
    }

    fn write_interval(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:+}", v.0[0])
    }
    fn write_interval_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", v.0[0])
    }
    fn write_pitch(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", v.0[0].rem_euclid(N), v.0[0].div_euclid(N))
    }
    fn write_pitch_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", v.0[0])
    }

    fn parse_interval(s: &str) -> Option<LatticeVector> {
        parse_int(s).map(|n| LatticeVector::from_coordinates(&[n]))
    }
    fn parse_pitch(s: &str) -> Option<LatticeVector> {
        let (class, period) = s.trim().split_once('@')?;
        Some(LatticeVector::from_coordinates(&[
            parse_int(class)? + N * parse_int(period)?
        ]))
    }
    fn parse_pitch_class(s: &str) -> Option<LatticeVector> {
        parse_int(s).map(|n| LatticeVector::from_coordinates(&[n]))
    }
}
