//! Worked examples: what the algebra says about familiar music, and the same definitions applied
//! to other systems.

use theory_engine::geometry::maximally_even;
use theory_engine::prelude::*;
use theory_engine::transform::plr as plr_for;

fn s<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

#[test]
fn points_and_vectors() {
    assert_eq!(pitch("C4") + M3, pitch("E4"));
    assert_eq!(pitch("E4") - pitch("C4"), M3);
    assert_eq!(pitch("E♭4") - pitch("C4"), m3);
    assert_eq!(M3 + m3, P5);
    assert_eq!(s(3 * M3), "A7");
    assert_eq!(s(-M3), "-M3");
    assert_eq!(s(M3.class() + M3.class() + M3.class()), "A7");
    assert_eq!((s(C + A4), s(C + d5)), ("F♯".into(), "G♭".into()));
    let tet = Temper::<Names, Equal<12>>::with_fifth(7);
    assert_eq!(tet.apply(3 * M3), tet.apply(P8));
    assert_eq!(tet.apply(C + A4), tet.apply(C + d5));
    assert_eq!(s(pitch("B♯3")), "B♯3");
    assert_eq!(tet.apply(pitch("B♯3")), tet.apply(pitch("C4")));
}

#[test]
fn chords_and_names() {
    assert_eq!(s(C + major()), "C");
    assert_eq!(s((C + major()) | B), "Cmaj7");
    assert_eq!(s(G + dominant7()), "G7");
    assert_eq!(C + major6(), A + minor7());
    assert_eq!(s(C + major6()), "Am7/C6");
    assert_eq!(format!("{:#}", C + major6()), "{C E G A}");
    assert_eq!(s(&(C + major()) & &(A + minor())), "{C E}");
    assert_eq!(s((C + dominant7()) - G), "{C E B♭}");
}

#[test]
fn degrees_numerals_and_scales() {
    let cmaj = C + ionian();
    assert_eq!(s(&cmaj), "C ionian");
    assert_eq!(cmaj.apply(II + triad()), D + minor());
    assert_eq!(cmaj.apply(V + seventh()), G + dominant7());
    assert_eq!(cmaj.apply(VII + triad()), B + diminished());
    assert_eq!(cmaj.apply(II + quartal()), Chord::new([D, G, C]));
    assert_eq!((II + triad()) + 3, V + triad());
    assert_eq!(s((C + aeolian()).apply(VI + triad())), "A♭");
    assert_eq!(s(cmaj.tonicize(V, &ionian()).apply(V + seventh())), "D7");
    assert_eq!(
        s(cmaj.tonicize(V, &harmonic_minor()).apply(VII + seventh())),
        "F♯o7"
    );
    assert_eq!(cmaj.analyze(&(D + minor()), &[triad()]), Some(II + triad()));
    assert_eq!(cmaj.analyze(&(Ab + major()), &[triad()]), None);
    assert_eq!(
        (C + aeolian()).analyze(&(Ab + major()), &[triad()]),
        Some(VI + triad())
    );
    // Same numeral, a five-note scale: steps (0, 2, 4) on I of C major pentatonic are C E A, an A
    // minor triad.
    assert_eq!(s((C + major_pentatonic()).apply(I + triad())), "Am");
}

#[test]
fn modulation_between_scales_on_one_collection() {
    let cmaj = C + ionian();
    let ddor = cmaj.rotate(II);
    assert_eq!(s(&ddor), "D dorian");
    assert_eq!(ddor, D + dorian());
    assert_eq!(cmaj.collection(), ddor.collection());
    assert_ne!(cmaj, ddor);
    assert_eq!((cmaj.apply(II), ddor.apply(I)), (D, D));
    let m = modulation(&cmaj, &ddor);
    assert_eq!(m.tonic_motion, M2.class());
    assert!(m.left.is_empty() && m.entered.is_empty());
    // Every triad is a pivot: the same chord, a new numeral.
    let p = pivots(&cmaj, &ddor, &[triad()]);
    assert_eq!(p.len(), 7);
    assert!(p.contains(&(I + triad(), VII + triad(), C + major())));
    // From the notes alone, every tonic is a possible reading.
    let names: Vec<String> = readings(&cmaj.collection()).iter().map(s).collect();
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
    let gmaj = &cmaj + P5;
    let m = modulation(&cmaj, &gmaj);
    assert_eq!(
        (format!("{:#}", m.left), format!("{:#}", m.entered)),
        ("{F}".into(), "{F♯}".into())
    );
    let pivots_cg: Vec<String> = pivots(&cmaj, &gmaj, &[triad()])
        .iter()
        .map(|(a, b, c)| format!("{c}: {a} → {b}"))
        .collect();
    assert_eq!(
        pivots_cg,
        ["C: I → IV", "Em: III → VI", "G: V → I", "Am: VI → II"]
    );
    let par = cmaj.parallel(&aeolian());
    let m = modulation(&cmaj, &par);
    assert_eq!(
        (format!("{:#}", m.left), format!("{:#}", m.entered)),
        ("{E A B}".into(), "{E♭ A♭ B♭}".into())
    );
    let tet = Linear::<Names>::tet12();
    assert_eq!(
        voice_leading(&cmaj.collection(), &gmaj.collection(), &tet)
            .unwrap()
            .total,
        100.0
    );
    assert_eq!(
        voice_leading(&cmaj.collection(), &cmaj.rotate(II).collection(), &tet)
            .unwrap()
            .total,
        0.0
    );
}

#[test]
fn transformations() {
    let [p, l, r] = plr();
    let c = C + major();
    assert_eq!(
        (
            l.apply(&c).unwrap(),
            p.apply(&c).unwrap(),
            r.apply(&c).unwrap()
        ),
        (E + minor(), C + minor(), A + minor())
    );
    assert_eq!((l.clone() * p.clone()).apply(&c).unwrap(), Ab + major());
    assert_eq!(s(inv(C, G).apply(&(G + dominant7()))), "Dø7/Fm6");
    assert_eq!(inv(C, G).apply(&c), C + minor());
    assert_eq!(s(inv(C, G).apply(&(C + ionian()))), "G phrygian");
    assert_eq!(roles(&(C + minor()), &major()).unwrap(), vec![G, Eb, C]);
    assert_eq!(
        roles(&(C + augmented()), &augmented()),
        Err(Error::AmbiguousRoles)
    );
    assert_eq!(roles(&(C + sus4()), &major()), Err(Error::NotInGenus));
    // The seventh-chord family from the same definition.
    assert_eq!(
        s(contextual(0, 2, &dominant7())
            .apply(&(C + dominant7()))
            .unwrap()),
        "Aø7/Cm6"
    );
}

#[test]
fn the_hexatonic_cycle_closes_only_when_tempered() {
    let [p, l, _] = plr();
    let lp = l * p;
    let mut chain = vec![C + major()];
    for _ in 0..3 {
        let next = lp.apply(chain.last().unwrap()).unwrap();
        chain.push(next);
    }
    let named: Vec<String> = chain.iter().map(s).collect();
    assert_eq!(named, ["C", "A♭", "F♭", "D♭♭"]);
    let tet = Temper::<Names, Equal<12>>::with_fifth(7);
    assert_ne!(chain[3], chain[0]);
    assert_eq!(tet.apply(&chain[3]), tet.apply(&chain[0]));
    // The augmented triad: no transposition symmetry with note names, two in 12-TET.
    assert!(!is_transpositionally_symmetric(&(C + augmented())));
    assert_eq!(translations_fixing(&tet.apply(&(C + augmented()))).len(), 3);
}

#[test]
fn temperaments_and_their_commas() {
    let just = Linear::<Ji<3>>::just();
    let ascending = |i: Interval<Ji<3>>| if just.interval_cents(&i) < 0.0 { -i } else { i };
    let mt = Temper::<Ji<3>, Names>::meantone();
    let k: Vec<String> = mt.kernel().into_iter().map(ascending).map(s).collect();
    assert_eq!(k, ["81/80"]);
    let tet = Temper::<Names, Equal<12>>::with_fifth(7);
    let k = tet.kernel();
    assert_eq!(k.len(), 1);
    let b_sharp_over_c = pitch("B♯3") - pitch("C4");
    assert!(
        k[0] == b_sharp_over_c || -k[0] == b_sharp_over_c,
        "{}",
        k[0]
    );
    assert_eq!(tet * mt, Temper::<Ji<3>, Equal<12>>::patent());
    let e31 = Temper::<Names, Equal<31>>::with_fifth(18);
    assert_eq!(
        (e31.apply(Cs), e31.apply(Db)),
        (PitchClass::new(&[2]), PitchClass::new(&[3]))
    );
    assert!(e31.apply(B) != e31.apply(Cb));
}

#[test]
fn just_intonation_shows_what_tempering_hides() {
    let ji = |t: &str| t.parse::<Interval<Ji<3>>>().unwrap();
    let o = PitchClass::<Ji<3>>::origin();
    // C - Am - Dm - G - C holding common tones: the comma pump lands a syntonic comma low.
    let e = o + ji("5/4");
    let a = e - ji("3/2");
    let d = a - ji("3/2");
    let g = d - ji("3/2");
    let c2 = g - ji("3/2");
    assert_eq!(s(c2 - o), "160/81");
    assert_eq!(Temper::<Ji<3>, Names>::meantone().apply(c2 - o), P1.class());
    // The same P, L and R on the just Tonnetz: three LP steps drift by a diesis.
    let tri = Shape::new([ji("1"), ji("5/4"), ji("3/2")]);
    let [p, l, _] = plr_for(&tri);
    let lp = l * p;
    let start = o + &tri;
    let mut x = start.clone();
    for _ in 0..3 {
        x = lp.apply(&x).unwrap();
    }
    assert_eq!(x, &start - ji("125/64"));
    let patent = Temper::<Ji<3>, Equal<12>>::patent();
    assert_eq!(patent.apply(&x), patent.apply(&start));
    // Voice leading is measured in the tuning: G to A is 10/9 inside a just C → Am.
    let am = (o + ji("5/3")) + &Shape::new([ji("1"), ji("6/5"), ji("3/2")]);
    let vl = voice_leading(&start, &am, &Linear::<Ji<3>>::just()).unwrap();
    assert!((vl.total - 182.404).abs() < 1e-3, "{}", vl.total);
}

#[test]
fn equal_divisions() {
    // Maximally even sets: r = 0..=6 runs Locrian to Lydian on 0, by brightness.
    let tet = Temper::<Names, Equal<12>>::with_fifth(7);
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
            maximally_even::<12>(7, r as i64),
            tet.apply(&(C + mode).collection())
        );
    }
    // The tresillo is the maximally even 3 of 8.
    assert_eq!(
        maximally_even::<8>(3, 2),
        Chord::new([0, 3, 6].map(|k| PitchClass::new(&[k])))
    );
    // Fourier: diatonic sets have the largest fifth component; symmetric sets have none.
    let diatonic = maximally_even::<12>(7, 5);
    assert!((fourier(&diatonic)[5].0 - 3.732).abs() < 1e-3);
    let whole_tone = maximally_even::<12>(6, 0);
    assert!(fourier(&whole_tone)[5].0 < 1e-9);
    // ×7 turns the chromatic circle into the circle of fifths; ×3 is not a bijection.
    let times7 = Affine::<Equal<12>>::multiply(7).unwrap();
    let cluster = Chord::new([0, 1, 2].map(|k| PitchClass::<Equal<12>>::new(&[k])));
    assert_eq!(
        times7.apply(&cluster),
        Chord::new([0, 7, 2].map(|k| PitchClass::new(&[k])))
    );
    assert!(Affine::<Equal<12>>::multiply(3).is_err());
    // Bohlen–Pierce is Equal<13> with a tritave tuning.
    let bp = Linear::<Equal<13>>::dividing(1200.0 * 3f64.log2());
    assert!((bp.period_cents() - 1901.955).abs() < 1e-3);
    assert!((bp.interval_cents(&Interval::new(&[1])) - 146.304).abs() < 1e-3);
}

#[test]
fn tunings() {
    let qc = Linear::<Names>::meantone(696.578);
    assert!((qc.interval_cents(&M3) - 386.312).abs() < 1e-3);
    assert!((qc.interval_cents(&A4) - qc.interval_cents(&d5)).abs() > 40.0);
    let well = Table::new(Linear::<Names>::tet12()).with(E, 390.0);
    assert!((well.pitch_cents(&pitch("E5")) - (390.0 + 6000.0)).abs() < 1e-9);
    assert!((well.pitch_cents(&pitch("G5")) - 6700.0).abs() < 1e-9);
}
