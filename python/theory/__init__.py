"""Music theory as a typed algebra: the Python interface to theory-engine.

Every value is generic in its system: ``Pitch[NoteNames]``, ``Chord[Edo12]``. Values of one system
combine with operators (``C + M3``, ``C + major``, ``c_major(II + triad)``); values of different
systems meet only through a ``Temperament``.

The short names defined here (C, Eb, M3, II, triad, major, dorian, P, L, R, ...) are note names,
the music-friendly layer. Other systems build their values from their class:
``PitchClass(4, Edo12)``, ``Interval("5/4", Ji5)``. Every name maps to one operation of the Rust
engine; nothing here reimplements one.
"""

from typing import Final

from . import _native
from ._native import (
    AffineMap,
    Chord,
    ChordInKey,
    ChordMove,
    ChordShape,
    CircleView,
    ContextChange,
    ContextPolicy,
    Degree,
    Edo12,
    Edo19,
    Edo24,
    Edo31,
    Edo53,
    EqualDivision,
    FourierCoefficient,
    Interval,
    IntervalClass,
    Ji5,
    Ji7,
    JustIntonation,
    LinearTuning,
    MidiMapping,
    MidiNote,
    Mode,
    Modulation,
    MoveError,
    NoteNames,
    ParseError,
    Pitch,
    PitchClass,
    PitchClassSet,
    Placement,
    RomanNumeral,
    Scale,
    SlashChord,
    StepShape,
    System,
    TableTuning,
    Temperament,
    TheoryError,
    ToneInKey,
    VoiceLeading,
    Voicing,
    VoicingError,
    VoicingRequest,
    VoicingWeights,
    circle_view,
    fourier,
)

#: A scale's notes with its tonic forgotten (the same type as a chord's notes).
Collection = PitchClassSet

# ------------------------------------------------------------------ reading note names


def note(text: str) -> PitchClass[NoteNames]:
    """A note name: ``note("Eb")``, ``note("F#")``, ``note("B♭")``."""
    return PitchClass(text, NoteNames)


def pitch(text: str) -> Pitch[NoteNames]:
    """A pitch with its octave: ``pitch("C4")``, ``pitch("Eb5")``."""
    return Pitch(text, NoteNames)


def interval(text: str) -> Interval[NoteNames]:
    """An interval by quality and number: ``interval("M3")``, ``interval("-P5")``,
    ``interval("AA4")``."""
    return Interval(text, NoteNames)


def chord(text: str) -> Chord[NoteNames]:
    """A chord from its symbol: ``chord("Am7")``, ``chord("Bbmaj7")``, ``chord("F#m7b5")``."""
    return _native.parse_chord(text)


def slash_chord(text: str) -> SlashChord[NoteNames]:
    """A chord over a bass: ``slash_chord("C/E")``. Without a slash, the chord over its root."""
    return _native.parse_slash_chord(text)


def scale(text: str) -> Scale[NoteNames]:
    """A scale from its name: ``scale("C major")``, ``scale("A minor")``, ``scale("D dorian")``."""
    return _native.parse_scale(text)


# ------------------------------------------------------------------ notes

C: Final = note("C")
D: Final = note("D")
E: Final = note("E")
F: Final = note("F")
G: Final = note("G")
A: Final = note("A")
B: Final = note("B")
Cs: Final = note("C#")
Ds: Final = note("D#")
Es: Final = note("E#")
Fs: Final = note("F#")
Gs: Final = note("G#")
As: Final = note("A#")
Bs: Final = note("B#")
Cb: Final = note("Cb")
Db: Final = note("Db")
Eb: Final = note("Eb")
Fb: Final = note("Fb")
Gb: Final = note("Gb")
Ab: Final = note("Ab")
Bb: Final = note("Bb")

# ------------------------------------------------------------------ intervals

P1: Final = interval("P1")
A1: Final = interval("A1")
d2: Final = interval("d2")
m2: Final = interval("m2")
M2: Final = interval("M2")
A2: Final = interval("A2")
d3: Final = interval("d3")
m3: Final = interval("m3")
M3: Final = interval("M3")
A3: Final = interval("A3")
d4: Final = interval("d4")
P4: Final = interval("P4")
A4: Final = interval("A4")
d5: Final = interval("d5")
P5: Final = interval("P5")
A5: Final = interval("A5")
d6: Final = interval("d6")
m6: Final = interval("m6")
M6: Final = interval("M6")
A6: Final = interval("A6")
d7: Final = interval("d7")
m7: Final = interval("m7")
M7: Final = interval("M7")
A7: Final = interval("A7")
d8: Final = interval("d8")
P8: Final = interval("P8")
m9: Final = interval("m9")
M9: Final = interval("M9")
A9: Final = interval("A9")
P11: Final = interval("P11")
A11: Final = interval("A11")
m13: Final = interval("m13")
M13: Final = interval("M13")

# ------------------------------------------------------------------ degrees and step shapes

I: Final = Degree(1)
II: Final = Degree(2)
III: Final = Degree(3)
IV: Final = Degree(4)
V: Final = Degree(5)
VI: Final = Degree(6)
VII: Final = Degree(7)

_steps = _native.note_names_step_shapes()
#: Steps 0, 2, 4: every other degree (a tertian triad in a seven-note scale).
triad: Final = _steps["triad"]
#: Steps 0, 2, 4, 6.
seventh: Final = _steps["seventh_chord"]
#: Steps 0, 2, 4, 6, 8.
ninth: Final = _steps["ninth_chord"]
#: Steps 0, 3, 6: stacked fourths in a seven-note scale.
quartal: Final = _steps["quartal_triad"]

# ------------------------------------------------------------------ chord shapes

_shapes = _native.note_names_chord_shapes()
major: Final = _shapes["major_triad"]
minor: Final = _shapes["minor_triad"]
diminished: Final = _shapes["diminished_triad"]
augmented: Final = _shapes["augmented_triad"]
sus2: Final = _shapes["suspended_second"]
sus4: Final = _shapes["suspended_fourth"]
dom7: Final = _shapes["dominant_seventh"]
maj7: Final = _shapes["major_seventh"]
min7: Final = _shapes["minor_seventh"]
half_dim7: Final = _shapes["half_diminished_seventh"]
dim7: Final = _shapes["diminished_seventh"]
min_maj7: Final = _shapes["minor_major_seventh"]
maj6: Final = _shapes["major_sixth"]
min6: Final = _shapes["minor_sixth"]
dom9: Final = _shapes["dominant_ninth"]
maj9: Final = _shapes["major_ninth"]
min9: Final = _shapes["minor_ninth"]
add9: Final = _shapes["added_ninth"]

# ------------------------------------------------------------------ modes

_modes = _native.note_names_modes()
ionian: Final = _modes["ionian"]
dorian: Final = _modes["dorian"]
phrygian: Final = _modes["phrygian"]
lydian: Final = _modes["lydian"]
mixolydian: Final = _modes["mixolydian"]
aeolian: Final = _modes["aeolian"]
locrian: Final = _modes["locrian"]
harmonic_minor: Final = _modes["harmonic minor"]
melodic_minor: Final = _modes["melodic minor"]
major_pentatonic: Final = _modes["major pentatonic"]

# ------------------------------------------------------------------ maps and moves

_parallel, _leading_tone_exchange, _relative = _native.note_names_neo_riemannian()
#: Parallel: C major and C minor (fixes the root and fifth).
P: Final = _parallel
#: Leading-tone exchange: C major and E minor (fixes the third and fifth of a major triad).
L: Final = _leading_tone_exchange
#: Relative: C major and A minor (fixes the root and third of a major triad).
R: Final = _relative


def T[S: System](interval: Interval[S] | IntervalClass[S]) -> AffineMap[S]:
    """Transposition: ``T(M3)(C + major)`` is E major."""
    return AffineMap.transposition(interval)


def reflect[S: System](a: PitchClass[S], b: PitchClass[S]) -> AffineMap[S]:
    """The reflection that swaps a and b (set theory's inversion): negative harmony in C is
    ``reflect(C, G)``."""
    return AffineMap.reflection(a, b)


# ------------------------------------------------------------------ voicing defaults


def tertian_role_weights() -> list[float]:
    """Role weights for tertian chords: third and root first, the fifth last."""
    return _native.tertian_role_weights()


def standard_low_limits() -> list[tuple[float, float]]:
    """Low interval limits for note names in 12-TET: no intervals smaller than a fifth below C2,
    or than a minor third below C3."""
    return _native.standard_low_limits()


__all__ = [
    "A",
    "A1",
    "A11",
    "A2",
    "A3",
    "A4",
    "A5",
    "A6",
    "A7",
    "A9",
    "AffineMap",
    "Ab",
    "As",
    "B",
    "Bb",
    "Bs",
    "C",
    "Cb",
    "Chord",
    "ChordInKey",
    "ChordMove",
    "ChordShape",
    "CircleView",
    "Collection",
    "ContextChange",
    "ContextPolicy",
    "Cs",
    "D",
    "Db",
    "Degree",
    "Ds",
    "E",
    "Eb",
    "Edo12",
    "Edo19",
    "Edo24",
    "Edo31",
    "Edo53",
    "EqualDivision",
    "Es",
    "F",
    "Fb",
    "FourierCoefficient",
    "Fs",
    "G",
    "Gb",
    "Gs",
    "I",
    "II",
    "III",
    "IV",
    "Interval",
    "IntervalClass",
    "Ji5",
    "Ji7",
    "JustIntonation",
    "L",
    "LinearTuning",
    "M13",
    "M2",
    "M3",
    "M6",
    "M7",
    "M9",
    "MidiMapping",
    "MidiNote",
    "Mode",
    "Modulation",
    "MoveError",
    "NoteNames",
    "P",
    "P1",
    "P11",
    "P4",
    "P5",
    "P8",
    "ParseError",
    "Pitch",
    "PitchClass",
    "PitchClassSet",
    "Placement",
    "R",
    "RomanNumeral",
    "Scale",
    "SlashChord",
    "StepShape",
    "System",
    "T",
    "TableTuning",
    "Temperament",
    "TheoryError",
    "ToneInKey",
    "V",
    "VI",
    "VII",
    "VoiceLeading",
    "Voicing",
    "VoicingError",
    "VoicingRequest",
    "VoicingWeights",
    "add9",
    "aeolian",
    "augmented",
    "chord",
    "circle_view",
    "d2",
    "d3",
    "d4",
    "d5",
    "d6",
    "d7",
    "d8",
    "dim7",
    "diminished",
    "dom7",
    "dom9",
    "dorian",
    "fourier",
    "half_dim7",
    "harmonic_minor",
    "interval",
    "ionian",
    "locrian",
    "lydian",
    "m13",
    "m2",
    "m3",
    "m6",
    "m7",
    "m9",
    "maj6",
    "maj7",
    "maj9",
    "major",
    "major_pentatonic",
    "melodic_minor",
    "min6",
    "min7",
    "min9",
    "min_maj7",
    "minor",
    "mixolydian",
    "ninth",
    "note",
    "phrygian",
    "pitch",
    "quartal",
    "reflect",
    "scale",
    "seventh",
    "slash_chord",
    "standard_low_limits",
    "sus2",
    "sus4",
    "tertian_role_weights",
    "triad",
]
