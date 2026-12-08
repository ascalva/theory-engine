//! Randomized checks of the algebraic laws in DESIGN.md, run on several systems.

mod common;

use common::Rng;
use theory_engine::prelude::*;
use theory_engine::transform::plr as plr_for;

const CASES: usize = 2000;

fn names_interval(r: &mut Rng) -> Interval<Names> {
    Interval::new(&[r.int(-15, 15), r.int(-3, 3)])
}
fn names_pitch(r: &mut Rng) -> Pitch<Names> {
    Pitch::new(&[r.int(-15, 15), r.int(-2, 8)])
}
fn names_pc(r: &mut Rng) -> PitchClass<Names> {
    PitchClass::new(&[r.int(-10, 10)])
}
fn edo12_interval(r: &mut Rng) -> Interval<Equal<12>> {
    Interval::new(&[r.int(-40, 40)])
}
fn edo12_pitch(r: &mut Rng) -> Pitch<Equal<12>> {
    Pitch::new(&[r.int(-10, 120)])
}
fn edo31_interval(r: &mut Rng) -> Interval<Equal<31>> {
    Interval::new(&[r.int(-80, 80)])
}
fn edo31_pitch(r: &mut Rng) -> Pitch<Equal<31>> {
    Pitch::new(&[r.int(-20, 200)])
}
fn ji_interval(r: &mut Rng) -> Interval<Ji<3>> {
    Interval::new(&[r.int(-6, 6), r.int(-4, 4), r.int(-3, 3)])
}
fn ji_pitch(r: &mut Rng) -> Pitch<Ji<3>> {
    Pitch::new(&[r.int(-3, 6), r.int(-4, 4), r.int(-3, 3)])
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
        assert_eq!((p + i).class(), p.class() + i.class());
        assert_eq!((q - p).class(), q.class() - p.class());
        assert_eq!((i + j).class(), i.class() + j.class());
        // Lifting chooses a member of the class, in the first period.
        let c = i.class();
        assert_eq!(c.lift().class(), c);
        assert_eq!(c.lift().periods(), 0);
        let m = r.int(-3, 9);
        assert_eq!(p.class().at(m).class(), p.class());
        assert_eq!(p.class().at(m).period_number(), m);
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
    t: Temper<A, B>,
    iv: fn(&mut Rng) -> Interval<A>,
    pt: fn(&mut Rng) -> Pitch<A>,
) {
    let mut r = Rng::new(seed);
    for _ in 0..CASES {
        let (p, i, j) = (pt(&mut r), iv(&mut r), iv(&mut r));
        assert_eq!(t.apply(i + j), t.apply(i) + t.apply(j));
        assert_eq!(t.apply(p + i), t.apply(p) + t.apply(i));
        assert_eq!(t.apply(p.class()), t.apply(p).class());
        assert_eq!(t.apply(i.class()), t.apply(i).class());
    }
    for k in t.kernel() {
        assert_eq!(t.apply(k), Interval::zero());
    }
}

#[test]
fn tempering_is_a_homomorphism() {
    temper_laws(
        5,
        Temper::<Names, Equal<12>>::with_fifth(7),
        names_interval,
        names_pitch,
    );
    temper_laws(
        6,
        Temper::<Names, Equal<31>>::with_fifth(18),
        names_interval,
        names_pitch,
    );
    temper_laws(7, Temper::<Ji<3>, Names>::meantone(), ji_interval, ji_pitch);
    temper_laws(
        8,
        Temper::<Ji<3>, Equal<12>>::patent(),
        ji_interval,
        ji_pitch,
    );
}

#[test]
fn tempering_composes() {
    let f = Temper::<Ji<3>, Names>::meantone();
    let g = Temper::<Names, Equal<12>>::with_fifth(7);
    let gf = g * f;
    let mut r = Rng::new(9);
    for _ in 0..CASES {
        let i = ji_interval(&mut r);
        assert_eq!(gf.apply(i), g.apply(f.apply(i)));
    }
    assert_eq!(gf, Temper::<Ji<3>, Equal<12>>::patent());
}

fn vocab_modes() -> Vec<Mode<Names>> {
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
fn random_scale(r: &mut Rng, modes: &[Mode<Names>]) -> Scale<Names> {
    names_pc(r) + r.pick(modes)
}
fn random_numeral(r: &mut Rng) -> Numeral {
    let shapes = [triad(), seventh(), ninth(), quartal()];
    Degree(r.int(-7, 14)) + r.pick(&shapes)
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
        assert_eq!((&s + i).apply(&n), transpose(i).apply(&s.apply(&n)));
        assert_eq!(s.apply(&n + s.len() as i64), s.apply(&n));
    }
}

#[test]
fn rotation_keeps_the_collection() {
    let modes = vocab_modes();
    let mut r = Rng::new(11);
    for _ in 0..CASES {
        let s = random_scale(&mut r, &modes);
        let d = Degree(r.int(-10, 10));
        let t = s.rotate(d);
        assert_eq!(t.collection(), s.collection());
        assert_eq!(t.tonic(), s.apply(d));
        assert_eq!(t.rotate(Degree(-d.0)), s);
        let k = r.int(-10, 10);
        assert_eq!(t.apply(Degree(k)), s.apply(d + k));
        let m = modulation(&s, &t);
        assert!(m.left.is_empty() && m.entered.is_empty());
        assert!(readings(&s.collection()).contains(&s));
        assert!(
            s.relatives()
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
        let m = modulation(&s, &t);
        assert_eq!(&m.kept | &m.left, s.collection());
        assert_eq!(&m.kept | &m.entered, t.collection());
        assert!((&m.kept & &m.left).is_empty() && (&m.kept & &m.entered).is_empty());
        assert_eq!(m.tonic_motion, t.tonic() - s.tonic());
        let i = names_interval(&mut r);
        let mi = modulation(&(&s + i), &(&t + i));
        assert_eq!(
            (mi.kept, mi.left, mi.entered, mi.tonic_motion),
            (&m.kept + i, &m.left + i, &m.entered + i, m.tonic_motion)
        );
        for (a, b, c) in pivots(&s, &t, &[triad(), seventh()]) {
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
        let (f, g, h) = (inv(a, b), transpose(i), inv(c, a) * transpose(j));
        assert_eq!((f * g).apply(x), f.apply(g.apply(x)));
        assert_eq!(((f * g) * h).apply(x), (f * (g * h)).apply(x));
        assert_eq!(f * f, Affine::identity());
        assert_eq!((f.apply(a), f.apply(b)), (b, a));
        assert_eq!(transpose(i) * inv(a, b), inv(a + i, b));
    }
}

fn plr_laws<S: System>(genus: &Shape<S>, roots: &[PitchClass<S>], maps: &[Affine<S>]) {
    let [p, l, r] = plr_for(genus);
    let triads: Vec<Chord<S>> = roots
        .iter()
        .flat_map(|&x| [x + genus, inv(x, x).apply(&(x + genus))])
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
    let roots: Vec<_> = (-10..=10).map(|f| PitchClass::<Names>::new(&[f])).collect();
    let maps = [
        transpose(M3),
        transpose(P5),
        transpose(m7),
        inv(C, G),
        inv(D, A),
        inv(E, Ab),
    ];
    plr_laws(&major(), &roots, &maps);

    // 12-TET: all 24 triads against all 24 transpositions and inversions.
    let tri = Shape::<Equal<12>>::new([0, 4, 7].map(|k| Interval::new(&[k])));
    let roots: Vec<_> = (0..12)
        .map(|k| PitchClass::<Equal<12>>::new(&[k]))
        .collect();
    let maps: Vec<_> = (0..12)
        .flat_map(|k| {
            [
                transpose(Interval::<Equal<12>>::new(&[k])),
                inv(roots[0], roots[k as usize]),
            ]
        })
        .collect();
    plr_laws(&tri, &roots, &maps);

    // 5-limit just intonation: the Tonnetz itself.
    let ji = |s: &str| s.parse::<Interval<Ji<3>>>().unwrap();
    let tri = Shape::new([ji("1"), ji("5/4"), ji("3/2")]);
    let roots: Vec<_> = (-3..=3)
        .flat_map(|b| (-2..=2).map(move |c| PitchClass::<Ji<3>>::new(&[0, b, c])))
        .collect();
    let o = PitchClass::<Ji<3>>::origin();
    let maps = [
        transpose(ji("3/2")),
        transpose(ji("5/4")),
        inv(o, o + ji("3/2")),
        inv(o + ji("5/4"), o),
    ];
    plr_laws(&tri, &roots, &maps);
}

#[test]
fn stabilizers_are_complete_and_normal_forms_invariant() {
    let mut r = Rng::new(14);
    let all: Vec<Affine<Equal<12>>> = (0..12)
        .flat_map(|k| {
            [
                transpose(Interval::<Equal<12>>::new(&[k])),
                inv(PitchClass::origin(), PitchClass::new(&[k])),
            ]
        })
        .collect();
    for _ in 0..CASES {
        let size = r.int(1, 8);
        let c: Chord<Equal<12>> = (0..size)
            .map(|_| PitchClass::new(&[r.int(0, 11)]))
            .collect();
        let mut fixing: Vec<_> = all.iter().filter(|f| f.apply(&c) == c).copied().collect();
        let mut stab = stabilizer(&c);
        let key = |f: &Affine<Equal<12>>| format!("{f:?}");
        fixing.sort_by_key(key);
        stab.sort_by_key(key);
        assert_eq!(stab, fixing, "stabilizer of {c}");
        let f = *r.pick(&all);
        assert_eq!(normal_form(&f.apply(&c), true), normal_form(&c, true));
        let t = transpose(Interval::<Equal<12>>::new(&[r.int(0, 11)]));
        assert_eq!(normal_form(&t.apply(&c), false), normal_form(&c, false));
    }
}

#[test]
fn voice_leading_and_fourier_are_isometric() {
    let tet = Linear::<Names>::tet12();
    let mut r = Rng::new(15);
    let chord = |r: &mut Rng| -> Chord<Names> { (0..r.int(2, 4)).map(|_| names_pc(r)).collect() };
    for _ in 0..300 {
        let (a, b) = (chord(&mut r), chord(&mut r));
        let f = if r.int(0, 1) == 0 {
            transpose(names_interval(&mut r))
        } else {
            inv(names_pc(&mut r), names_pc(&mut r))
        };
        let d1 = voice_leading(&a, &b, &tet).unwrap().total;
        let d2 = voice_leading(&f.apply(&a), &f.apply(&b), &tet)
            .unwrap()
            .total;
        assert!((d1 - d2).abs() < 1e-6, "{a} → {b}: {d1} vs {d2} under {f}");
    }
    for _ in 0..CASES {
        let c: Chord<Equal<12>> = (0..r.int(1, 7))
            .map(|_| PitchClass::new(&[r.int(0, 11)]))
            .collect();
        let f = inv(
            PitchClass::new(&[r.int(0, 11)]),
            PitchClass::new(&[r.int(0, 11)]),
        );
        let (x, y) = (fourier(&c), fourier(&f.apply(&c)));
        assert!(x.iter().zip(&y).all(|(u, v)| (u.0 - v.0).abs() < 1e-9));
    }
}

#[test]
fn notation_round_trips() {
    for f in -20..=20 {
        for o in -4..=4 {
            let i = Interval::<Names>::new(&[f, o]);
            assert_eq!(i.to_string().parse::<Interval<Names>>().unwrap(), i, "{i}");
            let p = Pitch::<Names>::new(&[f, o + 4]);
            assert_eq!(p.to_string().parse::<Pitch<Names>>().unwrap(), p, "{p}");
        }
        let c = PitchClass::<Names>::new(&[f]);
        assert_eq!(
            c.to_string().parse::<PitchClass<Names>>().unwrap(),
            c,
            "{c}"
        );
        let ic = IntervalClass::<Names>::new(&[f]);
        assert_eq!(
            ic.to_string().parse::<IntervalClass<Names>>().unwrap(),
            ic,
            "{ic}"
        );
    }
    let mut r = Rng::new(16);
    for _ in 0..CASES {
        let i = ji_interval(&mut r);
        assert_eq!(i.to_string().parse::<Interval<Ji<3>>>().unwrap(), i, "{i}");
        assert_eq!(
            i.class()
                .to_string()
                .parse::<IntervalClass<Ji<3>>>()
                .unwrap(),
            i.class()
        );
        let p = edo12_pitch(&mut r);
        assert_eq!(p.to_string().parse::<Pitch<Equal<12>>>().unwrap(), p, "{p}");
        let e = edo12_interval(&mut r);
        assert_eq!(
            e.to_string().parse::<Interval<Equal<12>>>().unwrap(),
            e,
            "{e}"
        );
    }
}
