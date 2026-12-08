"""Checked by mypy --strict (see test_typing.py), and importable at run time.

`assert_type` lines check what the type checker infers. Lines ending in `# type: ignore[...]` must
be errors: with --warn-unused-ignores, mypy reports any of them that type-checks.
"""

from typing import assert_type

from theory import (
    II,
    III,
    IV,
    VI,
    V,
    A,
    C,
    D,
    E,
    G,
    M3,
    P5,
    Chord,
    ChordInKey,
    ChordMove,
    Degree,
    Edo12,
    Interval,
    IntervalClass,
    Ji5,
    LinearTuning,
    Mode,
    NoteNames,
    P,
    Pitch,
    PitchClass,
    PitchClassSet,
    RomanNumeral,
    Scale,
    SlashChord,
    Temperament,
    VoicingRequest,
    Voicing,
    aeolian,
    chord,
    dom7,
    ionian,
    major,
    min7,
    minor,
    reflect,
    scale,
    seventh,
    triad,
)
from theory import (
    AffineMap,
    T,
    fourier,
)


def note_names() -> None:
    assert_type(C, PitchClass[NoteNames])
    assert_type(M3, Interval[NoteNames])
    assert_type(C + M3, PitchClass[NoteNames])
    assert_type(C[4], Pitch[NoteNames])
    assert_type(C[4] + M3, Pitch[NoteNames])
    assert_type(E[4] - C[4], Interval[NoteNames])
    assert_type(E - C, IntervalClass[NoteNames])
    assert_type(M3 + P5, Interval[NoteNames])
    assert_type(M3 + P5.interval_class, IntervalClass[NoteNames])
    assert_type(C + major, Chord[NoteNames])
    assert_type(C + ionian, Scale[NoteNames])
    assert_type((C + major).notes, PitchClassSet[NoteNames])
    assert_type((C + major) / E, SlashChord[NoteNames])
    assert_type(M3.semitones, int)
    assert_type(C[4].midi, int)


def scales_and_numerals() -> None:
    c_major = C + ionian
    assert_type(II + triad, RomanNumeral)
    assert_type(II + 2, Degree)
    assert_type(V - II, int)
    assert_type(c_major(II), PitchClass[NoteNames])
    assert_type(c_major(II + triad), Chord[NoteNames])
    assert_type(c_major.tonicize(V)(V + seventh), Chord[NoteNames])
    assert_type(c_major.parallel(aeolian), Scale[NoteNames])
    assert_type(scale("D dorian").mode, Mode[NoteNames])
    in_key = chord("Dm7").in_key(c_major)
    assert_type(in_key, ChordInKey[NoteNames])
    assert_type(in_key.symbol, str)
    assert_type(in_key.numeral, RomanNumeral | None)
    assert_type(c_major.spell(61), Pitch[NoteNames])
    assert_type([p.chord for p in c_major.place(E, triad)], list[Chord[NoteNames]])
    assert_type(III, Degree)
    assert_type(IV + VI.index, Degree)


def maps_and_moves() -> None:
    assert_type(P, ChordMove[NoteNames])
    assert_type(P(C + major), Chord[NoteNames])
    assert_type(P((C + major).notes), PitchClassSet[NoteNames])
    assert_type(T(M3), AffineMap[NoteNames])
    assert_type(T(M3) @ T(P5), AffineMap[NoteNames])
    assert_type(T(M3) @ P, ChordMove[NoteNames])
    assert_type(reflect(C, G)(G + dom7), Chord[NoteNames])
    assert_type(reflect(C, G)(C + ionian), Scale[NoteNames])


def other_systems() -> None:
    step = PitchClass(4, Edo12)
    assert_type(step, PitchClass[Edo12])
    assert_type(step + IntervalClass(3, Edo12), PitchClass[Edo12])
    assert_type(Interval("5/4", Ji5), Interval[Ji5])
    to_twelve = Temperament.note_names_to(Edo12, 7)
    assert_type(to_twelve, Temperament[NoteNames, Edo12])
    assert_type(to_twelve(C + major), Chord[Edo12])
    assert_type(to_twelve @ Temperament.meantone(), Temperament[Ji5, Edo12])
    assert_type(Temperament.meantone().kernel, list[Interval[Ji5]])
    assert_type(fourier(PitchClassSet.maximally_even(7, 5, Edo12))[0].magnitude, float)
    assert_type(LinearTuning.equal_division(Edo12), LinearTuning[Edo12])


def voicing() -> None:
    request = VoicingRequest(4, C[3], C[5], max_span=1200.0)
    assert_type(request, VoicingRequest[NoteNames])
    voiced = (A + min7).voice(request, bass=1)
    assert_type(voiced, Voicing[NoteNames])
    assert_type(voiced.midi, list[int])
    assert_type((D + minor).voice(request, previous=voiced).bass, Pitch[NoteNames] | None)


def mistakes() -> None:
    twelve = PitchClass(0, Edo12)
    C + IntervalClass(4, Edo12)  # type: ignore[arg-type]
    twelve + M3  # type: ignore[operator]
    C + C  # type: ignore[operator]
    C[4] + C[4]  # type: ignore[operator]
    (C + major).in_key(PitchClass(0, Edo12) + Mode([Interval(0, Edo12)]))  # type: ignore[arg-type]
    PitchClass(0, Edo12).__getitem__(4).midi  # type: ignore[misc]
    Temperament.meantone()(C)  # type: ignore[arg-type]
    fourier((C + major).notes)  # type: ignore[type-var]
    PitchClassSet.maximally_even(7, 5, NoteNames)  # type: ignore[type-var]
