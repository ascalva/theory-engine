//! Chords read in keys: degrees, alterations, numerals, and moving chords between keys.

use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{
    chords::*, degree_text, modes::*, notes::*, parse_chord_symbol, parse_scale, parse_slash_chord,
    roman_numeral_text,
};

fn s<T: std::fmt::Display>(x: T) -> String {
    x.to_string()
}

#[test]
fn a_chord_knows_its_place_in_a_key() {
    let c_major = C + ionian();
    let dm7 = (D + minor_seventh()).in_key(&c_major);
    assert!(dm7.is_diatonic());
    assert_eq!(roman_numeral_text(&dm7), "ii7");
    let numeral = dm7.numeral().unwrap();
    assert_eq!(
        (numeral.root(), numeral.shape().steps()),
        (ScaleDegree::from_ordinal(2), &[0, 2, 4, 6][..])
    );
    // ♭VI: every tone is labelled with its degree; two of them are altered.
    let a_flat = (A_FLAT + major_triad()).in_key(&c_major);
    assert!(!a_flat.is_diatonic());
    assert_eq!(roman_numeral_text(&a_flat), "♭VI");
    let degrees: Vec<String> = a_flat.tones().iter().map(degree_text).collect();
    assert_eq!(degrees, ["♭6", "1", "♭3"]);
    assert_eq!(format!("{:#}", a_flat.out_of_key()), "{E♭ A♭}");
    assert_eq!(format!("{:#}", a_flat.in_key()), "{C}");
    // E7 in C: the third is a raised fifth degree.
    let e7 = (E + dominant_seventh()).in_key(&c_major);
    let degrees: Vec<String> = e7.tones().iter().map(degree_text).collect();
    assert_eq!(degrees, ["3", "♯5", "7", "2"]);
    assert_eq!(roman_numeral_text(&e7), "III7");
    assert_eq!(
        roman_numeral_text(&(B + half_diminished_seventh()).in_key(&c_major)),
        "viiø7"
    );
}

#[test]
fn moving_a_chord_between_keys() {
    let (c_major, g_major, e_flat_major, c_minor) =
        (C + ionian(), G + ionian(), E_FLAT + ionian(), C + aeolian());
    // Re-read (the cast): the same notes, new labels. Am is vi in C and ii in G.
    let am = (A + minor_triad()).in_key(&c_major);
    let in_g = am.reread(&g_major);
    assert_eq!(in_g.chord(), am.chord());
    assert_eq!(
        (roman_numeral_text(&am), roman_numeral_text(&in_g)),
        ("vi".into(), "ii".into())
    );
    // Transfer: the same degrees realized in another key.
    let dm = (D + minor_triad()).in_key(&c_major);
    assert_eq!(dm.transfer(&e_flat_major).chord(), &(F + minor_triad()));
    let c = (C + major_triad()).in_key(&c_major);
    assert_eq!(c.transfer(&c_minor).chord(), &(C + minor_triad()));
    // Altered tones keep their alteration: ♭VI in C becomes ♭VI in G.
    let a_flat = (A_FLAT + major_triad()).in_key(&c_major);
    assert_eq!(a_flat.transfer(&g_major).chord(), &(E_FLAT + major_triad()));
    // Re-reading never drops a note; tones outside the new key are labelled as altered.
    let e7 = (E + dominant_seventh()).in_key(&c_major);
    assert_eq!(
        format!("{:#}", e7.reread(&e_flat_major).out_of_key()),
        "{E G♯ B}"
    );
    // Projections: snapping moves the altered tone onto the key; dropping removes it.
    assert_eq!(e7.snapped().chord(), &(E + minor_seventh()));
    assert_eq!(
        e7.diatonic_part().chord().pitch_class_set(),
        PitchClassSet::from_notes([E, B, D])
    );
}

#[test]
fn chord_and_scale_names_parse() {
    assert_eq!(parse_chord_symbol("Am7").unwrap(), A + minor_seventh());
    assert_eq!(
        parse_chord_symbol("B♭maj7").unwrap(),
        B_FLAT + major_seventh()
    );
    assert_eq!(
        parse_chord_symbol("Bbmaj7").unwrap(),
        B_FLAT + major_seventh()
    );
    assert_eq!(
        parse_chord_symbol("F#m7b5").unwrap(),
        F_SHARP + half_diminished_seventh()
    );
    assert_eq!(
        parse_chord_symbol("Cdim7").unwrap(),
        C + diminished_seventh()
    );
    assert_eq!(parse_chord_symbol("C").unwrap(), C + major_triad());
    assert!(parse_chord_symbol("H7").is_err());
    let c_over_e = parse_slash_chord("C/E").unwrap();
    assert_eq!(
        (s(&c_over_e), c_over_e.inversion()),
        ("C/E".into(), Some(1))
    );
    assert_eq!(s(parse_scale("Eb major").unwrap()), "E♭ ionian");
    assert_eq!(s(parse_scale("A minor").unwrap()), "A aeolian");
    assert_eq!(
        s(parse_scale("D harmonic minor").unwrap()),
        "D harmonic minor"
    );
}
