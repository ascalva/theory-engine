# theory (Python)

The Python interface to theory-engine. It renames and parses; every operation is the Rust one.
The classes are generic in their system, the way the Rust types are: `Pitch[NoteNames]` in Python
is `Pitch<NoteNames>` in Rust, and mixing systems is a `TypeError` at run time and an error for
mypy.

The short names (C, Eb, M3, II, triad, major, dorian, P, L, R) are note names. The examples below
run as tests.

## Notes, intervals and chords

```pycon
>>> from theory import *
>>> C + M3
E
>>> C[4] + M3
E4
>>> pitch("E4") - pitch("C4")
M3
>>> C + major
C
>>> A + min7 == C + maj6
False
>>> (A + min7).notes == (C + maj6).notes
True
>>> (C + maj6).notes
{C E G A}
>>> print((C + maj6).notes)
Am7/C6
>>> (C + major).inversions
[C, C/E, C/G]
>>> (C + major) / E
C/E

```

C6 and Am7 are different chords with one set of notes: a chord keeps its root. `print` shows every
reading of a set; `repr` shows its notes. `/` binds tighter than `+`, so write `(C + major) / E`.

## Scales are maps

```pycon
>>> c_major = C + ionian
>>> c_major(II)
D
>>> c_major(II + triad)
Dm
>>> c_major(V + seventh)
G7
>>> c_major.tonicize(V)(V + seventh)
D7
>>> c_major.parallel(aeolian)(VI + triad)
A♭
>>> c_major.collection == (D + dorian).collection
True
>>> c_major == D + dorian
False
>>> c_major.rotate(II)
D dorian
>>> c_major.modulation_to(G + ionian)
Modulation(tonic_motion=P5, kept={C D E G A B}, left={F}, entered={F♯})

```

C ionian and D dorian share their notes but stay different scales, so the move between them is a
modulation the engine can name.

## Chords in keys

```pycon
>>> flat_six = (Ab + major).in_key(c_major)
>>> flat_six.symbol
'♭VI'
>>> [tone.symbol for tone in flat_six.tones]
['♭6', '1', '♭3']
>>> flat_six.notes_out_of_key
{E♭ A♭}
>>> (A + minor).in_key(c_major).reread(G + ionian).symbol
'ii'
>>> (D + minor).in_key(c_major).transfer(Eb + ionian).chord
Fm
>>> (E + dom7).in_key(c_major).snapped().chord
Em7

```

`reread` keeps the notes and changes the labels; `transfer` keeps the degrees; `snapped` and
`diatonic_part` project onto the key.

## Moves and placement

```pycon
>>> L(C + major), P(C + major), R(C + major)
(Em, Cm, Am)
>>> (L @ P)(C + major)
A♭
>>> print(reflect(C, G)((G + dom7).notes))
Dø7/Fm6
>>> T(M3)(C + major)
E
>>> best = c_major.place(Eb, triad)[0]
>>> best.chord, best.change, best.context
(E♭, ContextChange(borrowed), C aeolian)
>>> c_major.place(D, dom7)[0].change
ContextChange(tonicized V)

```

`@` composes (the right-hand map first). `reflect(a, b)` is set theory's inversion; the name keeps
it apart from chord inversions.

## Voicing and MIDI

```pycon
>>> request = VoicingRequest(4, C[3], C[6], max_span=1900.0, role_weights=tertian_role_weights())
>>> first = (C + major).voice(request)
>>> first, first.midi
([C3 E3 G3 C4], [48, 52, 55, 60])
>>> (A + minor).voice(request, previous=first)
[C3 E3 A3 C4]
>>> c_major.spell(63), (E + ionian).spell(68)
(E♭4, G♯4)

```

Spans and centers are in cents; the tuning defaults to 12-TET for note names.

## Other systems

```pycon
>>> PitchClass(4, Edo12) + IntervalClass(3, Edo12)
<Edo12 7>
>>> Interval("5/4", Ji5) + Interval("6/5", Ji5)
<Ji5 3/2>
>>> C + IntervalClass(4, Edo12)
Traceback (most recent call last):
TypeError: a value of NoteNames met a value of Edo12: values from different systems combine only through a Temperament
>>> to_twelve = Temperament.note_names_to(Edo12, 7)
>>> to_twelve(Cs) == to_twelve(Db)
True
>>> to_thirty_one = Temperament.note_names_to(Edo31, 18)
>>> to_thirty_one(Cs) == to_thirty_one(Db)
False
>>> Temperament.meantone().kernel
[<Ji5 80/81>]

```

The systems are NoteNames, Edo12, Edo19, Edo24, Edo31, Edo53, Ji5 and Ji7. Each is a class, and
values take it as a type parameter. `fourier`, `circle_view` and `PitchClassSet.maximally_even`
work in the equal divisions.

## Building and testing

The package builds with maturin in a uv environment, with Python 3.14 and Rust (from Homebrew's
rustup here, so put `/opt/homebrew/opt/rustup/bin` on PATH):

```bash
uv venv .env --python 3.14
uv pip install --python .env/bin/python maturin pytest mypy
VIRTUAL_ENV=$PWD/.env .env/bin/maturin develop --uv
.env/bin/python -m pytest
```

`maturin develop --release` builds an optimized module, which the voicing solver notices.

The tests cover these examples, the worked examples in `tests/test_examples.py`, randomized laws
in three systems, and the types: `mypy --strict` on the package and on `tests/typing_examples.py`
(which also holds mistakes mypy must reject), and `stubtest` to check that the stubs match the
native module.
