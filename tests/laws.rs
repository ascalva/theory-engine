//! Randomized checks of the algebraic laws in DESIGN.md, run on several systems.

mod common;

use common::Rng;
use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{
    chords::*, intervals::*, modes::*, notes::*, step_shapes::*,
};

const CASES: usize = 2000;

fn names_interval(r: &mut Rng) -> Interval<NoteNames> {
    Interval::from_coordinates(&[r.int(-15, 15), r.int(-3, 3)])
}
fn names_pitch(r: &mut Rng) -> Pitch<NoteNames> {
    Pitch::from_coordinates(&[r.int(-15, 15), r.int(-2, 8)])
}
fn names_pc(r: &mut Rng) -> PitchClass<NoteNames> {
    PitchClass::from_coordinates(&[r.int(-10, 10)])
}
fn edo12_interval(r: &mut Rng) -> Interval<EqualDivision<12>> {
    Interval::from_coordinates(&[r.int(-40, 40)])
}
fn edo12_pitch(r: &mut Rng) -> Pitch<EqualDivision<12>> {
    Pitch::from_coordinates(&[r.int(-10, 120)])
}
fn edo31_interval(r: &mut Rng) -> Interval<EqualDivision<31>> {
    Interval::from_coordinates(&[r.int(-80, 80)])
}
fn edo31_pitch(r: &mut Rng) -> Pitch<EqualDivision<31>> {
    Pitch::from_coordinates(&[r.int(-20, 200)])
}
fn ji_interval(r: &mut Rng) -> Interval<JustIntonation<3>> {
    Interval::from_coordinates(&[r.int(-6, 6), r.int(-4, 4), r.int(-3, 3)])
}
fn ji_pitch(r: &mut Rng) -> Pitch<JustIntonation<3>> {
    Pitch::from_coordinates(&[r.int(-3, 6), r.int(-4, 4), r.int(-3, 3)])
}

fn torsor<S: System>(seed: u64, iv: fn(&mut Rng) -> Interval<S>, pt: fn(&mut Rng) -> Pitch<S>) {
    let mut r = Rng::new(seed);
    for _ in 0..CASES {
        let (p, q) = (pt(&mut r), pt(&mut r));
        let (i, j, k) = (iv(&mut r), iv(&mut r), iv(&mut r));
        let n = r.int(-5, 5);
        assert_eq!((p + i) - p, i);
        assert_eq!(p + (q - p), q);
        assert_eq!((i + j) + k, i + (j + k));
        assert_eq!(i + j, j + i);
        assert_eq!(i + (-i), Interval::zero());
        assert_eq!(n * (i + j), n * i + n * j);
        // Forgetting the period commutes with the operations.
        assert_eq!((p + i).pitch_class(), p.pitch_class() + i.interval_class());
        assert_eq!((q - p).interval_class(), q.pitch_class() - p.pitch_class());
        assert_eq!(
            (i + j).interval_class(),
            i.interval_class() + j.interval_class()
        );
        // Lifting chooses a member of the class, in the first period.
        let c = i.interval_class();
        assert_eq!(c.in_first_period().interval_class(), c);
        assert_eq!(c.in_first_period().whole_periods(), 0);
        let m = r.int(-3, 9);
        assert_eq!(p.pitch_class().in_period(m).pitch_class(), p.pitch_class());
        assert_eq!(p.pitch_class().in_period(m).period_number(), m);
    }
}

#[test]
fn torsor_laws_note_names() {
    torsor(1, names_interval, names_pitch);
}
#[test]
fn torsor_laws_equal_12() {
    torsor(2, edo12_interval, edo12_pitch);
}
#[test]
fn torsor_laws_equal_31() {
    torsor(3, edo31_interval, edo31_pitch);
}
#[test]
fn torsor_laws_just_5_limit() {
    torsor(4, ji_interval, ji_pitch);
}

fn temper_laws<A: System, B: System>(
    seed: u64,
    t: Temperament<A, B>,
    iv: fn(&mut Rng) -> Interval<A>,
    pt: fn(&mut Rng) -> Pitch<A>,
) {
    let mut r = Rng::new(seed);
    for _ in 0..CASES {
        let (p, i, j) = (pt(&mut r), iv(&mut r), iv(&mut r));
        assert_eq!(t.apply(i + j), t.apply(i) + t.apply(j));
        assert_eq!(t.apply(p + i), t.apply(p) + t.apply(i));
        assert_eq!(t.apply(p.pitch_class()), t.apply(p).pitch_class());
        assert_eq!(t.apply(i.interval_class()), t.apply(i).interval_class());
    }
    for k in t.kernel() {
        assert_eq!(t.apply(k), Interval::zero());
    }
}

#[test]
fn tempering_is_a_homomorphism() {
    temper_laws(
        5,
        Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7),
        names_interval,
        names_pitch,
    );
    temper_laws(
        6,
        Temperament::<NoteNames, EqualDivision<31>>::with_fifth_steps(18),
        names_interval,
        names_pitch,
    );
    temper_laws(
        7,
        Temperament::<JustIntonation<3>, NoteNames>::meantone(),
        ji_interval,
        ji_pitch,
    );
    temper_laws(
        8,
        Temperament::<JustIntonation<3>, EqualDivision<12>>::nearest_steps_per_prime(),
        ji_interval,
        ji_pitch,
    );
}

#[test]
fn tempering_composes() {
    let f = Temperament::<JustIntonation<3>, NoteNames>::meantone();
    let g = Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7);
    let gf = g * f;
    let mut r = Rng::new(9);
    for _ in 0..CASES {
        let i = ji_interval(&mut r);
        assert_eq!(gf.apply(i), g.apply(f.apply(i)));
    }
    assert_eq!(
        gf,
        Temperament::<JustIntonation<3>, EqualDivision<12>>::nearest_steps_per_prime()
    );
}

fn vocab_modes() -> Vec<Mode<NoteNames>> {
    vec![
        ionian(),
        dorian(),
        phrygian(),
        lydian(),
        mixolydian(),
        aeolian(),
        locrian(),
        harmonic_minor(),
        melodic_minor(),
        major_pentatonic(),
    ]
}
fn random_scale(r: &mut Rng, modes: &[Mode<NoteNames>]) -> Scale<NoteNames> {
    names_pc(r) + r.pick(modes)
}
fn random_numeral(r: &mut Rng) -> RomanNumeral {
    let shapes = [triad(), seventh_chord(), ninth_chord(), quartal_triad()];
    ScaleDegree::from_index(r.int(-7, 14)) + r.pick(&shapes)
}

#[test]
fn realization_commutes_with_transposition() {
    let modes = vocab_modes();
    let mut r = Rng::new(10);
    for _ in 0..CASES {
        let (s, n, i) = (
            random_scale(&mut r, &modes),
            random_numeral(&mut r),
            names_interval(&mut r),
        );
        assert_eq!((&s + i).apply(&n), transposition(i).apply(&s.apply(&n)));
        assert_eq!(s.apply(&n + s.len() as i64), s.apply(&n));
    }
}

#[test]
fn rotation_keeps_the_collection() {
    let modes = vocab_modes();
    let mut r = Rng::new(11);
    for _ in 0..CASES {
        let s = random_scale(&mut r, &modes);
        let d = ScaleDegree::from_index(r.int(-10, 10));
        let t = s.rotated_to(d);
        assert_eq!(t.collection(), s.collection());
        assert_eq!(t.tonic(), s.apply(d));
        assert_eq!(t.rotated_to(ScaleDegree::from_index(-d.index())), s);
        let k = r.int(-10, 10);
        assert_eq!(t.apply(ScaleDegree::from_index(k)), s.apply(d + k));
        let m = modulation_between(&s, &t);
        assert!(m.left.is_empty() && m.entered.is_empty());
        assert!(scales_on_collection(&s.collection()).contains(&s));
        assert!(
            s.rotations()
                .iter()
                .all(|x| x.collection() == s.collection())
        );
    }
}

#[test]
fn modulation_reports_add_up() {
    let modes = vocab_modes();
    let mut r = Rng::new(12);
    for _ in 0..CASES {
        let (s, t) = (random_scale(&mut r, &modes), random_scale(&mut r, &modes));
        let m = modulation_between(&s, &t);
        assert_eq!(&m.kept | &m.left, s.collection());
        assert_eq!(&m.kept | &m.entered, t.collection());
        assert!((&m.kept & &m.left).is_empty() && (&m.kept & &m.entered).is_empty());
        assert_eq!(m.tonic_motion, t.tonic() - s.tonic());
        let i = names_interval(&mut r);
        let mi = modulation_between(&(&s + i), &(&t + i));
        assert_eq!(
            (mi.kept, mi.left, mi.entered, mi.tonic_motion),
            (&m.kept + i, &m.left + i, &m.entered + i, m.tonic_motion)
        );
        for (a, b, c) in pivot_chords(&s, &t, &[triad(), seventh_chord()]) {
            assert_eq!(s.apply(&a), c);
            assert_eq!(t.apply(&b), c);
        }
    }
}

#[test]
fn affine_maps_form_a_group_action() {
    let mut r = Rng::new(13);
    for _ in 0..CASES {
        let (a, b, c, x) = (
            names_pc(&mut r),
            names_pc(&mut r),
            names_pc(&mut r),
            names_pc(&mut r),
        );
        let (i, j) = (names_interval(&mut r), names_interval(&mut r));
        let (f, g, h) = (
            reflection(a, b),
            transposition(i),
            reflection(c, a) * transposition(j),
        );
        assert_eq!((f * g).apply(x), f.apply(g.apply(x)));
        assert_eq!(((f * g) * h).apply(x), (f * (g * h)).apply(x));
        assert_eq!(f * f, AffineMap::identity());
        assert_eq!((f.apply(a), f.apply(b)), (b, a));
        assert_eq!(transposition(i) * reflection(a, b), reflection(a + i, b));
    }
}

fn plr_laws<S: System>(genus: &ChordShape<S>, roots: &[PitchClass<S>], maps: &[AffineMap<S>]) {
    let NeoRiemannianMoves {
        parallel: p,
        leading_tone_exchange: l,
        relative: r,
    } = neo_riemannian(genus, &genus.mirrored());
    let triads: Vec<PitchClassSet<S>> = roots
        .iter()
        .flat_map(|&x| {
            let up = (x + genus).pitch_class_set();
            let down = reflection(x, x).apply(&up);
            [up, down]
        })
        .collect();
    for c in &triads {
        for m in [&p, &l, &r] {
            let once = m.apply(c).unwrap();
            assert_eq!(m.apply(&once).unwrap(), *c, "{m} is an involution on {c}");
            for f in maps {
                assert_eq!(
                    m.apply(&f.apply(c)).unwrap(),
                    f.apply(&once),
                    "{m} commutes with {f} on {c}"
                );
            }
        }
    }
}

#[test]
fn plr_commute_with_transposition_and_inversion_in_every_system() {
    // Note names: one definition of P, L and R, spelled triads across the line of fifths.
    let roots: Vec<_> = (-10..=10)
        .map(|f| PitchClass::<NoteNames>::from_coordinates(&[f]))
        .collect();
    let maps = [
        transposition(MAJOR_THIRD),
        transposition(PERFECT_FIFTH),
        transposition(MINOR_SEVENTH),
        reflection(C, G),
        reflection(D, A),
        reflection(E, A_FLAT),
    ];
    plr_laws(&major_triad(), &roots, &maps);

    // 12-TET: all 24 triads against all 24 transpositions and inversions.
    let tri = ChordShape::<EqualDivision<12>>::from_intervals(
        [0, 4, 7].map(|k| Interval::from_coordinates(&[k])),
    );
    let roots: Vec<_> = (0..12)
        .map(|k| PitchClass::<EqualDivision<12>>::from_coordinates(&[k]))
        .collect();
    let maps: Vec<_> = (0..12)
        .flat_map(|k| {
            [
                transposition(Interval::<EqualDivision<12>>::from_coordinates(&[k])),
                reflection(roots[0], roots[k as usize]),
            ]
        })
        .collect();
    plr_laws(&tri, &roots, &maps);

    // 5-limit just intonation: the Tonnetz itself.
    let ji = |s: &str| s.parse::<Interval<JustIntonation<3>>>().unwrap();
    let tri = ChordShape::from_intervals([ji("1"), ji("5/4"), ji("3/2")]);
    let roots: Vec<_> = (-3..=3)
        .flat_map(|b| {
            (-2..=2).map(move |c| PitchClass::<JustIntonation<3>>::from_coordinates(&[0, b, c]))
        })
        .collect();
    let o = PitchClass::<JustIntonation<3>>::origin();
    let maps = [
        transposition(ji("3/2")),
        transposition(ji("5/4")),
        reflection(o, o + ji("3/2")),
        reflection(o + ji("5/4"), o),
    ];
    plr_laws(&tri, &roots, &maps);
}

#[test]
fn stabilizers_are_complete_and_normal_forms_invariant() {
    let mut r = Rng::new(14);
    let all: Vec<AffineMap<EqualDivision<12>>> = (0..12)
        .flat_map(|k| {
            [
                transposition(Interval::<EqualDivision<12>>::from_coordinates(&[k])),
                reflection(PitchClass::origin(), PitchClass::from_coordinates(&[k])),
            ]
        })
        .collect();
    for _ in 0..CASES {
        let size = r.int(1, 8);
        let c: PitchClassSet<EqualDivision<12>> = (0..size)
            .map(|_| PitchClass::from_coordinates(&[r.int(0, 11)]))
            .collect();
        let mut fixing: Vec<_> = all.iter().filter(|f| f.apply(&c) == c).copied().collect();
        let mut stab = stabilizer(&c);
        let key = |f: &AffineMap<EqualDivision<12>>| format!("{f:?}");
        fixing.sort_by_key(key);
        stab.sort_by_key(key);
        assert_eq!(stab, fixing, "stabilizer of {c}");
        let f = *r.pick(&all);
        assert_eq!(
            normal_form(&f.apply(&c), Equivalence::TranspositionAndReflection),
            normal_form(&c, Equivalence::TranspositionAndReflection)
        );
        let t = transposition(Interval::<EqualDivision<12>>::from_coordinates(&[
            r.int(0, 11)
        ]));
        assert_eq!(
            normal_form(&t.apply(&c), Equivalence::Transposition),
            normal_form(&c, Equivalence::Transposition)
        );
    }
}

#[test]
fn voice_leading_and_fourier_are_isometric() {
    let tet = LinearTuning::<NoteNames>::twelve_tone_equal_temperament();
    let mut r = Rng::new(15);
    let chord = |r: &mut Rng| -> PitchClassSet<NoteNames> {
        (0..r.int(2, 4)).map(|_| names_pc(r)).collect()
    };
    for _ in 0..300 {
        let (a, b) = (chord(&mut r), chord(&mut r));
        let f = if r.int(0, 1) == 0 {
            transposition(names_interval(&mut r))
        } else {
            reflection(names_pc(&mut r), names_pc(&mut r))
        };
        let d1 = minimal_voice_leading(&a, &b, &tet).unwrap().total;
        let d2 = minimal_voice_leading(&f.apply(&a), &f.apply(&b), &tet)
            .unwrap()
            .total;
        assert!((d1 - d2).abs() < 1e-6, "{a} → {b}: {d1} vs {d2} under {f}");
    }
    for _ in 0..CASES {
        let c: PitchClassSet<EqualDivision<12>> = (0..r.int(1, 7))
            .map(|_| PitchClass::from_coordinates(&[r.int(0, 11)]))
            .collect();
        let f = reflection(
            PitchClass::from_coordinates(&[r.int(0, 11)]),
            PitchClass::from_coordinates(&[r.int(0, 11)]),
        );
        let (x, y) = (fourier_coefficients(&c), fourier_coefficients(&f.apply(&c)));
        assert!(
            x.iter()
                .zip(&y)
                .all(|(u, v)| (u.magnitude - v.magnitude).abs() < 1e-9)
        );
    }
}

#[test]
fn notation_round_trips() {
    for f in -20..=20 {
        for o in -4..=4 {
            let i = Interval::<NoteNames>::from_coordinates(&[f, o]);
            assert_eq!(
                i.to_string().parse::<Interval<NoteNames>>().unwrap(),
                i,
                "{i}"
            );
            let p = Pitch::<NoteNames>::from_coordinates(&[f, o + 4]);
            assert_eq!(p.to_string().parse::<Pitch<NoteNames>>().unwrap(), p, "{p}");
        }
        let c = PitchClass::<NoteNames>::from_coordinates(&[f]);
        assert_eq!(
            c.to_string().parse::<PitchClass<NoteNames>>().unwrap(),
            c,
            "{c}"
        );
        let ic = IntervalClass::<NoteNames>::from_coordinates(&[f]);
        assert_eq!(
            ic.to_string().parse::<IntervalClass<NoteNames>>().unwrap(),
            ic,
            "{ic}"
        );
    }
    let mut r = Rng::new(16);
    for _ in 0..CASES {
        let i = ji_interval(&mut r);
        assert_eq!(
            i.to_string()
                .parse::<Interval<JustIntonation<3>>>()
                .unwrap(),
            i,
            "{i}"
        );
        assert_eq!(
            i.interval_class()
                .to_string()
                .parse::<IntervalClass<JustIntonation<3>>>()
                .unwrap(),
            i.interval_class()
        );
        let p = edo12_pitch(&mut r);
        assert_eq!(
            p.to_string().parse::<Pitch<EqualDivision<12>>>().unwrap(),
            p,
            "{p}"
        );
        let e = edo12_interval(&mut r);
        assert_eq!(
            e.to_string()
                .parse::<Interval<EqualDivision<12>>>()
                .unwrap(),
            e,
            "{e}"
        );
    }
}

#[test]
fn voicings_meet_their_requests() {
    use theory_engine::vocab::note_names::{standard_low_interval_limits, tertian_role_weights};
    let tet = LinearTuning::<NoteNames>::twelve_tone_equal_temperament();
    let shapes = [
        major_triad(),
        minor_triad(),
        dominant_seventh(),
        major_seventh(),
        minor_seventh(),
        half_diminished_seventh(),
        suspended_fourth(),
        dominant_ninth(),
    ];
    let limits = standard_low_interval_limits();
    let mut r = Rng::new(17);
    let mut voiced = 0;
    for _ in 0..400 {
        let chord = names_pc(&mut r) + r.pick(&shapes);
        let count = r.int(1, 6) as usize;
        let lowest = C.in_period(r.int(1, 3));
        let highest = lowest + 3 * OCTAVE;
        let request = VoicingRequest {
            role_weights: tertian_role_weights(),
            low_interval_limits: limits.clone(),
            ..VoicingRequest::new(count, lowest, highest, 2400.0)
        };
        let bass_role =
            (r.int(0, 1) == 1).then(|| r.int(0, chord.shape().len() as i64 - 1) as usize);
        let Ok(v) = voice_chord(&chord, bass_role, &request, None, &tet) else {
            continue;
        };
        voiced += 1;
        let cents: Vec<f64> = v.pitches().iter().map(|p| tet.pitch_cents(p)).collect();
        assert_eq!(v.len(), count, "{chord}: {v}");
        assert!(v.pitch_class_set().is_subset(&chord.pitch_class_set()));
        assert!(
            cents.windows(2).all(|w| w[1] > w[0]),
            "distinct, ascending: {v}"
        );
        assert!(
            cents[0] >= tet.pitch_cents(&lowest) && cents[count - 1] <= tet.pitch_cents(&highest)
        );
        assert!(cents[count - 1] - cents[0] <= 2400.0);
        for w in cents.windows(2) {
            for &(below, at_least) in &limits {
                assert!(
                    w[0] >= below || w[1] - w[0] >= at_least,
                    "low interval in {v}"
                );
            }
        }
        if let Some(role) = bass_role {
            assert_eq!(v.bass().unwrap().pitch_class(), chord.tones()[role]);
        }
        // Every tone fits when there are enough pitches, unless low interval limits crowd the
        // register (then a role can be left out, which the weights decide).
        if count >= chord.pitch_class_set().len() && tet.pitch_cents(&lowest) >= 3600.0 {
            assert_eq!(v.pitch_class_set(), chord.pitch_class_set(), "{chord}: {v}");
        }
    }
    assert!(voiced > 300, "only {voiced} requests could be voiced");
}

#[test]
fn moving_chords_between_keys_obeys_its_laws() {
    let modes = [
        ionian(),
        dorian(),
        phrygian(),
        lydian(),
        mixolydian(),
        aeolian(),
        locrian(),
        harmonic_minor(),
        melodic_minor(),
    ];
    let shapes = [
        major_triad(),
        minor_triad(),
        dominant_seventh(),
        major_seventh(),
        half_diminished_seventh(),
        augmented_triad(),
        dominant_ninth(),
    ];
    let labels = |c: &ChordInKey<NoteNames>| -> Vec<_> {
        c.tones()
            .iter()
            .map(|t| (t.role, t.degree, t.alteration))
            .collect()
    };
    let mut r = Rng::new(18);
    for _ in 0..CASES {
        let (k1, k2) = (random_scale(&mut r, &modes), random_scale(&mut r, &modes));
        let c = (names_pc(&mut r) + r.pick(&shapes)).in_key(&k1);
        // Re-reading keeps the notes and round-trips.
        assert_eq!(c.reread(&k2).chord(), c.chord());
        assert_eq!(c.reread(&k2).reread(&k1), c);
        // Labels are consistent, and the tones split into in-key and altered.
        for t in c.tones() {
            assert_eq!(k1.note_at(t.degree) + t.alteration, t.pitch_class);
        }
        assert_eq!(&c.in_key() | &c.out_of_key(), c.chord().pitch_class_set());
        // Transfer keeps degrees and alterations, and round-trips.
        assert_eq!(labels(&c.transfer(&k2)), labels(&c));
        assert_eq!(c.transfer(&k2).transfer(&k1), c);
        // Projections land in the key and are stable.
        let snapped = c.snapped();
        assert!(snapped.is_diatonic());
        assert_eq!(snapped.snapped(), snapped);
        let kept = c.diatonic_part();
        assert!(kept.tones().iter().all(ToneInKey::in_key));
        assert_eq!(kept.diatonic_part(), kept);
        // Transposing chord and key together keeps every label.
        let i = names_interval(&mut r);
        assert_eq!(labels(&(c.chord() + i).in_key(&(&k1 + i))), labels(&c));
        // A diatonic chord's numeral rebuilds it.
        if c.is_diatonic() {
            assert_eq!(k1.chord_of(&c.numeral().unwrap()), *c.chord());
        }
    }
}
