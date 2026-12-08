//! Placing a requested chord in a key. When the chord does not fit, the engine looks for the
//! smallest change of context that lets it exist: borrowing from a parallel mode, tonicizing a
//! degree (an applied chord), or modulating. Every candidate comes back with a cost, cheapest
//! first; the caller chooses. The candidates and costs are data (a policy), not rules in code.

use crate::chord::{Chord, ChordShape};
use crate::pitch::{IntervalClass, PitchClass};
use crate::scale::{Mode, Scale, ScaleDegree, ScaleStepShape};
use crate::system::System;

/// What kind of chord is asked for.
#[derive(Clone, Debug)]
pub enum ChordRequest<S: System> {
    /// The chord the context builds on the root's degree with these scale steps (a triad of every
    /// other degree, a seventh chord): its quality comes from the context.
    OnDegree(ScaleStepShape),
    /// This exact shape on the root, whatever the context.
    WithShape(ChordShape<S>),
}

/// How the context changed to let the chord exist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextChange {
    /// The key itself.
    None,
    /// A parallel mode (same tonic, other notes): borrowing.
    Borrowed,
    /// A scale built on this degree of the key: an applied chord.
    Tonicized(ScaleDegree),
    /// A transposed key: modulation.
    Modulated,
}

/// Which contexts to try, and what each costs. Lower costs mean closer to the key.
#[derive(Clone, Debug)]
pub struct ContextPolicy<S: System> {
    /// Modes to borrow from (same tonic), each with its cost.
    pub parallel_modes: Vec<(Mode<S>, f64)>,
    /// Modes for tonicized degrees, each with its cost.
    pub tonicizations: Vec<(Mode<S>, f64)>,
    /// The degree the chord must sit on in a tonicized scale (the dominant, for applied
    /// dominants).
    pub tonicization_function: ScaleDegree,
    /// Transpositions of the key to modulate to, each with its cost.
    pub modulations: Vec<(IntervalClass<S>, f64)>,
    /// Cost per chord note outside the key, when the key itself is used.
    pub note_outside_key: f64,
    /// Cost per note of a candidate context that is not in the key.
    pub note_changed: f64,
}

/// A chord placed in a context.
#[derive(Clone, Debug)]
pub struct Placement<S: System> {
    /// The chord.
    pub chord: Chord<S>,
    /// The context it was read in.
    pub context: Scale<S>,
    /// How that context relates to the key.
    pub change: ContextChange,
    /// The root's degree in the context, when the root is in it.
    pub root_degree: Option<ScaleDegree>,
    /// The cost of the placement; lower is closer to the key.
    pub cost: f64,
}

/// Every placement of the requested chord on any of `roots` (for example, the spellings of one
/// key on a keyboard), cheapest first. The key itself always comes first among equals.
pub fn place_chord<S: System>(
    key: &Scale<S>,
    roots: &[PitchClass<S>],
    request: &ChordRequest<S>,
    policy: &ContextPolicy<S>,
) -> Vec<Placement<S>> {
    let key_notes = key.collection();
    let mut contexts: Vec<(Scale<S>, ContextChange, f64)> =
        vec![(key.clone(), ContextChange::None, 0.0)];
    for (mode, cost) in &policy.parallel_modes {
        contexts.push((key.parallel(mode), ContextChange::Borrowed, *cost));
    }
    for k in 0..key.len() as i64 {
        let degree = ScaleDegree::from_index(k);
        for (mode, cost) in &policy.tonicizations {
            contexts.push((
                key.tonicized_at(degree, mode),
                ContextChange::Tonicized(degree),
                *cost,
            ));
        }
    }
    for &(interval, cost) in &policy.modulations {
        contexts.push((key + interval, ContextChange::Modulated, cost));
    }

    let mut placements: Vec<Placement<S>> = Vec::new();
    for (context, change, base) in contexts {
        if change != ContextChange::None && context == *key {
            continue;
        }
        let context_notes = context.collection();
        let changed = (&context_notes - &key_notes).len() as f64;
        for &root in roots {
            let root_degree = context.degree_of(root);
            if let ContextChange::Tonicized(_) = change
                && root_degree != Some(policy.tonicization_function)
            {
                continue;
            }
            let chord = match request {
                ChordRequest::OnDegree(steps) => match root_degree {
                    Some(d) => context.chord_of(&(d + steps)),
                    None => continue,
                },
                ChordRequest::WithShape(shape) => root + shape,
            };
            let notes = chord.pitch_class_set();
            let cost = if change == ContextChange::None {
                policy.note_outside_key * (&notes - &key_notes).len() as f64
            } else {
                if !notes.is_subset(&context_notes) {
                    continue;
                }
                base + policy.note_changed * changed
            };
            placements.push(Placement {
                chord,
                context: context.clone(),
                change,
                root_degree,
                cost,
            });
        }
    }
    placements.sort_by(|a, b| {
        a.cost
            .partial_cmp(&b.cost)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    placements
}
