//! MIDI, spelling, voicing, context placement and the circle pictures.

use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{
    chords::*, modes::*, notes::*, spell_midi_note, spellings_of_midi_note,
    standard_context_policy, standard_low_interval_limits, step_shapes::*, tertian_role_weights,
    twelve_tone_midi,
};

fn s<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

fn pitch(name: &str) -> Pitch<NoteNames> {
    name.parse().unwrap()
}

#[test]
fn midi_numbers_and_spelling() {
    let midi = twelve_tone_midi();
    assert_eq!(midi.note(&C.in_period(4)).unwrap().number, 60);
    assert_eq!(midi.note(&pitch("B♯3")).unwrap().number, 60);
    assert_eq!(
        midi.note(&pitch("A4")).unwrap(),
        MidiNote {
            number: 69,
            bend_cents: 0.0
        }
    );
    assert!(midi.note(&C.in_period(11)).is_err());

    let (c_major, f_major) = (C + ionian(), F + ionian());
    assert_eq!(s(spell_midi_note(61, &c_major)), "C♯4");
    assert_eq!(s(spell_midi_note(61, &f_major)), "D♭4");
    assert_eq!(s(spell_midi_note(70, &c_major)), "B♭4");
    assert_eq!(s(spell_midi_note(66, &c_major)), "F♯4");
    // G♯ and A♭ are equally far from C major's center; the flat side comes first.
    let spellings: Vec<String> = spellings_of_midi_note(68, &c_major).iter().map(s).collect();
    assert_eq!(spellings[..2], ["A♭4", "G♯4"]);
    // Every spelling is the same key on the keyboard.
    for number in 21..=108 {
        for p in spellings_of_midi_note(number, &c_major) {
            assert_eq!(midi.note(&p).unwrap().number, number);
        }
    }
    // Microtonal output: one step of 31 above C4 is note 60 bent up 38.71 cents.
    let edo31 = MidiMapping::new(
        Pitch::<EqualDivision<31>>::from_coordinates(&[0]),
        60,
        LinearTuning::<EqualDivision<31>>::equal_division_of_octave(),
    );
    let step = edo31.note(&Pitch::from_coordinates(&[1])).unwrap();
    assert_eq!(step.number, 60);
    assert!((step.bend_cents - 38.71).abs() < 0.01);
}

#[test]
fn voicing_solver() {
    let tet = LinearTuning::<NoteNames>::twelve_tone_equal_temperament();
    let request = VoicingRequest {
        role_weights: tertian_role_weights(),
        low_interval_limits: standard_low_interval_limits(),
        ..VoicingRequest::new(4, pitch("C3"), pitch("C6"), 2400.0)
    };
    let c = C + major_triad();
    let root_position = voice_chord(&c, Some(0), &request, None, &tet).unwrap();
    assert_eq!(root_position.len(), 4);
    assert_eq!(root_position.pitch_class_set(), c.pitch_class_set());
    assert_eq!(s(root_position.as_slash_chord(&c).unwrap()), "C");
    let first = voice_chord(&c, Some(1), &request, None, &tet).unwrap();
    assert_eq!(s(first.as_slash_chord(&c).unwrap()), "C/E");
    let over_d = voice_slash_chord(&c.over(D), &request, None, &tet).unwrap();
    assert_eq!(over_d.bass().unwrap().pitch_class(), D);

    // Smooth motion from [C4 E4 G4] to F: C stays, E goes to F, G to A.
    let close = VoicingRequest::new(3, pitch("C4"), pitch("C5"), 1200.0);
    let start = Voicing::from_pitches([pitch("C4"), pitch("E4"), pitch("G4")]);
    let next = voice_chord(&(F + major_triad()), None, &close, Some(&start), &tet).unwrap();
    assert_eq!(s(&next), "[C4 F4 A4]");

    // Two notes for a seventh chord: with the seventh weighted above the root, the guide tones.
    let guide_tones = VoicingRequest {
        role_weights: vec![2.0, 4.0, 1.0, 3.0],
        ..VoicingRequest::new(2, pitch("C4"), pitch("C5"), 1200.0)
    };
    let g7 = voice_chord(&(G + dominant_seventh()), None, &guide_tones, None, &tet).unwrap();
    assert_eq!(g7.pitch_class_set(), PitchClassSet::from_notes([B, F]));

    // The preferred span spreads the same chord out.
    let wide = VoicingRequest {
        preferred_span_cents: Some(2400.0),
        ..request.clone()
    };
    let spread = voice_chord(&c, Some(0), &wide, None, &tet).unwrap();
    let cents: Vec<f64> = spread
        .pitches()
        .iter()
        .map(|p| tet.pitch_cents(p))
        .collect();
    assert_eq!(cents[cents.len() - 1] - cents[0], 2400.0);
}

#[test]
fn chords_find_their_context() {
    let key = C + ionian();
    let policy = standard_context_policy();
    let best = |roots: &[PitchClass<NoteNames>], request: ChordRequest<NoteNames>| {
        place_chord(&key, roots, &request, &policy)
            .into_iter()
            .next()
            .unwrap()
    };
    // In the key: the triad on D is D minor, and nothing changes.
    let d = best(&[D], ChordRequest::OnDegree(triad()));
    assert_eq!(
        (s(&d.chord), d.change, d.cost),
        ("Dm".into(), ContextChange::None, 0.0)
    );
    // E♭ is not in C major: its triad is borrowed from the parallel minor (♭III).
    let e_flat = best(&[E_FLAT, D_SHARP], ChordRequest::OnDegree(triad()));
    assert_eq!(
        (s(&e_flat.chord), e_flat.change),
        ("E♭".into(), ContextChange::Borrowed)
    );
    assert_eq!(s(&e_flat.context), "C aeolian");
    // E major reads as the dominant of the sixth degree (V/vi), from A harmonic minor.
    let e = best(&[E], ChordRequest::WithShape(major_triad()));
    assert_eq!(
        (s(&e.chord), e.change),
        (
            "E".into(),
            ContextChange::Tonicized(ScaleDegree::from_ordinal(6))
        )
    );
    // F minor borrows too (iv from the parallel minor).
    let f_minor = best(&[F], ChordRequest::WithShape(minor_triad()));
    assert_eq!(
        (f_minor.change, s(&f_minor.context)),
        (ContextChange::Borrowed, "C aeolian".into())
    );
    // D major as a seventh chord: the dominant of the dominant (V7/V).
    let d7 = best(&[D], ChordRequest::WithShape(dominant_seventh()));
    assert_eq!(
        d7.change,
        ContextChange::Tonicized(ScaleDegree::from_ordinal(5))
    );
    // Every placement is listed, cheapest first; the caller chooses.
    let all = place_chord(&key, &[E], &ChordRequest::WithShape(major_triad()), &policy);
    assert!(all.windows(2).all(|w| w[0].cost <= w[1].cost));
    assert!(all.iter().any(|p| p.change == ContextChange::Modulated));
}

#[test]
fn circle_pictures_are_fourier_coefficients() {
    let diatonic = maximally_even_set::<12>(7, 5);
    let coefficients = fourier_coefficients(&diatonic);
    for step in 1..=6 {
        let (x, y) = circle_view(&diatonic, step).centroid;
        let magnitude = (x * x + y * y).sqrt() * 7.0;
        assert!((magnitude - coefficients[step as usize].magnitude).abs() < 1e-9);
    }
    // The circle of fifths (step 7) shows the same lean as step 5, mirrored.
    let (x5, y5) = circle_view(&diatonic, 5).centroid;
    let (x7, y7) = circle_view(&diatonic, 7).centroid;
    assert!((x5 - x7).abs() < 1e-9 && (y5 + y7).abs() < 1e-9);
    // A symmetric chord balances at the center of the circles its symmetry divides.
    let augmented = PitchClassSet::from_notes(
        [0, 4, 8].map(|k| PitchClass::<EqualDivision<12>>::from_coordinates(&[k])),
    );
    let (x, y) = circle_view(&augmented, 7).centroid;
    assert!(x.abs() < 1e-9 && y.abs() < 1e-9);
}
