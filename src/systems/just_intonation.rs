//! Just intonation over the first R primes. Coordinates are prime exponents (a monzo); the period
//! is the prime 2. Intervals print as ratios; classes print reduced into [1, 2).

use crate::lattice::{LatticeVector, MAX_RANK};
use crate::system::System;
use std::fmt;

/// The primes available to [`JustIntonation`].
pub const PRIMES: [u64; MAX_RANK] = [2, 3, 5, 7, 11, 13, 17, 19];

/// Just intonation over the first R primes: `JustIntonation<3>` is 5-limit, `JustIntonation<4>` is 7-limit.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default)]
pub struct JustIntonation<const R: usize>;

/// Numerator and denominator of a monzo, if they fit.
pub fn ratio<const R: usize>(v: &LatticeVector) -> Option<(u128, u128)> {
    let (mut n, mut d) = (1u128, 1u128);
    for (k, &p) in PRIMES.iter().enumerate().take(R) {
        let e = v.0[k];
        let f = (p as u128).checked_pow(e.unsigned_abs() as u32)?;
        if e >= 0 {
            n = n.checked_mul(f)?;
        } else {
            d = d.checked_mul(f)?;
        }
    }
    Some((n, d))
}

fn write_ratio<const R: usize>(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match ratio::<R>(v) {
        Some((n, 1)) => write!(f, "{n}"),
        Some((n, d)) => write!(f, "{n}/{d}"),
        None => {
            write!(f, "[")?;
            for (k, x) in v.0.iter().take(R).enumerate() {
                write!(f, "{}{x}", if k > 0 { " " } else { "" })?;
            }
            write!(f, "⟩")
        }
    }
}

fn factor<const R: usize>(mut x: u128, sign: i64, v: &mut LatticeVector) -> Option<()> {
    if x == 0 {
        return None;
    }
    for (k, &p) in PRIMES.iter().enumerate().take(R) {
        while x.is_multiple_of(p as u128) {
            x /= p as u128;
            v.0[k] += sign;
        }
    }
    (x == 1).then_some(())
}

fn parse_ratio<const R: usize>(s: &str) -> Option<LatticeVector> {
    let s = s.trim();
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    let mut v = LatticeVector::ZERO;
    factor::<R>(n.trim().parse().ok()?, 1, &mut v)?;
    factor::<R>(d.trim().parse().ok()?, -1, &mut v)?;
    Some(v)
}

impl<const R: usize> System for JustIntonation<R> {
    const RANK: usize = {
        assert!(
            R >= 1 && R <= MAX_RANK,
            "JustIntonation<R> needs 1 <= R <= MAX_RANK"
        );
        R
    };
    const PERIOD_AXIS: usize = 0;
    const PERIOD_STEPS: i64 = 1;
    const NAME: &'static str = "ji";

    fn size(v: &LatticeVector) -> f64 {
        (0..R)
            .map(|k| v.0[k] as f64 * 1200.0 * (PRIMES[k] as f64).log2())
            .sum()
    }

    fn write_interval(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_ratio::<R>(v, f)
    }
    fn write_interval_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_ratio::<R>(&crate::system::lift_into_first_period::<Self>(*v), f)
    }
    fn write_pitch(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_ratio::<R>(v, f)
    }
    fn write_pitch_class(v: &LatticeVector, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_ratio::<R>(&crate::system::lift_into_first_period::<Self>(*v), f)
    }

    fn parse_interval(s: &str) -> Option<LatticeVector> {
        parse_ratio::<R>(s)
    }
    fn parse_pitch(s: &str) -> Option<LatticeVector> {
        parse_ratio::<R>(s)
    }
}
