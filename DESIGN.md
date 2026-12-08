# theory-engine: design

Dec 8, 2026

## What it is

A library that treats music theory as algebra. Pitches, intervals, chords, scales, scale degrees,
transformations, tunings and temperaments are typed values with operators, and the operators obey
laws that the tests check. Geometry (lattices, the line of fifths, the Tonnetz, voice-leading
distance, Fourier) is a second way of looking at the same values.

The core assumes as little as possible. It has no built-in 12 notes, 7-note scales, octaves,
tertian chords or letter names. Those come from systems and vocabularies built on top of it.

## Decisions so far

From the owner:

- A generalized theory engine first. The chord instrument that started this comes later and uses it.
- Objects and operators that form an algebra, typed so that musical nonsense does not compile.
  Geometry is the secondary view.
- Rust core. An informal project: this document stands in for a process.
- Minimize assumptions; design and build generically.
- Solvers (harmonize, reharmonize, voice, analyze) belong to writing mode. Live play is causal and
  never looks ahead.
- Scales that share their notes, such as C ionian and D dorian, must stay related: moving between
  them is a modulation, and the engine has to be able to say so.
- The Rust core names intervals and engine primitives explicitly. The Python interface abstracts
  them into music-friendly names.
- Chords keep a root, the way scales keep a tonic; inversions follow from that.
- MIDI in and out. Like the Orchid, a MIDI keyboard selects the root and the computer keyboard
  changes the chord type on the fly. The solver produces a chord with a given spread and number of
  notes in a given key, and a root outside the key is read as a modulation or another change of
  context that lets the chord exist.
- A chord can move from one key to another, and it identifies which of its notes are in the key
  and which are not ("the chord should be able to self identify the notes in key and not in key in
  its metadata").
- The live app sits in the middle of a session: the controller's MIDI goes through it, and its MIDI
  goes on to the DAW or instrument.
- The Python interface is built now, and it "should be object oriented and well typed".

Proposals (defaults until the owner says otherwise):

- Work is committed to main in small steps, each with passing tests.
- No dependencies in the core crate; the live app is a separate crate (`live/`) with midir and
  crossterm.
- When a chord does not fit the key, the cheapest context wins, with costs in a policy (data).
  Follow mode adopts modulations as the new key; borrowing and applied chords leave it alone.
- Each new chord restrikes every note, common tones included.
- The Python classes are generic in the system and cover eight systems; only note names get short
  names.

## Principles

1. Four kinds of values. Points are absolute (a pitch, a pitch class, a scale degree). Vectors are
   relative (an interval, an interval class, a count of scale steps). Shapes are vectors not yet
   placed (a chord shape, a mode, a scale step shape). Maps send values to values (a scale, a
   transposition, a tuning, a temperament).
2. Point + vector = point. Point − point = vector. Vectors add, subtract and scale by integers.
   Point + shape = a placed object (chord, scale, Roman numeral). Point + point does not compile.
3. Forget implicitly, never invent. An interval acts on pitch classes by forgetting its octave.
   Going the other way (choosing an octave, a spelling, a just ratio) always takes an explicit
   argument or a solver.
4. Every operation is defined once. A theory chooses and weights operations; it never redefines
   them. The Python layer renames; it never reimplements.
5. The system is part of the type. `Pitch<NoteNames>` and `Pitch<EqualDivision<12>>` are different
   types, and crossing between them takes a `Temperament`.
6. Laws are tests. Each algebraic claim in this document has a randomized test.
7. Geometry is a view. Every view sends values into a space with a distance, and transposition and
   reflection act there without changing distances, so geometry never contradicts the algebra.
8. Partial operations return `Option` or `Result`. Reading a chord back as a Roman numeral, or
   giving tone roles to a symmetric chord, can fail.
9. Interpretations are listed, not chosen. When notes allow several readings (tonics, roots,
   spellings), the engine returns all of them; picking one is a solver's job or the player's.

## Naming

Rust names say what a thing is: `MAJOR_THIRD`, `E_FLAT`, `major_triad()`, `dominant_seventh()`,
`ScaleDegree::from_ordinal(5)`, `reflection(a, b)`, `contextual_reflection(i, j, genus)`,
`minimal_voice_leading`. Two choices are deliberate:

- "Reflection" for the set-theory inversion p ↦ a + (b − p), so it cannot be confused with a chord
  inversion (which note is in the bass).
- Scale degrees are built with `from_ordinal(n)` (musicians' numbering, 1 is the tonic) or
  `from_index(k)` (steps above the tonic, 0 is the tonic). They print as Roman numerals.

Display and parsing use the system's notation (M3, C♯4, E♭, Dø7), so values read as music when
printed.

## The algebra

### Coordinates

Every interval group in the core is ℤ^r, stored as a `LatticeVector` of `MAX_RANK = 8` integers
(the unused coordinates stay zero). Eight covers just intonation up to the 19-limit. Homomorphisms
between groups are `IntegerMatrix` values, and kernels (the intervals a map sends to zero) come from
a column Hermite reduction.

### Systems

A system fixes what the coordinates mean:

- its rank r;
- its period, the interval that defines equivalence, written as m steps along one coordinate axis.
  Coordinates are chosen so the period lies on an axis; any period can be put there by an integer
  change of basis. m = 0 means the system has no equivalence;
- its size, a linear measure of intervals that is positive on the period. Size numbers the periods
  (octave numbers) and lifts a class into the first period. It is letter steps for note names,
  cents for just intonation and steps for equal divisions;
- optionally a notation for parsing and printing.

Built in:

| System | Coordinates | Period | Size | Notation |
|---|---|---|---|---|
| `NoteNames` | (fifths, octaves) | (0, 1) | letter steps | C♯4, E♭, M3, A4, d5 |
| `EqualDivision<N>` | (steps) | N steps | steps | step numbers |
| `JustIntonation<R>` | exponents of the first R primes | prime 2 | cents | ratios |

`NoteNames` is the meantone lattice: 5-limit just intonation with 81/80 identified. Its explicit
constructors are `interval(Quality::Major, 3)` and `note(Letter::E, -1)`. `EqualDivision<N>` does not
say which interval it divides; that is the tuning's job, so 13 steps of a tritave (Bohlen–Pierce) is
`EqualDivision<13>` with a tritave tuning. Anyone can add a system by implementing the `System` trait.

### Pitch objects

|                  | Vector             | Point           |
|------------------|--------------------|-----------------|
| with period      | `Interval<S>`      | `Pitch<S>`      |
| period forgotten | `IntervalClass<S>` | `PitchClass<S>` |

- `Interval ± Interval`, `−Interval`, `n * Interval`, and the same for classes.
- `Pitch + Interval → Pitch`, `Pitch − Pitch → Interval`, `Pitch − Interval → Pitch`.
- `PitchClass ± IntervalClass → PitchClass`, `PitchClass − PitchClass → IntervalClass`.
- An `Interval` may act on a `PitchClass` (it forgets its period). An `IntervalClass` may not act on
  a `Pitch`.
- `.interval_class()` and `.pitch_class()` forget the period. `IntervalClass::in_first_period()` and
  `PitchClass::in_period(n)` choose it explicitly.

### Tunings

A tuning maps pitches to cents. It is separate from the system.

- `LinearTuning<S>`: a homomorphism, given as cents per coordinate. 12-TET, any meantone, any equal
  division and just intonation (cents per prime) are all linear. Only linear tunings can measure an
  interval by itself.
- `TableTuning<S>`: cents per pitch class plus a period, with a linear fallback for classes it does
  not list. This covers well temperaments and imported scales. A table measures pitches, not
  intervals, because the size of an interval depends on where it is played; the types say so.

### Temperaments

`Temperament<A, B>` is a homomorphism from A's intervals to B's, given by an integer matrix. It is
checked when built: A's period must land on a multiple of B's period. It maps intervals, pitches,
classes, chords and scales. `kernel()` lists what it identifies:

- `JustIntonation<3> → NoteNames` (meantone): 81/80.
- `NoteNames → EqualDivision<12>`: twelve fifths minus seven octaves, the gap between B♯ and C.
- `NoteNames → EqualDivision<31>`: only a very large interval, so C♯ and D♭ stay apart.

Composition is multiplication: (note names → 12) * (just → note names) is the map that sends each
prime to its nearest number of steps in 12.

### Shapes and placed objects

- `ChordShape<S>`: interval classes above a root, in order. The order gives tone roles. A shape
  need not contain the unison (rootless shapes).
- `Chord<S>`: a root and a shape. See the next section for the levels below and above it.
- `Mode<S>`: intervals above a tonic, within one period, starting at the unison and increasing.
- `Scale<S>`: a tonic and a mode, read as a map from degrees to notes.
- `Collection<S>`: a scale with its tonic forgotten (the same type as `Chord`). C ionian and D dorian
  have equal collections, and `rotated_to` moves from one to the other. As scales they stay distinct
  values, because that move changes every note's degree (D is the second degree of C ionian and the
  first of D dorian). If they were one value, the modulation between them would be the identity and
  could not be written.
- `ScaleDegree`: a point in ℤ. In an n-note scale, index k + n is index k one period up. Scale steps
  are plain integers.
- `ScaleStepShape`: scale steps above a degree. A triad is steps (0, 2, 4) in any scale; in a
  pentatonic scale those same steps give a different chord, by design.
- `RomanNumeral`: a step shape placed on a degree. It belongs to no key until a scale realizes it.

Operations:

- `pc + chord_shape → Chord`, `pc + mode → Scale`, `degree + n → ScaleDegree`,
  `degree + step_shape → RomanNumeral`.
- `chord ± interval`: transposition. `chord | pc`, `chord & chord`, `chord − pc`: add a tone, common
  tones, omit a tone.
- `scale.note_at(degree)`, `scale.chord_of(&numeral)` (realization; `apply` does the same).
- `scale.roman_numeral_of(&chord, shapes) → Option<RomanNumeral>` (the pullback).
- `scale.tonicized_at(degree, &mode)`: the scale for applied chords. The dominant seventh of the
  dominant is `c_major.tonicized_at(fifth, &ionian()).chord_of(&(fifth + seventh_chord()))`.
- Borrowing is realizing the same numeral in another scale with the same tonic:
  `c_major.parallel(&aeolian()).chord_of(&(sixth + triad()))` is A♭.

### Chords, inversions and voicings

A chord has four levels, each forgetting something about the one above:

| Level | Example | Forgets |
|---|---|---|
| `Voicing<S>` | C3 G3 E4 C5 | (pitches with octaves; doublings allowed) |
| `SlashChord<S>` | C/E | octaves and spacing, keeping the bass |
| `Chord<S>` | C6, Am7 | the bass, keeping the root |
| `PitchClassSet<S>` | {C E G A} | the root |

C6 and Am7 are different chords with one set of notes. C, C/E and C/G are three slash chords over one
chord: an inversion is a slash chord whose bass is a chord tone (`inversion()` gives its role), and
C/D is a slash chord whose bass is not. `chord.inversion(k)` puts role k in the bass;
`voicing.as_slash_chord(&chord)` reads a voicing back. `readings_of(set, shapes)` lists every rooted
reading of a set (Am7 and C6), because the root of a bare set is an interpretation.

Inversions are used in three places: the voicing solver takes the bass role as a constraint (or
leaves it free, so smooth motion picks inversions for a good bass line); slash chords print as C/E;
and placement keeps chords rooted, so the numeral on a degree stays the root even when its notes
read differently (I of C major pentatonic is C E A, rooted on C, read as Am).

Maps act at every level. Transposition moves the root with the notes. A reflection moves the root to
the image of the root (a reflected major triad sits on its dual root, Riemann's view); re-read the
notes for the conventional root. Contextual moves re-read their result with a family of shapes, so
`neo_riemannian(major, minor)` sends C major to C minor rooted on C.

### Voicing

`voice_chord(chord, bass_role, request, previous, tuning)` returns the voicing with the lowest cost
among those that satisfy the request: note count, lowest and highest pitch, the widest span, and
low interval limits (data, such as no thirds below C3). The cost adds the weight of roles left out,
motion from the previous voicing, distance from a register center and distance from a preferred
span. It voices one chord at a time and never looks ahead, so it runs live.

### MIDI

`MidiMapping` ties one pitch to one note number and measures the rest with a tuning; cents between
note numbers come back as a pitch bend, so microtonal systems can drive synths that take per-note
bends. Input is the other direction and needs a choice: a MIDI number is a 12-TET pitch, and naming
it means unwrapping the circle of fifths back onto the line. `spellings_of_midi_note(n, key)` lists
the spellings nearest first to the key's center on the line of fifths (E♭ in C major, D♭ over C♯ in
F major).

### Placing a chord in a key

`place_chord(key, roots, request, policy)` puts a requested chord in the key: either the chord the
key builds on the root's degree (`OnDegree`), or an exact shape (`WithShape`). When it does not fit,
the candidates are the parallel modes (borrowing), the degrees tonicized as dominants (applied
chords) and nearby keys (modulation). Each comes back with a cost, cheapest first; the costs are in
the `ContextPolicy`. With the default policy, E♭ in C major borrows from C aeolian (♭III), E major is
the dominant of the sixth degree (V/vi), D7 is V7/V, and Dmaj7 modulates to D major.

### A chord in a key

`chord.in_key(&key)` reads a chord in a key (`ChordInKey`). Every tone carries:

- its role in the chord (root, third, ninth: the extensions are roles);
- the key's degree it is written on: the degree whose note is nearest by the system's size, which
  for note names is the degree with the same letter. A tie goes to the degree above, so the note
  reads as a lowered degree;
- its alteration from that degree's note: zero when the tone is in the key, a flat or a sharp (or
  any other interval) when it is not.

So a chord says which notes are in the key (`in_key()`, `out_of_key()`, `is_diatonic()`), and a
diatonic chord has a numeral (`numeral()`, the root's degree and each tone's steps above it). In
C major, A♭ is ♭VI with degrees ♭6, 1 and ♭3, and E7 is III7 with degrees 3, ♯5, 7 and 2.
Alterations belong to the key and extensions to the chord, so they are separate fields.

Moving a chord to another key can mean three different things, and each is its own operation:

- `reread(&key)`: the same notes with new labels. This is the cast: Am is vi in C and ii in G.
  Nothing is dropped; a note outside the new key becomes an altered degree.
- `transfer(&key)`: the same degrees and alterations, realized in the other key. ii in C is ii
  (Fm) in E♭, I in C ionian is i in C aeolian, and ♭VI in C is ♭VI (E♭) in G.
- `snapped()` and `diatonic_part()`: projections onto the key. Snapping moves each altered tone to
  its degree's note (E7 in C snaps to Em7); the diatonic part drops altered tones. Both lose
  information, so they never happen implicitly, and applying either twice changes nothing more.

The laws: re-reading keeps the chord and round-trips; transferring keeps every label and
round-trips; transposing a chord and its key together keeps every label; a diatonic chord's numeral
rebuilds it.

### Modulation

A key is a pair: a collection and a tonic in it. Every change of key combines three moves:

- `rotated_to(degree)`: same notes, new tonic (C ionian to D dorian, C major to A minor).
- `+ interval`: same mode, new notes (C ionian to G ionian trades F for F♯).
- `parallel(&mode)`: same tonic, new mode (C ionian to C aeolian).

`modulation_between(from, to)` reports the tonic's motion and the notes kept, left and entered.
`pivot_chords(from, to, shapes)` lists the chords both scales contain, with their numeral in each:
from C major to G major, A minor is on the sixth degree of one and the second of the other.
`rotations()` lists every scale on a scale's collection, and `scales_on_collection(collection)`
lists every possible tonic for a set of notes, because from the notes alone the tonic is an
interpretation.

### Transformations

- `AffineMap<S>`: maps on pitch classes of the form x ↦ Lx + c, where L preserves the period and is
  a bijection on classes. Transpositions (`transposition(i)`), reflections (`reflection(a, b)` swaps
  a and b: p ↦ a + (b − p)) and multiplications (`AffineMap::multiplication(7)` in
  `EqualDivision<12>` turns the chromatic circle into the circle of fifths). Composition is `*`.
  They act on pitch classes, chords and scales.
- `ChordMove<S>`: maps that depend on the chord, and can fail. `tone_roles(chord, genus)` finds the
  single transposed or reflected copy of a genus shape that equals the chord and returns its tones
  in order. It fails when there is none, or more than one (a symmetric chord).
  `contextual_reflection(i, j, genus)` reflects about the tones in roles i and j.
  `neo_riemannian(genus)` gives parallel, leading-tone exchange and relative as
  `contextual_reflection` with roles (0, 2), (1, 2) and (0, 1), so the same three definitions work
  on note names, on any `EqualDivision<N>` and on the just-intonation Tonnetz.

Every map implements one trait, `Apply<X>`, so applying anything reads the same way:
`scale.apply(numeral)`, `temperament.apply(&chord)`, `moves.relative.apply(&chord)`.

### Symmetry

`stabilizer` (the transpositions and reflections that fix a set) and `normal_form(chord,
Equivalence)` are computed from the set itself. A transposition that fixes a finite set must move one
chosen note onto another note of the set, and a reflection that fixes it must send that note to one
of them, so there are finitely many candidates in any system. Messiaen's modes are the sets with a
nontrivial transposition in their stabilizer. In `NoteNames` an augmented triad has none (C E G♯
moves up a major third to E G♯ B♯); in `EqualDivision<12>` it has two.

## Geometry (views)

- Coordinates: every value's lattice point (`coordinates()`). `NoteNames` classes sit on the line of
  fifths; `JustIntonation<3>` classes sit on the Tonnetz (exponents of 3 and 5).
- Tuned position: cents from a tuning. Classes sit on a circle the size of the period.
- `minimal_voice_leading`: the smallest total motion between two chords under a tuning,
  octave-free, with doubling when the chords differ in size.
- `fourier_coefficients`: for `EqualDivision<N>`, the DFT of a chord's indicator. Magnitudes do not
  change under transposition or reflection.
- `maximally_even_set(size, mode_index)` (Clough–Douthett) for `EqualDivision<N>`. The mode index
  steps through the diatonic modes in order of brightness, and the same function makes Euclidean
  rhythms.
- Dualities, each a second way to compute the same thing:
  - Circle pictures are the Fourier view. Drawn on the circle whose neighbours are k steps apart
    (`circle_view`), a set's centre of mass is its k-th Fourier coefficient divided by its size: on
    the circle of fifths that is diatonicity and the direction of the key. On the Fourier side,
    transposition is a rotation, and interval content is the squared magnitudes.
  - The Tonnetz and its dual. Notes as points with triads as triangles, or triads as points with
    P, L and R as edges. `shortest_move_sequence` finds the fewest moves between two chords, a
    shortest path in the dual.
  - Transpositions and reflections against P, L and R (Lewin): the two groups commute, so every
    motion between triads has a global description (`affine_maps_between`) and a contextual one
    (`shortest_move_sequence`). C major to E minor is one leading-tone exchange, and also the
    reflection that swaps E and G.
  - The line of fifths against the circle of fifths: tempering wraps the line into the circle, and
    spelling unwraps it, which is how MIDI input gets note names.
- Keys: a key sits over its collection. Rotation moves along one collection; transposition and
  parallel change move between collections, and the distance between two collections is their
  voice-leading distance (C to G major is one semitone; C ionian to D dorian is zero).

## Live (`theory-live`)

The instrument (`live/src/lib.rs`) has no I/O; `main.rs` connects it to MIDI ports and the
terminal.

- A MIDI key picks the root. Its note number is spelled in the current key (the nearest spelling on
  the line of fifths), and every spelling is offered to `place_chord`.
- The computer keyboard picks the chord kind: a step shape built by the key on the root's degree
  (triad, seventh, ninth, quartal), or a fixed quality (maj, m7, ø7, sus4, add9, ...). It also sets
  the note count, the spread, the bass (free or an inversion), the octave, the tonic and the mode.
- The cheapest placement wins. Follow mode adopts a modulation as the new key; borrowed and applied
  chords leave the key alone. The status line shows the chord, its numeral and its context.
- Each chord is voiced from the previous one with `voice_chord` (no lookahead). When the notes do
  not fit the spread, the spread widens an octave at a time rather than fall silent.

It sits in the middle of a session (controller, then `theory-live`, then the DAW or instrument):

- every message that is not a note passes through unchanged: pedals, pitch bend, knobs, clock,
  SysEx;
- chords go out on the channel the root was played on;
- a split point makes the keys from it up pass straight through, for a melody over the chords;
- bypass passes every note through;
- output goes to a virtual port named "theory-engine" (or a named port), and `--virtual-input`
  takes input from other software instead of a controller.

The DAW should take its input from "theory-engine" and not from the controller, or it hears both.

## Python interface

The `theory` package in `python/` (PyO3 0.30 and maturin, Python 3.14). It is object oriented and
typed, as the owner asked, and it renames and parses without reimplementing: every method calls
the Rust operation of the same meaning.

- Values are generic in their system, as in Rust. `Pitch[NoteNames]` is `Pitch<NoteNames>`. Each
  Python class holds an enum with one variant per system and matches on it to reach the concrete
  Rust type. The systems are listed once (`with_systems!` in `python/src/systems.rs`); the enums,
  the dispatch and the system classes come from that list.
- The systems offered: NoteNames; Edo12, Edo19, Edo24, Edo31 and Edo53; Ji5 and Ji7. Each is a
  class (a subclass of `System`, through the families `EqualDivision` and `JustIntonation`) and is
  passed where a value needs one: `PitchClass(4, Edo12)`, `Interval("5/4", Ji5)`. Values of
  different systems raise `TypeError` when they meet; a `Temperament` crosses between systems.
- Operators: `+` and `-` as in Rust (point + vector, point − point, placing shapes and modes),
  `*` by integers, `|`, `&` and `-` on sets and chords, `/` for a chord over a bass (C/E), `@` to
  compose maps and moves (right-hand first), calls to apply a map (`scale(II + triad)`,
  `L(chord)`, `temperament(x)`), and `C[4]` for the pitch C4.
- Errors are `TheoryError` (a `ValueError`) and its subclasses `ParseError`, `MoveError` and
  `VoicingError`.
- Short names for note names: notes C to B with sharps and flats (Cs, Eb); intervals P1 to M13;
  degrees I to VII; step shapes triad, seventh, ninth, quartal; chord shapes major, minor,
  diminished, augmented, sus2, sus4, dom7, maj7, min7, half_dim7, dim7, min_maj7, maj6, min6,
  dom9, maj9, min9, add9; modes ionian to locrian, harmonic_minor, melodic_minor,
  major_pentatonic; moves P, L and R; maps T(interval) and reflect(a, b); readers note, pitch,
  interval, chord, slash_chord and scale.
- Three changes from the earlier proposal. `reflect(a, b)` replaces `inv(a, b)`, for the reason
  the Rust name is reflection. Chord shapes are spelled out (major, min7) because `m7` is already
  the minor seventh interval and `min` would hide Python's builtin under `from theory import *`.
  `note()` reads pitch classes and `pitch()` reads pitches.
- Defaults appear only where a call needs a value it was not given, and each is a definition
  rather than a guess: a missing tuning is the system's own (12-TET for note names, N equal steps
  of 1200 cents, pure primes), `place` without a policy uses the note-name vocabulary's standard
  policy, and `tonicize(degree)` without a mode keeps the scale's mode.
- Types: hand-written stubs (`theory/_native.pyi`) declare the generic classes. Tests run
  `mypy --strict` on the package and on typing examples that use `assert_type` and include
  mistakes mypy must reject, and mypy's `stubtest` checks the stubs against the compiled module.
  mypy does not check a bound on the type of `self`, so the operations that exist only for equal
  divisions are free functions (`fourier`, `circle_view`), where it does.
- Tests: worked examples, randomized laws through the bindings in three systems, and the package
  README, which runs as a doctest.

## Later layers

Recorded so the core leaves room for them. None of these is built yet.

- Measures: roughness and harmonicity from a tuning and a timbre (pm-engine's modal tables can supply
  partials), stability ladders, attraction, motion, distance from home, expectedness from a corpus,
  phrase structure.
- Lenses: a theory as data (contexts, allowed moves, constraints, weights), written by hand or
  fitted to a corpus.
- Writing-mode solvers: spell, analyze, harmonize, reharmonize, voice, check counterpoint, generate
  along a tension curve. Each returns several answers.
- Live subset: causal operations only (gesture to chord through a lens, greedy voicing with a
  register pull).
- Time: onsets and durations are another point and vector pair. Cyclic time is `EqualDivision<N>`,
  so maximally even rhythms and their Fourier view come free.
- Run-time systems (Scala files), checked at run time instead of compile time.

## Rust layout

```
src/
  lib.rs, prelude.rs, error.rs
  lattice.rs               LatticeVector (ℤ^MAX_RANK), IntegerMatrix, kernel
  system.rs                System trait; class representatives, lifting, period numbers
  systems/                 note_names.rs, equal_division.rs, just_intonation.rs
  pitch.rs                 Interval, IntervalClass, Pitch, PitchClass and their operators
  tuning.rs                Tuning, LinearTuning, TableTuning
  temper.rs                Temperament<A, B>
  chord.rs                 ChordShape, PitchClassSet (Collection), Chord, SlashChord, readings_of
  chord_in_key.rs          ChordInKey, ToneInKey, place_in_key: degrees, alterations, moving keys
  scale.rs                 Mode, Scale, ScaleDegree, ScaleStepShape, RomanNumeral; modulation
  voicing.rs               Voicing, VoicingRequest, voice_chord, voice_slash_chord
  midi.rs                  MidiMapping, MidiNote
  context.rs               ChordRequest, ContextPolicy, place_chord
  transform.rs             Apply, AffineMap, ChordMove, tone_roles, contextual_reflection, neo_riemannian
  symmetry.rs              stabilizers, normal forms
  geometry.rs              voice leading, Fourier, maximally even sets
  vocab/note_names.rs      intervals, notes, chords, modes, step_shapes; chord symbols
tests/
  laws.rs                  randomized laws
  examples.rs              worked examples
  machinery.rs             MIDI, spelling, voicing, placement, circle views
live/                      the live app (midir, crossterm); the instrument logic is in lib.rs
python/                    the Python package: PyO3 bindings (src/), the `theory` package with
                           its stubs (theory/), tests (tests/); its own Cargo workspace
```

No dependencies. A chord prints as its symbols when the vocabulary has any (`{}`), or always as its
notes (`{:#}`). The prelude holds the core; vocabularies are imported on purpose, for example
`use theory_engine::vocab::note_names::{chords::*, intervals::*, modes::*, notes::*, step_shapes::*}`.

## Open questions

1. The project name; theory-engine is a placeholder.
2. The Python names: built from the proposal with the three changes listed there, and not yet
   reviewed by the owner.
3. Live details: whether common tones should hold instead of restriking, MPE output for microtonal
   systems, and noticing a controller plugged in after the app starts.
