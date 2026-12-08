//! Symmetry: the transpositions and reflections that fix a chord, and normal forms. Candidates come
//! from the chord itself, so this works in any system, finite or not.

use crate::chord::PitchClassSet;
use crate::pitch::{IntervalClass, PitchClass};
use crate::system::System;
use crate::transform::{AffineMap, Apply, reflection, transposition};

/// The transpositions that map the chord onto itself, the zero interval included.
pub fn transpositions_fixing<S: System>(c: &PitchClassSet<S>) -> Vec<IntervalClass<S>> {
    let Some(&p0) = c.iter().next() else {
        return vec![IntervalClass::zero()];
    };
    c.iter()
        .map(|&q| q - p0)
        .filter(|&t| &(c + t) == c)
        .collect()
}

/// The reflections (set-theory inversions) that map the chord onto itself. Each one sends the
/// first note to some note of the chord.
pub fn reflections_fixing<S: System>(c: &PitchClassSet<S>) -> Vec<AffineMap<S>> {
    let Some(&p0) = c.iter().next() else {
        return vec![];
    };
    let mut out: Vec<AffineMap<S>> = Vec::new();
    for &q in c {
        let f = reflection(p0, q);
        if &f.apply(c) == c && !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Every transposition and reflection that fixes the chord.
pub fn stabilizer<S: System>(c: &PitchClassSet<S>) -> Vec<AffineMap<S>> {
    let mut out: Vec<AffineMap<S>> = transpositions_fixing(c)
        .into_iter()
        .map(transposition)
        .collect();
    out.extend(reflections_fixing(c));
    out
}

/// True when some nonzero transposition fixes the chord (a mode of limited transposition).
pub fn is_transpositionally_symmetric<S: System>(c: &PitchClassSet<S>) -> bool {
    transpositions_fixing(c).len() > 1
}

/// Which maps count as equivalences for a normal form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Equivalence {
    /// Transpositions only.
    Transposition,
    /// Transpositions and reflections (set-class equivalence).
    TranspositionAndReflection,
}

/// A canonical member of the chord's class under the given equivalence: of the copies that put one
/// of their notes on the origin, the least in coordinate order.
pub fn normal_form<S: System>(c: &PitchClassSet<S>, equivalence: Equivalence) -> PitchClassSet<S> {
    let origin = PitchClass::<S>::origin();
    let mut candidates: Vec<PitchClassSet<S>> = c.iter().map(|&q| c + (origin - q)).collect();
    if equivalence == Equivalence::TranspositionAndReflection {
        let mirrored = reflection(origin, origin).apply(c);
        candidates.extend(mirrored.iter().map(|&q| &mirrored + (origin - q)));
    }
    candidates.into_iter().min().unwrap_or_else(|| c.clone())
}
