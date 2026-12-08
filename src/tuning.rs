//! Tunings map pitches to cents. They are separate from systems: one system can have many tunings.

use crate::lattice::{LatticeVector, MAX_RANK};
use crate::pitch::{Interval, Pitch, PitchClass};
use crate::system::{self, System};
use crate::systems::{EqualDivision, JustIntonation, NoteNames, just_intonation::PRIMES};
use std::collections::BTreeMap;
use std::marker::PhantomData;

/// A map from pitches to cents (the origin is at 0 cents).
pub trait Tuning<S: System> {
    /// The pitch in cents above the origin.
    fn pitch_cents(&self, p: &Pitch<S>) -> f64;
    /// The size of the period in cents.
    fn period_cents(&self) -> f64;
    /// Where a class sits on the circle of one period, in [0, period).
    fn class_cents(&self, pc: &PitchClass<S>) -> f64 {
        let c = self.pitch_cents(&pc.in_period(0));
        let p = self.period_cents();
        if p > 0.0 { c.rem_euclid(p) } else { c }
    }
}

/// A homomorphism to cents, given as cents per coordinate. Only linear tunings measure intervals.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LinearTuning<S: System> {
    cents: [f64; MAX_RANK],
    _s: PhantomData<S>,
}

impl<S: System> LinearTuning<S> {
    /// Cents per coordinate.
    pub fn from_cents_per_coordinate(per_axis: &[f64]) -> Self {
        assert_eq!(
            per_axis.len(),
            S::RANK,
            "{} has {} coordinates",
            S::NAME,
            S::RANK
        );
        let mut cents = [0.0; MAX_RANK];
        cents[..per_axis.len()].copy_from_slice(per_axis);
        LinearTuning {
            cents,
            _s: PhantomData,
        }
    }

    /// The size of an interval in cents.
    pub fn interval_cents(&self, i: &Interval<S>) -> f64 {
        i.vector().weighted_sum(&self.cents)
    }
}

impl<S: System> Tuning<S> for LinearTuning<S> {
    fn pitch_cents(&self, p: &Pitch<S>) -> f64 {
        p.vector().weighted_sum(&self.cents)
    }
    fn period_cents(&self) -> f64 {
        system::period::<S>().weighted_sum(&self.cents)
    }
}

impl LinearTuning<NoteNames> {
    /// A meantone tuning of note names with the given fifth (700 is 12-TET, 696.58 quarter-comma).
    pub fn meantone_with_fifth(fifth: f64) -> Self {
        LinearTuning::from_cents_per_coordinate(&[fifth, 1200.0])
    }
    /// Twelve-tone equal temperament.
    pub fn twelve_tone_equal_temperament() -> Self {
        LinearTuning::meantone_with_fifth(700.0)
    }
    /// Pythagorean tuning: pure fifths.
    pub fn pythagorean() -> Self {
        LinearTuning::meantone_with_fifth(1200.0 * 1.5f64.log2())
    }
}

impl<const R: usize> LinearTuning<JustIntonation<R>> {
    /// Just tuning: each prime at its true size.
    pub fn just_intonation() -> Self {
        let per: Vec<f64> = PRIMES[..R]
            .iter()
            .map(|&p| 1200.0 * (p as f64).log2())
            .collect();
        LinearTuning::from_cents_per_coordinate(&per)
    }
}

impl<const N: i64> LinearTuning<EqualDivision<N>> {
    /// N equal steps of a period of the given size in cents.
    pub fn equal_division_of(period_cents: f64) -> Self {
        LinearTuning::from_cents_per_coordinate(&[period_cents / N as f64])
    }
    /// N equal steps of the octave.
    pub fn equal_division_of_octave() -> Self {
        LinearTuning::equal_division_of(1200.0)
    }
}

/// Cents per pitch class within one period, with a linear tuning for any class not listed. Tables
/// cover well temperaments and imported scales. They measure pitches, not intervals: the size of
/// an interval depends on where it is played.
#[derive(Clone, PartialEq, Debug)]
pub struct TableTuning<S: System> {
    classes: BTreeMap<LatticeVector, f64>,
    fallback: LinearTuning<S>,
}

impl<S: System> TableTuning<S> {
    /// A table that starts as the fallback tuning.
    pub fn based_on(fallback: LinearTuning<S>) -> Self {
        TableTuning {
            classes: BTreeMap::new(),
            fallback,
        }
    }
    /// Set one class, in cents within the first period.
    pub fn with_class_at(mut self, pc: PitchClass<S>, cents: f64) -> Self {
        self.classes.insert(pc.vector(), cents);
        self
    }
}

impl<S: System> Tuning<S> for TableTuning<S> {
    fn pitch_cents(&self, p: &Pitch<S>) -> f64 {
        match self.classes.get(&p.pitch_class().vector()) {
            Some(&c) => {
                let lifted = Pitch::<S>::raw(system::lift_into_first_period::<S>(p.vector()));
                c + (p.vector() - lifted.vector()).weighted_sum(&self.fallback.cents)
            }
            None => self.fallback.pitch_cents(p),
        }
    }
    fn period_cents(&self) -> f64 {
        self.fallback.period_cents()
    }
}
