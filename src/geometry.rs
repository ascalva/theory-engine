//! Geometric views: voice-leading distance under a tuning, the Fourier view of a finite class
//! group, and maximally even sets. Lattice coordinates are `coords()` on every pitch object.

use crate::chord::Chord;
use crate::error::Error;
use crate::pitch::PitchClass;
use crate::system::System;
use crate::systems::Equal;
use crate::tuning::Tune;

/// A voice leading between two chords: each move is (from, to, signed cents).
#[derive(Clone, Debug, PartialEq)]
pub struct VoiceLeading<S: System> {
    /// Total motion in cents.
    pub total: f64,
    /// The moves, one per voice.
    pub moves: Vec<(PitchClass<S>, PitchClass<S>, f64)>,
}

/// The smallest total motion from one chord to another under a tuning, octave-free. When the sizes
/// differ, some notes of the smaller chord are shared by several voices (doubling or splitting).
pub fn voice_leading<S: System, T: Tune<S>>(
    from: &Chord<S>,
    to: &Chord<S>,
    tuning: &T,
) -> Result<VoiceLeading<S>, Error> {
    let a: Vec<PitchClass<S>> = from.notes();
    let b: Vec<PitchClass<S>> = to.notes();
    if a.is_empty() || b.is_empty() {
        return Err(Error::InvalidMap(
            "voice leading needs two nonempty chords".into(),
        ));
    }
    let period = tuning.period_cents();
    let step = |x: &PitchClass<S>, y: &PitchClass<S>| {
        let d = tuning.class_cents(y) - tuning.class_cents(x);
        if period > 0.0 {
            let d = d.rem_euclid(period);
            if d > period / 2.0 { d - period } else { d }
        } else {
            d
        }
    };
    // Each voice is a pair; the larger chord's notes each get one partner in the smaller chord,
    // and every note of the smaller chord is used.
    let (big, small, big_is_from) = if a.len() >= b.len() {
        (&a, &b, true)
    } else {
        (&b, &a, false)
    };
    let combos = (small.len() as f64).powi(big.len() as i32);
    if combos > 5.0e6 {
        return Err(Error::TooLarge(format!("{} × {} notes", a.len(), b.len())));
    }
    let mut best: Option<VoiceLeading<S>> = None;
    let mut choice = vec![0usize; big.len()];
    loop {
        let mut used = vec![false; small.len()];
        choice.iter().for_each(|&k| used[k] = true);
        if used.iter().all(|&u| u) {
            let moves: Vec<_> = big
                .iter()
                .zip(&choice)
                .map(|(x, &k)| {
                    let (f, t) = if big_is_from {
                        (*x, small[k])
                    } else {
                        (small[k], *x)
                    };
                    (f, t, step(&f, &t))
                })
                .collect();
            let total = moves.iter().map(|m| m.2.abs()).sum();
            if best.as_ref().is_none_or(|bv| total < bv.total - 1e-9) {
                best = Some(VoiceLeading { total, moves });
            }
        }
        // next combination (odometer)
        let mut k = 0;
        loop {
            if k == choice.len() {
                return Ok(best.expect("at least one covering assignment"));
            }
            choice[k] += 1;
            if choice[k] < small.len() {
                break;
            }
            choice[k] = 0;
            k += 1;
        }
    }
}

/// The DFT of a chord's indicator in Equal<N>: (magnitude, phase in radians) for k = 0..=N/2.
/// Magnitudes do not change under transposition or inversion.
pub fn fourier<const N: i64>(c: &Chord<Equal<N>>) -> Vec<(f64, f64)> {
    (0..=N / 2)
        .map(|k| {
            let (mut re, mut im) = (0.0, 0.0);
            for p in c {
                let x = -2.0 * std::f64::consts::PI * (k * p.vector().get(0)) as f64 / N as f64;
                re += x.cos();
                im += x.sin();
            }
            ((re * re + im * im).sqrt(), im.atan2(re))
        })
        .collect()
}

/// The Clough–Douthett maximally even set of k classes in Equal<N> with mode index r:
/// { floor((N·j + r) / k) : j in 0..k }. With N = 12 and k = 7, r = 0..=6 runs from Locrian to
/// Lydian on 0. With N as a time grid it gives Euclidean rhythms.
pub fn maximally_even<const N: i64>(k: i64, r: i64) -> Chord<Equal<N>> {
    assert!(k > 0, "k must be positive");
    (0..k)
        .map(|j| PitchClass::new(&[(N * j + r).div_euclid(k)]))
        .collect()
}
