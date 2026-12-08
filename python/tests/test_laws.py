"""Randomized laws through the Python interface. The Rust tests check the algebra itself; these
check that the bindings carry it over unchanged, in more than one system."""

import cmath
import itertools
import math
import random
from collections.abc import Callable

from theory import (
    C,
    AffineMap,
    ChordMove,
    ChordShape,
    IntervalClass,
    fourier,
    locrian,
    Edo19,
    Interval,
    Ji5,
    L,
    NoteNames,
    P,
    PitchClass,
    PitchClassSet,
    R,
    Degree,
    System,
    T,
    Temperament,
    Edo12,
    aeolian,
    augmented,
    dom7,
    dorian,
    half_dim7,
    harmonic_minor,
    ionian,
    lydian,
    maj7,
    major,
    melodic_minor,
    min7,
    minor,
    mixolydian,
    phrygian,
    reflect,
)

CASES = 200
SHAPES = [major, minor, dom7, maj7, min7, half_dim7, augmented]
MODES = [ionian, dorian, phrygian, lydian, mixolydian, aeolian, harmonic_minor, melodic_minor]


def note_name_pc(r: random.Random) -> PitchClass[NoteNames]:
    return PitchClass([r.randint(-10, 10), 0], NoteNames)


def note_name_interval(r: random.Random) -> Interval[NoteNames]:
    return Interval([r.randint(-8, 8), r.randint(-2, 2)], NoteNames)


def edo_pc(r: random.Random) -> PitchClass[Edo19]:
    return PitchClass(r.randint(0, 18), Edo19)


def edo_interval(r: random.Random) -> Interval[Edo19]:
    return Interval(r.randint(-40, 40), Edo19)


def ji_pc(r: random.Random) -> PitchClass[Ji5]:
    return PitchClass([0, r.randint(-3, 3), r.randint(-2, 2)], Ji5)


def ji_interval(r: random.Random) -> Interval[Ji5]:
    return Interval([r.randint(-3, 3), r.randint(-3, 3), r.randint(-2, 2)], Ji5)


def check_affine_space[S: System](
    pc: Callable[[random.Random], PitchClass[S]],
    interval: Callable[[random.Random], Interval[S]],
) -> None:
    r = random.Random(1)
    for _ in range(CASES):
        p, q = pc(r), pc(r)
        a, b, c = interval(r), interval(r), interval(r)
        assert (p + a) - a == p
        assert (p + a) - p == a.interval_class
        assert p + (q - p) == q
        assert (a + b) + c == a + (b + c)
        assert a + -a == Interval.zero(a.system)
        assert 2 * a == a + a
        pitch = p[r.randint(-1, 6)]
        assert (pitch + a) - pitch == a
        assert (pitch + a).pitch_class == p + a
        assert a.simple.interval_class == a.interval_class
        assert hash(p + a) == hash(PitchClass(list((p + a).coordinates), p.system))


def test_note_names_form_an_affine_space() -> None:
    check_affine_space(note_name_pc, note_name_interval)


def test_equal_divisions_form_an_affine_space() -> None:
    check_affine_space(edo_pc, edo_interval)


def test_just_intonation_forms_an_affine_space() -> None:
    check_affine_space(ji_pc, ji_interval)


def test_chords_and_scales_transpose_as_wholes() -> None:
    r = random.Random(2)
    for _ in range(CASES):
        root, i = note_name_pc(r), note_name_interval(r)
        chord = root + r.choice(SHAPES)
        assert (chord + i).notes == chord.notes + i
        assert (chord + i).root == chord.root + i
        assert [t + i for t in chord.tones] == (chord + i).tones
        key = note_name_pc(r) + r.choice(MODES)
        degree = Degree.from_index(r.randint(-7, 14))
        assert (key + i)(degree) == key(degree) + i
        assert key.rotate(degree).collection == key.collection
        assert key.rotate(degree).tonic == key(degree)
        for inversion in chord.inversions:
            assert inversion.chord == chord and inversion.bass in chord


def test_maps_compose_and_moves_are_involutions() -> None:
    r = random.Random(3)
    for _ in range(CASES):
        triad = note_name_pc(r) + r.choice([major, minor])
        for move in (P, L, R):
            assert move(move(triad)) == triad
        f = T(note_name_interval(r))
        g = reflect(note_name_pc(r), note_name_pc(r))
        notes = triad.notes
        assert (f @ g)(notes) == f(g(notes))
        assert (g @ g)(notes) == notes
        assert (L @ P)(triad) == L(P(triad))
        assert (f @ P)(triad) == f(P(triad))


def test_chords_move_between_keys() -> None:
    r = random.Random(4)
    for _ in range(CASES):
        k1 = note_name_pc(r) + r.choice(MODES)
        k2 = note_name_pc(r) + r.choice(MODES)
        c = (note_name_pc(r) + r.choice(SHAPES)).in_key(k1)
        assert c.reread(k2).chord == c.chord
        assert c.reread(k2).reread(k1) == c
        assert c.transfer(k2).transfer(k1) == c
        for tone in c.tones:
            assert k1(tone.degree) + tone.alteration == tone.note
            assert tone.in_key == (tone.note in k1)
        assert c.notes_in_key | c.notes_out_of_key == c.chord.notes
        assert c.snapped().is_diatonic and c.snapped().snapped() == c.snapped()
        numeral = c.numeral
        if c.is_diatonic:
            assert numeral is not None and k1(numeral) == c.chord


def test_temperaments_are_homomorphisms() -> None:
    r = random.Random(5)
    to_twelve = Temperament.note_names_to(Edo12, 7)
    for _ in range(CASES):
        a, b = note_name_interval(r), note_name_interval(r)
        assert to_twelve(a + b) == to_twelve(a) + to_twelve(b)
        p = note_name_pc(r)
        assert to_twelve(p + a) == to_twelve(p) + to_twelve(a)
        chord = p + r.choice(SHAPES)
        assert to_twelve(chord).notes == to_twelve(chord.notes)
    meantone = Temperament.meantone()
    assert to_twelve(meantone(Interval("81/80", Ji5))) == Interval.zero(Edo12)
    # A diminished second (C to D𝄫) is the same key in twelve.
    assert to_twelve(Interval("d2", NoteNames)) == Interval.zero(Edo12)


def test_equal_values_hash_equal() -> None:
    r = random.Random(6)
    for _ in range(CASES):
        p = note_name_pc(r)
        shape = r.choice(SHAPES)
        assert len({p + shape, p + shape}) == 1
        assert len({(p + shape).notes, PitchClassSet(list((p + shape).notes))}) == 1


def test_plr_and_t_i_are_dual_on_the_24_triads() -> None:
    """On the major and minor triads of Edo12, P, L and R generate a dihedral group of order 24
    that acts simply transitively and commutes with every transposition and reflection."""
    steps = [IntervalClass(k, Edo12) for k in range(12)]
    notes = [PitchClass(k, Edo12) for k in range(12)]
    major12 = ChordShape([steps[0], steps[4], steps[7]])
    minor12 = ChordShape([steps[0], steps[3], steps[7]])
    moves = ChordMove.neo_riemannian(major12, minor12)
    triads = [(n + shape).notes for n in notes for shape in (major12, minor12)]
    index = {t: k for k, t in enumerate(triads)}
    assert len(index) == 24

    def permutation(f: Callable[[PitchClassSet[Edo12]], PitchClassSet[Edo12]]) -> tuple[int, ...]:
        return tuple(index[f(t)] for t in triads)

    def compose(a: tuple[int, ...], b: tuple[int, ...]) -> tuple[int, ...]:
        return tuple(a[b[k]] for k in range(24))

    identity = tuple(range(24))
    generators = [permutation(m) for m in moves]
    group, frontier = {identity}, [identity]
    while frontier:
        found = [compose(g, h) for h in frontier for g in generators]
        frontier = [x for x in found if x not in group]
        group.update(frontier)
    assert len(group) == 24
    assert all(g[k] != k for g in group - {identity} for k in range(24))
    affine = [permutation(AffineMap.transposition(s)) for s in steps]
    affine += [permutation(AffineMap.reflection(notes[0], n)) for n in notes]
    assert len(set(affine)) == 24
    assert all(compose(a, g) == compose(g, a) for a in affine for g in group)


def test_fourier_magnitudes() -> None:
    """|F(k)|^2 is the transform of the interval function; among seven-note sets of Edo12 the
    twelve diatonic collections, and only they, reach |F(5)| = 2 + sqrt(3); maximally even sets
    of seven in twelve run locrian to lydian."""
    notes = [PitchClass(k, Edo12) for k in range(12)]
    r = random.Random(7)
    for _ in range(100):
        members = r.sample(range(12), r.randint(1, 9))
        magnitudes = [c.magnitude for c in fourier(PitchClassSet([notes[a] for a in members]))]
        for k, magnitude in enumerate(magnitudes):
            transform = sum(
                cmath.exp(-2j * math.pi * k * (a - b) / 12) for a in members for b in members
            )
            assert abs(magnitude**2 - transform) < 1e-9
    peak = 2 + math.sqrt(3)
    reaching = [
        members
        for members in itertools.combinations(range(12), 7)
        if abs(fourier(PitchClassSet([notes[a] for a in members]))[5].magnitude - peak) < 1e-9
    ]
    diatonic = PitchClassSet.maximally_even(7, 5, Edo12)
    assert {PitchClassSet([notes[a] for a in m]) for m in reaching} == {
        diatonic + IntervalClass(t, Edo12) for t in range(12)
    }
    modes = [locrian, phrygian, aeolian, dorian, mixolydian, ionian, lydian]
    to_twelve = Temperament.note_names_to(Edo12, 7)
    for m, mode in enumerate(modes):
        assert PitchClassSet.maximally_even(7, m, Edo12) == to_twelve((C + mode).collection)
