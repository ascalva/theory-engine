//! Worked examples: what the algebra says about familiar music, and the same definitions applied
//! to other systems.

use theory_engine::geometry::maximally_even_set;
use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{
    chord_readings, chords::*, intervals::*, modes::*, neo_riemannian_moves, notes::*,
    step_shapes::*,
};

fn degree(ordinal: i64) -> ScaleDegree {
    ScaleDegree::from_ordinal(ordinal)
}

fn pitch(name: &str) -> Pitch<NoteNames> {
    name.parse().unwrap()
}

fn s<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

#[test]
fn points_and_vectors() {
    assert_eq!(pitch("C4") + MAJOR_THIRD, pitch("E4"));
    assert_eq!(pitch("E4") - pitch("C4"), MAJOR_THIRD);
    assert_eq!(pitch("E♭4") - pitch("C4"), MINOR_THIRD);
    assert_eq!(MAJOR_THIRD + MINOR_THIRD, PERFECT_FIFTH);
    assert_eq!(s(3 * MAJOR_THIRD), "A7");
    assert_eq!(s(-MAJOR_THIRD), "-M3");
    assert_eq!(
        s(MAJOR_THIRD.interval_class()
            + MAJOR_THIRD.interval_class()
            + MAJOR_THIRD.interval_class()),
        "A7"
    );
    assert_eq!(
        (s(C + AUGMENTED_FOURTH), s(C + DIMINISHED_FIFTH)),
        ("F♯".into(), "G♭".into())
    );
    let tet = Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7);
    assert_eq!(tet.apply(3 * MAJOR_THIRD), tet.apply(OCTAVE));
    assert_eq!(
        tet.apply(C + AUGMENTED_FOURTH),
        tet.apply(C + DIMINISHED_FIFTH)
    );
    assert_eq!(s(pitch("B♯3")), "B♯3");
    assert_eq!(tet.apply(pitch("B♯3")), tet.apply(pitch("C4")));
}

#[test]
fn chords_and_names() {
    assert_eq!(s(C + major_triad()), "C");
    assert_eq!(s((C + major_triad()) | B), "Cmaj7");
    assert_eq!(s(G + dominant_seventh()), "G7");
    // C6 and Am7: different chords (different roots) with the same notes.
    assert_ne!(C + major_sixth(), A + minor_seventh());
    assert_eq!(
        (C + major_sixth()).pitch_class_set(),
        (A + minor_seventh()).pitch_class_set()
    );
    assert_eq!(s(C + major_sixth()), "C6");
    assert_eq!(s((C + major_sixth()).pitch_class_set()), "Am7/C6");
    assert_eq!(
        format!("{:#}", (C + major_sixth()).pitch_class_set()),
        "{C E G A}"
    );
    assert_eq!(
        chord_readings(&(C + major_sixth()).pitch_class_set()),
        vec![A + minor_seventh(), C + major_sixth()]
    );
    assert_eq!(s(&(C + major_triad()) & &(A + minor_triad())), "{C E}");
    assert_eq!(
        s(((C + dominant_seventh()) - G).pitch_class_set()),
        "{C E B♭}"
    );
}

#[test]
fn degrees_numerals_and_scales() {
    let cmaj = C + ionian();
    assert_eq!(s(&cmaj), "C ionian");
    assert_eq!(cmaj.apply(degree(2) + triad()), D + minor_triad());
    assert_eq!(
        cmaj.apply(degree(5) + seventh_chord()),
        G + dominant_seventh()
    );
    assert_eq!(cmaj.apply(degree(7) + triad()), B + diminished_triad());
    assert_eq!(
        cmaj.apply(degree(2) + quartal_triad()).pitch_class_set(),
        PitchClassSet::from_notes([D, G, C])
    );
    assert_eq!((degree(2) + triad()) + 3, degree(5) + triad());
    assert_eq!(s((C + aeolian()).apply(degree(6) + triad())), "A♭");
    assert_eq!(
        s(cmaj
            .tonicized_at(degree(5), &ionian())
            .apply(degree(5) + seventh_chord())),
        "D7"
    );
    assert_eq!(
        s(cmaj
            .tonicized_at(degree(5), &harmonic_minor())
            .apply(degree(7) + seventh_chord())),
        "F♯o7"
    );
    assert_eq!(
        cmaj.roman_numeral_of(&(D + minor_triad()), &[triad()]),
        Some(degree(2) + triad())
    );
    assert_eq!(
        cmaj.roman_numeral_of(&(A_FLAT + major_triad()), &[triad()]),
        None
    );
    assert_eq!(
        (C + aeolian()).roman_numeral_of(&(A_FLAT + major_triad()), &[triad()]),
        Some(degree(6) + triad())
    );
    // Same numeral, a five-note scale: steps (0, 2, 4) on I of C major pentatonic are C E A. The
    // numeral roots the chord on C; its notes read as A minor.
    let pentatonic_triad = (C + major_pentatonic()).apply(degree(1) + triad());
    assert_eq!(pentatonic_triad.root(), C);
    assert_eq!(s(pentatonic_triad.pitch_class_set()), "Am");
}

#[test]
fn modulation_between_scales_on_one_collection() {
    let cmaj = C + ionian();
    let ddor = cmaj.rotated_to(degree(2));
    assert_eq!(s(&ddor), "D dorian");
    assert_eq!(ddor, D + dorian());
    assert_eq!(cmaj.collection(), ddor.collection());
    assert_ne!(cmaj, ddor);
    assert_eq!((cmaj.apply(degree(2)), ddor.apply(degree(1))), (D, D));
    let m = modulation_between(&cmaj, &ddor);
    assert_eq!(m.tonic_motion, MAJOR_SECOND.interval_class());
    assert!(m.left.is_empty() && m.entered.is_empty());
    // Every triad is a pivot: the same chord, a new numeral.
    let p = pivot_chords(&cmaj, &ddor, &[triad()]);
    assert_eq!(p.len(), 7);
    assert!(p.contains(&(degree(1) + triad(), degree(7) + triad(), C + major_triad())));
    // From the notes alone, every tonic is a possible reading.
    let names: Vec<String> = scales_on_collection(&cmaj.collection())
        .iter()
        .map(s)
        .collect();
    assert_eq!(
        names,
        [
            "C ionian",
            "D dorian",
            "E phrygian",
            "F lydian",
            "G mixolydian",
            "A aeolian",
            "B locrian"
        ]
    );
}

#[test]
fn modulation_that_changes_notes() {
    let cmaj = C + ionian();
    let gmaj = &cmaj + PERFECT_FIFTH;
    let m = modulation_between(&cmaj, &gmaj);
    assert_eq!(
        (format!("{:#}", m.left), format!("{:#}", m.entered)),
        ("{F}".into(), "{F♯}".into())
    );
    let pivots_cg: Vec<String> = pivot_chords(&cmaj, &gmaj, &[triad()])
        .iter()
        .map(|(a, b, c)| format!("{c}: {a} → {b}"))
        .collect();
    assert_eq!(
        pivots_cg,
        ["C: I → IV", "Em: III → VI", "G: V → I", "Am: VI → II"]
    );
    let par = cmaj.parallel(&aeolian());
    let m = modulation_between(&cmaj, &par);
    assert_eq!(
        (format!("{:#}", m.left), format!("{:#}", m.entered)),
        ("{E A B}".into(), "{E♭ A♭ B♭}".into())
    );
    let tet = LinearTuning::<NoteNames>::twelve_tone_equal_temperament();
    assert_eq!(
        minimal_voice_leading(&cmaj.collection(), &gmaj.collection(), &tet)
            .unwrap()
            .total,
        100.0
    );
    assert_eq!(
        minimal_voice_leading(
            &cmaj.collection(),
            &cmaj.rotated_to(degree(2)).collection(),
            &tet
        )
        .unwrap()
        .total,
        0.0
    );
}

#[test]
fn transformations() {
    let NeoRiemannianMoves {
        parallel: p,
        leading_tone_exchange: l,
        relative: r,
    } = neo_riemannian_moves();
    let c = C + major_triad();
    assert_eq!(
        (
            l.apply(&c).unwrap(),
            p.apply(&c).unwrap(),
            r.apply(&c).unwrap()
        ),
        (E + minor_triad(), C + minor_triad(), A + minor_triad())
    );
    assert_eq!(
        (l.clone() * p.clone()).apply(&c).unwrap(),
        A_FLAT + major_triad()
    );
    assert_eq!(
        s(reflection(C, G).apply(&(G + dominant_seventh()).pitch_class_set())),
        "Dø7/Fm6"
    );
    // On a rooted chord the root follows the map, so the mirrored C major is rooted on G (its dual
    // root); reading its notes gives the conventional name.
    let mirrored = reflection(C, G).apply(&c);
    assert_eq!(mirrored.root(), G);
    assert_eq!(
        chord_readings(&mirrored.pitch_class_set()),
        vec![C + minor_triad()]
    );
    assert_eq!(s(reflection(C, G).apply(&(C + ionian()))), "G phrygian");
    assert_eq!(
        tone_roles(&(C + minor_triad()).pitch_class_set(), &major_triad()).unwrap(),
        vec![G, E_FLAT, C]
    );
    assert_eq!(
        tone_roles(
            &(C + augmented_triad()).pitch_class_set(),
            &augmented_triad()
        ),
        Err(Error::AmbiguousRoles)
    );
    assert_eq!(
        tone_roles(&(C + suspended_fourth()).pitch_class_set(), &major_triad()),
        Err(Error::NotInGenus)
    );
    // The seventh-chord family from the same definition.
    assert_eq!(
        s(contextual_reflection(0, 2, &dominant_seventh())
            .apply(&(C + dominant_seventh()).pitch_class_set())
            .unwrap()),
        "Aø7/Cm6"
    );
}

#[test]
fn the_hexatonic_cycle_closes_only_when_tempered() {
    let NeoRiemannianMoves {
        parallel: p,
        leading_tone_exchange: l,
        ..
    } = neo_riemannian_moves();
    let lp = l * p;
    let mut chain = vec![C + major_triad()];
    for _ in 0..3 {
        let next = lp.apply(chain.last().unwrap()).unwrap();
        chain.push(next);
    }
    let named: Vec<String> = chain.iter().map(s).collect();
    assert_eq!(named, ["C", "A♭", "F♭", "D♭♭"]);
    let tet = Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7);
    assert_ne!(chain[3], chain[0]);
    assert_eq!(tet.apply(&chain[3]), tet.apply(&chain[0]));
    // The augmented triad: no transposition symmetry with note names, two in 12-TET.
    assert!(!is_transpositionally_symmetric(
        &(C + augmented_triad()).pitch_class_set()
    ));
    assert_eq!(
        transpositions_fixing(&tet.apply(&(C + augmented_triad()).pitch_class_set())).len(),
        3
    );
}

#[test]
fn temperaments_and_their_commas() {
    let just = LinearTuning::<JustIntonation<3>>::just_intonation();
    let ascending =
        |i: Interval<JustIntonation<3>>| if just.interval_cents(&i) < 0.0 { -i } else { i };
    let mt = Temperament::<JustIntonation<3>, NoteNames>::meantone();
    let k: Vec<String> = mt.kernel().into_iter().map(ascending).map(s).collect();
    assert_eq!(k, ["81/80"]);
    let tet = Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7);
    let k = tet.kernel();
    assert_eq!(k.len(), 1);
    let b_sharp_over_c = pitch("B♯3") - pitch("C4");
    assert!(
        k[0] == b_sharp_over_c || -k[0] == b_sharp_over_c,
        "{}",
        k[0]
    );
    assert_eq!(
        tet * mt,
        Temperament::<JustIntonation<3>, EqualDivision<12>>::nearest_steps_per_prime()
    );
    let e31 = Temperament::<NoteNames, EqualDivision<31>>::with_fifth_steps(18);
    assert_eq!(
        (e31.apply(C_SHARP), e31.apply(D_FLAT)),
        (
            PitchClass::from_coordinates(&[2]),
            PitchClass::from_coordinates(&[3])
        )
    );
    assert!(e31.apply(B) != e31.apply(C_FLAT));
}

#[test]
fn just_intonation_shows_what_tempering_hides() {
    let ji = |t: &str| t.parse::<Interval<JustIntonation<3>>>().unwrap();
    let o = PitchClass::<JustIntonation<3>>::origin();
    // C - Am - Dm - G - C holding common tones: the comma pump lands a syntonic comma low.
    let e = o + ji("5/4");
    let a = e - ji("3/2");
    let d = a - ji("3/2");
    let g = d - ji("3/2");
    let c2 = g - ji("3/2");
    assert_eq!(s(c2 - o), "160/81");
    assert_eq!(
        Temperament::<JustIntonation<3>, NoteNames>::meantone().apply(c2 - o),
        UNISON.interval_class()
    );
    // The same P, L and R on the just Tonnetz: three LP steps drift by a diesis.
    let tri = ChordShape::from_intervals([ji("1"), ji("5/4"), ji("3/2")]);
    let NeoRiemannianMoves {
        parallel: p,
        leading_tone_exchange: l,
        ..
    } = neo_riemannian(
        &tri,
        &ChordShape::from_intervals([ji("1"), ji("6/5"), ji("3/2")]),
    );
    let lp = l * p;
    let start = o + &tri;
    let mut x = start.clone();
    for _ in 0..3 {
        x = lp.apply(&x).unwrap();
    }
    assert_eq!(x, &start - ji("125/64"));
    let patent = Temperament::<JustIntonation<3>, EqualDivision<12>>::nearest_steps_per_prime();
    assert_eq!(patent.apply(&x), patent.apply(&start));
    // Voice leading is measured in the tuning: G to A is 10/9 inside a just C → Am.
    let am = (o + ji("5/3")) + &ChordShape::from_intervals([ji("1"), ji("6/5"), ji("3/2")]);
    let vl = minimal_voice_leading(
        &start.pitch_class_set(),
        &am.pitch_class_set(),
        &LinearTuning::<JustIntonation<3>>::just_intonation(),
    )
    .unwrap();
    assert!((vl.total - 182.404).abs() < 1e-3, "{}", vl.total);
}

#[test]
fn equal_divisions() {
    // Maximally even sets: r = 0..=6 runs Locrian to Lydian on 0, by brightness.
    let tet = Temperament::<NoteNames, EqualDivision<12>>::with_fifth_steps(7);
    let modes = [
        locrian(),
        phrygian(),
        aeolian(),
        dorian(),
        mixolydian(),
        ionian(),
        lydian(),
    ];
    for (r, mode) in modes.iter().enumerate() {
        assert_eq!(
            maximally_even_set::<12>(7, r as i64),
            tet.apply(&(C + mode).collection())
        );
    }
    // The tresillo is the maximally even 3 of 8.
    assert_eq!(
        maximally_even_set::<8>(3, 2),
        PitchClassSet::from_notes([0, 3, 6].map(|k| PitchClass::from_coordinates(&[k])))
    );
    // Fourier: diatonic sets have the largest fifth component; symmetric sets have none.
    let diatonic = maximally_even_set::<12>(7, 5);
    assert!((fourier_coefficients(&diatonic)[5].magnitude - 3.732).abs() < 1e-3);
    let whole_tone = maximally_even_set::<12>(6, 0);
    assert!(fourier_coefficients(&whole_tone)[5].magnitude < 1e-9);
    // ×7 turns the chromatic circle into the circle of fifths; ×3 is not a bijection.
    let times7 = AffineMap::<EqualDivision<12>>::multiplication(7).unwrap();
    let cluster = PitchClassSet::from_notes(
        [0, 1, 2].map(|k| PitchClass::<EqualDivision<12>>::from_coordinates(&[k])),
    );
    assert_eq!(
        times7.apply(&cluster),
        PitchClassSet::from_notes([0, 7, 2].map(|k| PitchClass::from_coordinates(&[k])))
    );
    assert!(AffineMap::<EqualDivision<12>>::multiplication(3).is_err());
    // Bohlen–Pierce is EqualDivision<13> with a tritave tuning.
    let bp = LinearTuning::<EqualDivision<13>>::equal_division_of(1200.0 * 3f64.log2());
    assert!((bp.period_cents() - 1901.955).abs() < 1e-3);
    assert!((bp.interval_cents(&Interval::from_coordinates(&[1])) - 146.304).abs() < 1e-3);
}

#[test]
fn tunings() {
    let qc = LinearTuning::<NoteNames>::meantone_with_fifth(696.578);
    assert!((qc.interval_cents(&MAJOR_THIRD) - 386.312).abs() < 1e-3);
    assert!(
        (qc.interval_cents(&AUGMENTED_FOURTH) - qc.interval_cents(&DIMINISHED_FIFTH)).abs() > 40.0
    );
    let well = TableTuning::based_on(LinearTuning::<NoteNames>::twelve_tone_equal_temperament())
        .with_class_at(E, 390.0);
    assert!((well.pitch_cents(&pitch("E5")) - (390.0 + 6000.0)).abs() < 1e-9);
    assert!((well.pitch_cents(&pitch("G5")) - 6700.0).abs() < 1e-9);
}

#[test]
fn inversions_are_one_chord_over_different_basses() {
    let c = C + major_triad();
    let [root_position, first, second] = [0, 1, 2].map(|k| c.inversion(k).unwrap());
    assert_eq!(
        (s(&root_position), s(&first), s(&second)),
        ("C".into(), "C/E".into(), "C/G".into())
    );
    assert!(root_position != first && first != second);
    assert_eq!((first.chord(), second.chord()), (&c, &c));
    assert_eq!(first.pitch_class_set(), c.pitch_class_set());
    assert_eq!((first.inversion(), second.inversion()), (Some(1), Some(2)));
    let slash = c.over(D);
    assert_eq!((s(&slash), slash.inversion()), ("C/D".into(), None));
    // C6 over A and Am7: one set, one bass, two roots.
    let c6_over_a = (C + major_sixth()).over(A);
    let am7 = (A + minor_seventh()).inversion(0).unwrap();
    assert_eq!(c6_over_a.pitch_class_set(), am7.pitch_class_set());
    assert_eq!(c6_over_a.bass(), am7.bass());
    assert_ne!(c6_over_a.chord(), am7.chord());
    assert_eq!(c6_over_a.inversion(), Some(3));
    assert_eq!(s(&c6_over_a), "C6/A");
}

#[test]
fn global_and_contextual_descriptions_of_one_motion() {
    let pc = |k: i64| PitchClass::<EqualDivision<12>>::from_coordinates(&[k]);
    let shape = |ks: [i64; 3]| {
        ChordShape::<EqualDivision<12>>::from_intervals(
            ks.map(|k| Interval::from_coordinates(&[k])),
        )
    };
    let (major, minor) = (shape([0, 4, 7]), shape([0, 3, 7]));
    let moves = neo_riemannian(&major, &minor);
    let generators = [moves.parallel, moves.leading_tone_exchange, moves.relative];
    let c = (pc(0) + &major).pitch_class_set();
    let e_minor = (pc(4) + &minor).pitch_class_set();
    // Contextually one leading-tone exchange; globally the reflection that swaps E and G.
    assert_eq!(
        shortest_move_sequence(&c, &e_minor, &generators, 6),
        Some(vec![1])
    );
    assert_eq!(
        affine_maps_between(&c, &e_minor),
        vec![reflection(pc(4), pc(7))]
    );
    // Every triad is reachable; each path found arrives, and one global map fits each pair.
    for root in 0..12 {
        for quality in [&major, &minor] {
            let target = (pc(root) + quality).pitch_class_set();
            let path = shortest_move_sequence(&c, &target, &generators, 8).expect("reachable");
            let end = path
                .iter()
                .fold(c.clone(), |x, &k| generators[k].apply(&x).unwrap());
            assert_eq!(end, target);
            assert_eq!(affine_maps_between(&c, &target).len(), 1);
        }
    }
    let a_flat = (pc(8) + &major).pitch_class_set();
    assert_eq!(
        shortest_move_sequence(&c, &a_flat, &generators, 6).map(|p| p.len()),
        Some(2)
    );
}
