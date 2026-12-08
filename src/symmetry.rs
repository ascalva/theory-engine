//! Symmetry: the translations and inversions that fix a chord, and normal forms. Candidates come
//! from the chord itself, so this works in any system, finite or not.

use crate::chord::Chord;
use crate::pitch::{IntervalClass, PitchClass};
use crate::system::System;
use crate::transform::{Affine, Apply, inv, transpose};

/// The transpositions that map the chord onto itself, the zero interval included.
pub fn translations_fixing<S: System>(c: &Chord<S>) -> Vec<IntervalClass<S>> {
    let Some(&p0) = c.iter().next() else {
        return vec![IntervalClass::zero()];
    };
    c.iter()
        .map(|&q| q - p0)
        .filter(|&t| &(c + t) == c)
        .collect()
}

/// The inversions that map the chord onto itself. Each one sends the first note to some note.
pub fn inversions_fixing<S: System>(c: &Chord<S>) -> Vec<Affine<S>> {
    let Some(&p0) = c.iter().next() else {
        return vec![];
    };
    let mut out: Vec<Affine<S>> = Vec::new();
    for &q in c {
        let f = inv(p0, q);
        if &f.apply(c) == c && !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Every translation and inversion that fixes the chord.
pub fn stabilizer<S: System>(c: &Chord<S>) -> Vec<Affine<S>> {
    let mut out: Vec<Affine<S>> = translations_fixing(c).into_iter().map(transpose).collect();
    out.extend(inversions_fixing(c));
    out
}

/// True when some nonzero transposition fixes the chord (a mode of limited transposition).
pub fn is_transpositionally_symmetric<S: System>(c: &Chord<S>) -> bool {
    translations_fixing(c).len() > 1
}

/// A canonical member of the chord's class under transposition (and inversion, if asked): of the
/// copies that put one of their notes on the origin, the least in coordinate order.
pub fn normal_form<S: System>(c: &Chord<S>, with_inversions: bool) -> Chord<S> {
    let origin = PitchClass::<S>::origin();
    let mut candidates: Vec<Chord<S>> = c.iter().map(|&q| c + (origin - q)).collect();
    if with_inversions {
        let mirrored = inv(origin, origin).apply(c);
        candidates.extend(mirrored.iter().map(|&q| &mirrored + (origin - q)));
    }
    candidates.into_iter().min().unwrap_or_else(|| c.clone())
}
