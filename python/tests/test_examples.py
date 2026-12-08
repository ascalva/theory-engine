"""Worked examples through the Python interface: the same music as the Rust tests, read with the
short names."""

import pytest

from theory import (
    II,
    III,
    IV,
    V,
    VI,
    VII,
    A,
    Ab,
    B,
    Bb,
    C,
    Cs,
    D,
    Db,
    E,
    Eb,
    F,
    Fs,
    G,
    Gs,
    I,
    L,
    M2,
    M3,
    M9,
    P,
    P1,
    P4,
    P5,
    P8,
    R,
    AffineMap,
    Chord,
    ChordMove,
    ChordShape,
    ContextPolicy,
    Degree,
    Edo12,
    Edo31,
    Interval,
    IntervalClass,
    Ji5,
    LinearTuning,
    MidiMapping,
    Mode,
    MoveError,
    NoteNames,
    ParseError,
    Pitch,
    PitchClass,
    PitchClassSet,
    RomanNumeral,
    Scale,
    StepShape,
    TableTuning,
    Temperament,
    TheoryError,
    Voicing,
    VoicingError,
    VoicingRequest,
    aeolian,
    augmented,
    chord,
    circle_view,
    diminished,
    dim7,
    dom7,
    dom9,
    dorian,
    fourier,
    half_dim7,
    harmonic_minor,
    interval,
    ionian,
    m3,
    m7,
    maj6,
    maj7,
    major,
    major_pentatonic,
    min7,
    minor,
    note,
    pitch,
    quartal,
    reflect,
    scale,
    seventh,
    slash_chord,
    standard_low_limits,
    T,
    tertian_role_weights,
    triad,
)


def s(x: object) -> str:
    return str(x)


def test_points_and_vectors() -> None:
    assert C + M3 == E
    assert C[4] + M3 == E[4]
    assert E[4] - C[4] == M3
    assert E - C == M3.interval_class
    assert pitch("C#4") + M3 == pitch("E#4")
    assert interval("M10").simple == M3
    assert (-M3).simple == interval("m6")
    assert M3 + m3 == P5
    assert 2 * P4 == interval("m7") and 2 * P4 - P8 == -M2
    assert M3.semitones == 4 and P5.semitones == 7
    assert C[4].midi == 60 and C[4].octave == 4 and C[4].pitch_class == C
    assert [s(x) for x in sorted([P5, M3, m3, interval("A4"), interval("d5")])] == [
        "m3",
        "M3",
        "A4",
        "d5",
        "P5",
    ]
    assert note("Eb") == Eb and note("E♭") == Eb and Fs == note("F#")
    # Spelled notes stay apart: C♯ and D♭ are different notes, and B♯3 is not C4.
    assert Cs != Db
    assert pitch("B#3") != pitch("C4")
    assert repr(C + M3) == "E"


def test_constructors_take_the_system() -> None:
    assert Interval("M3", NoteNames) == M3
    assert PitchClass("Eb", NoteNames) == Eb
    assert PitchClass(4, Edo12) + IntervalClass(3, Edo12) == PitchClass(7, Edo12)
    assert Pitch("4@5", Edo12) == Pitch(64, Edo12)
    assert s(Interval("5/4", Ji5) + Interval("6/5", Ji5)) == "3/2"
    assert repr(PitchClass(4, Edo12)) == "<Edo12 4>"
    assert Interval.period(Edo31) == Interval(31, Edo31)
    with pytest.raises(ParseError):
        interval("M5")
    with pytest.raises(ValueError):
        Interval((1, 2, 3), NoteNames)
    with pytest.raises(TypeError):
        Interval("M3", int)  # type: ignore[type-var]


def test_systems_do_not_mix() -> None:
    with pytest.raises(TypeError, match="different systems"):
        C + IntervalClass(4, Edo12)  # type: ignore[arg-type]
    with pytest.raises(TypeError):
        C + C  # type: ignore[operator]
    assert C != PitchClass(0, Edo12)
    assert (C + M3).system is NoteNames
    assert Edo12.divisions == 12 and Ji5.primes == (2, 3, 5)
    assert issubclass(Edo12, Edo12.__mro__[1]) and NoteNames.rank == 2


def test_chords_keep_their_root() -> None:
    c6, am7 = C + maj6, A + min7
    assert c6 != am7 and c6.notes == am7.notes
    assert s(c6.notes) == "Am7/C6" and repr(c6.notes) == "{C E G A}"
    assert {s(x) for x in c6.notes.readings()} == {"C6", "Am7"}
    assert chord("Am7") == am7 and Chord(A, min7) == am7
    assert (C + major).tones == [C, E, G]
    assert (C + major).role_of(G) == 2 and (C + major).role_of(D) is None
    assert C + major | M9.interval_class == C + major | D
    assert (C + maj7) - B == C + major
    assert (C + major) & (A + minor) == PitchClassSet([C, E])
    assert (C + major) + M2 == D + major
    assert G in (C + major) and len(C + dom9) == 5
    assert ChordShape([P1, M3, P5]) == major and major.mirrored.tones == [-x for x in major.tones]


def test_inversions_are_slash_chords() -> None:
    c = C + major
    assert [s(x) for x in c.inversions] == ["C", "C/E", "C/G"]
    assert c.inversion(1) == c / E and (c / E).inversion == 1
    assert (c / D).inversion is None and s(c / D) == "C/D"
    assert slash_chord("Am7/G").bass == G
    with pytest.raises(IndexError):
        c.inversion(3)


def test_scales_are_maps_from_degrees() -> None:
    c_major = C + ionian
    assert c_major(II) == D and c_major(II + triad) == D + minor
    assert c_major(V + seventh) == G + dom7
    assert (C + aeolian)(VI + triad) == Ab + major
    assert c_major.tonicize(V)(V + seventh) == D + dom7
    assert c_major.parallel(aeolian)(VI + triad) == Ab + major
    assert c_major(VII + seventh) == B + half_dim7
    assert list(c_major) == [C, D, E, F, G, A, B] and len(c_major) == 7 and F in c_major
    assert c_major.degree_of(F) == IV and c_major.degree_of(Fs) is None
    assert c_major.pitch(V, 4) == G[4]
    assert scale("A minor") == A + aeolian and scale("D dorian") == D + dorian
    # The pentatonic triad on I is C E A: rooted on C, read as Am.
    assert (C + major_pentatonic)(I + triad).notes == (A + minor).notes
    assert (C + major_pentatonic)(I + triad).root == C


def test_shared_notes_are_a_modulation() -> None:
    c_major, d_dorian = C + ionian, D + dorian
    assert c_major != d_dorian and c_major.collection == d_dorian.collection
    assert c_major.rotate(II) == d_dorian
    change = c_major.modulation_to(G + ionian)
    assert change.tonic_motion == P5.interval_class
    assert change.left == PitchClassSet([F]) and change.entered == PitchClassSet([Fs])
    assert c_major.modulation_to(d_dorian).left == PitchClassSet(system=NoteNames)
    pivots = c_major.pivot_chords(G + ionian, [triad])
    assert (VI + triad, II + triad, A + minor) in pivots
    assert {s(x) for x in c_major.collection.scales()} == {s(x) for x in c_major.rotations}


def test_degrees_and_numerals() -> None:
    assert II + 2 == IV and V - II == 3 and V - 1 == IV
    assert Degree(1) == I and Degree.from_index(4) == V and V.ordinal == 5 and V.index == 4
    numeral = II + seventh
    assert numeral == RomanNumeral(II, seventh) and numeral.degrees == [II, IV, VI, Degree(8)]
    assert (numeral + 3).root == V
    assert StepShape.stack(3, 2) == triad and quartal.steps == [0, 3, 6]
    assert s(II + seventh) == "II7"


def test_chords_in_keys() -> None:
    c_major = C + ionian
    dm7 = (D + min7).in_key(c_major)
    assert dm7.is_diatonic and dm7.symbol == "ii7"
    flat_six = (Ab + major).in_key(c_major)
    assert flat_six.symbol == "♭VI" and not flat_six.is_diatonic
    assert [t.symbol for t in flat_six.tones] == ["♭6", "1", "♭3"]
    assert flat_six.notes_out_of_key == PitchClassSet([Eb, Ab]) and flat_six.notes_in_key == PitchClassSet([C])
    e7 = (E + dom7).in_key(c_major)
    assert [t.symbol for t in e7.tones] == ["3", "♯5", "7", "2"] and e7.symbol == "III7"
    assert [t.in_key for t in e7.tones] == [True, False, True, True]
    assert e7.tones[1].alteration == interval("A1").interval_class
    # The three moves between keys.
    am = (A + minor).in_key(c_major)
    assert am.reread(G + ionian).symbol == "ii" and am.reread(G + ionian).chord == am.chord
    assert (D + minor).in_key(c_major).transfer(Eb + ionian).chord == F + minor
    assert (C + major).in_key(c_major).transfer(C + aeolian).chord == C + minor
    assert flat_six.transfer(G + ionian).chord == Eb + major
    assert e7.snapped().chord == E + min7
    assert e7.diatonic_part().chord.notes == PitchClassSet([E, B, D])
    numeral = dm7.numeral
    assert numeral is not None and c_major(numeral) == dm7.chord


def test_placing_chords_out_of_key() -> None:
    c_major = C + ionian
    best = c_major.place(Eb, triad)[0]
    assert best.chord == Eb + major and best.change.kind == "borrowed" and best.context == C + aeolian
    applied = c_major.place(E, major)[0]
    assert applied.change.kind == "tonicized" and applied.change.degree == VI
    assert c_major.place(D, dom7)[0].change.kind == "tonicized"
    assert c_major.place(D, maj7)[0].change.kind == "modulated"
    assert c_major.place([D], triad)[0].change.kind == "key"
    assert ContextPolicy.standard().parallel_modes[0] == (aeolian, 1.0)
    only_aeolian = ContextPolicy(
        parallel_modes=[(aeolian, 1.0)],
        tonicizations=[],
        tonicization_function=V,
        modulations=[],
        note_outside_key=3.0,
        note_changed=0.25,
    )
    assert {p.change.kind for p in c_major.place(Eb, triad, only_aeolian)} == {"borrowed"}


def test_maps_and_moves() -> None:
    c = C + major
    assert L(c) == E + minor and P(c) == C + minor and R(c) == A + minor
    assert (L @ P)(c) == Ab + major
    assert T(M3)(c) == E + major and (T(M3) @ T(m3))(c) == G + major
    assert s(reflect(C, G)((G + dom7).notes)) == "Dø7/Fm6"
    assert reflect(C, G)(c).notes == (C + minor).notes
    assert AffineMap.identity(NoteNames)(c) == c
    assert c.notes.maps_to((E + minor).notes) == [reflect(E, G)]
    path = ChordMove.shortest_path(c.notes, (Ab + major).notes, [P, L, R])
    assert path is not None and [m.name for m in path] == ["parallel", "leading_tone_exchange"]
    with pytest.raises(MoveError):
        P(C + dim7)
    hexatonic = ChordMove.neo_riemannian(major, minor)
    assert hexatonic[2](c) == A + minor
    swap_root_and_fifth = ChordMove.contextual_reflection(0, 2, major)
    assert swap_root_and_fifth(c).notes == (C + minor).notes
    assert ChordMove.from_map(T(M2))(c) == D + major


def test_symmetry() -> None:
    twelve = [PitchClass(k, Edo12) for k in (0, 4, 8)]
    augmented_twelve = PitchClassSet(twelve)
    assert augmented_twelve.is_symmetric and len(augmented_twelve.transpositions_fixing()) == 3
    # In note names an augmented triad is not symmetric: C E G♯ up a third is E G♯ B♯.
    assert not (C + augmented).notes.is_symmetric
    assert (C + major).notes.normal_form(reflections=True) == (C + minor).notes.normal_form(reflections=True)
    assert (C + major).notes.normal_form() != (C + minor).notes.normal_form()
    assert len((C + diminished).notes.stabilizer()) == 2


def test_voicing_and_midi() -> None:
    request = VoicingRequest(
        4,
        C[3],
        C[6],
        max_span=1900.0,
        role_weights=tertian_role_weights(),
        low_limits=standard_low_limits(),
    )
    first = (C + major).voice(request)
    assert first.notes <= (C + major).notes and len(first) == 4
    second = (A + minor).voice(request, previous=first)
    assert second.notes <= (A + minor).notes
    inverted = (C + major).voice(request, bass=1)
    assert inverted.bass is not None and inverted.bass.pitch_class == E
    over_e = ((C + major) / E).voice(request)
    assert over_e.bass is not None and over_e.bass.pitch_class == E
    assert first.midi == [p.midi for p in first]
    with pytest.raises(VoicingError):
        (C + major).voice(VoicingRequest(6, C[4], D[4]))
    voicing = Voicing([E[4], C[4], G[3]])
    assert voicing.pitches == [G[3], C[4], E[4]] and voicing.as_slash_chord(C + major) == (C + major) / G
    assert MidiMapping.twelve_tone().notes(voicing)[0].number == 55
    # Quarter-comma meantone sends E4 a few cents below its 12-TET key.
    meantone = MidiMapping(C[4], 60, LinearTuning.meantone(696.578))
    assert meantone.note(E[4]).number == 64 and -14 < meantone.note(E[4]).bend_cents < -13


def test_tunings() -> None:
    twelve = LinearTuning.twelve_tone()
    assert twelve.cents(M3) == 400 and twelve.cents(C[4]) == 4800 and twelve.cents(E) == 400
    assert abs(LinearTuning.just(Ji5).cents(Interval("5/4", Ji5)) - 386.31) < 0.01
    assert LinearTuning.equal_division(Edo12).cents(IntervalClass(7, Edo12).simple) == 700
    table = TableTuning(twelve, {E: 386.31})
    # E4 is four octaves and a just major third above C0.
    assert table.cents(E[4]) == pytest.approx(4 * 1200 + 386.31)
    with pytest.raises(TypeError):
        table.cents(M3)  # type: ignore[arg-type]
    leading = (C + major).notes.voice_leading_to((A + minor).notes)
    assert leading.total == 200


def test_equal_divisions_and_fourier() -> None:
    diatonic = PitchClassSet.maximally_even(7, 5, Edo12)
    assert diatonic == PitchClassSet([PitchClass(k, Edo12) for k in (0, 2, 4, 5, 7, 9, 11)])
    coefficients = fourier(diatonic)
    assert max(coefficients[1:], key=lambda c: c.magnitude).index == 5
    on_fifths = circle_view(diatonic, 7)
    assert abs((on_fifths.centroid[0] ** 2 + on_fifths.centroid[1] ** 2) ** 0.5 - coefficients[5].magnitude / 7) < 1e-9
    with pytest.raises(TypeError):
        fourier((C + major).notes)  # type: ignore[type-var]
    times_seven = AffineMap.multiplication(7, Edo12)
    assert times_seven(PitchClass(1, Edo12)) == PitchClass(7, Edo12)
    with pytest.raises(TheoryError):
        AffineMap.multiplication(2, Edo12)


def test_temperaments_cross_systems() -> None:
    to_twelve = Temperament.note_names_to(Edo12, 7)
    assert to_twelve(C) == to_twelve(note("B#"))
    assert to_twelve(Cs) == to_twelve(Db)
    assert to_twelve(C + major) == PitchClass(0, Edo12) + ChordShape([IntervalClass(k, Edo12) for k in (0, 4, 7)])
    to_thirty_one = Temperament.note_names_to(Edo31, 18)
    assert to_thirty_one(Cs) != to_thirty_one(Db)
    meantone = Temperament.meantone()
    assert meantone.identifies(Interval("81/80", Ji5), Interval("1", Ji5))
    assert meantone(Interval("5/4", Ji5)) == M3
    patent = Temperament.nearest_steps(Ji5, Edo12)
    assert (to_twelve @ meantone).matrix == patent.matrix
    with pytest.raises(TypeError):
        meantone @ to_twelve  # type: ignore[operator]
    assert to_twelve((C + ionian)) == PitchClass(0, Edo12) + Mode(
        [Interval(k, Edo12) for k in (0, 2, 4, 5, 7, 9, 11)]
    )
    with pytest.raises(TheoryError):
        Temperament([[1, 1]], NoteNames, Edo12)


def test_spelling_midi_in_a_key() -> None:
    assert (C + ionian).spell(63) == pitch("Eb4")
    assert (F + ionian).spell(61) == pitch("Db4")
    assert (E + ionian).spell(68) == pitch("G#4")
    assert (C + ionian).spellings(61)[:2] == [pitch("C#4"), pitch("Db4")]
    with pytest.raises(TypeError):
        (PitchClass(0, Edo12) + Mode([Interval(0, Edo12)])).spell(60)  # type: ignore[misc]


def test_collections_and_sets() -> None:
    c_e_g = PitchClassSet([C, E, G])
    assert c_e_g <= PitchClassSet([C, E, G, B]) and not c_e_g < c_e_g
    assert c_e_g | B == (C + maj7).notes and c_e_g - E == PitchClassSet([C, G])
    assert c_e_g + M3 == (E + major).notes and c_e_g - M3 == (Ab + major).notes
    assert list(c_e_g) == [C, E, G] and len(c_e_g) == 3 and Gs not in c_e_g
    assert Scale.from_collection(D, (C + ionian).collection) == D + dorian
    assert {s(x) for x in PitchClassSet([C, E, G, Bb]).readings()} == {"C7"}
    assert (C + harmonic_minor).mode.name == "harmonic minor"
    assert Mode(dorian.intervals) == dorian and ionian.rotate(II) == dorian


def test_errors_are_values_errors() -> None:
    assert issubclass(ParseError, TheoryError) and issubclass(TheoryError, ValueError)
    with pytest.raises(ParseError):
        chord("H7")
    with pytest.raises(ParseError):
        scale("C nonsense")
    with pytest.raises(TheoryError):
        Mode([M3, P5])
