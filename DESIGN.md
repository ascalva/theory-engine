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

Proposals (defaults until the owner says otherwise):

- Work is committed to main in small steps, each with passing tests.
- A chord is its notes: C6 and Am7 are the same value. Function belongs to the Roman numeral in a
  key, not to the chord.
- No dependencies in the core crate.

## Principles

1. Four kinds of values. Points are absolute (a pitch, a pitch class, a scale degree). Vectors are
   relative (an interval, an interval class, a count of scale steps). Shapes are vectors not yet
   placed (a chord quality, a mode, a stack of scale steps). Maps send values to values (a scale, a
   transposition, a tuning, a temperament).
2. Point + vector = point. Point − point = vector. Vectors add, subtract and scale by integers.
   Point + shape = a placed object (chord, scale, Roman numeral). Point + point does not compile.
3. Forget implicitly, never invent. An interval acts on pitch classes by forgetting its octave.
   Going the other way (choosing an octave, a spelling, a just ratio) always takes an explicit
   argument or a solver.
4. Every operation is defined once. A theory chooses and weights operations; it never redefines
   them.
5. The system is part of the type. `Pitch<Names>` and `Pitch<Equal<12>>` are different types, and
   crossing between them takes a `Temper` map.
6. Laws are tests. Each algebraic claim in this document has a randomized test.
7. Geometry is a view. Every view sends values into a space with a distance, and transposition and
   inversion act there without changing distances, so geometry never contradicts the algebra.
8. Partial operations return `Option` or `Result`. Reading a chord back as a Roman numeral, or
   giving tone roles to a symmetric chord, can fail.
9. Interpretations are listed, not chosen. When notes allow several readings (tonics, roots,
   spellings), the engine returns all of them; picking one is a solver's job or the player's.

## The algebra

### Coordinates

Every interval group in the core is ℤ^r, stored as a fixed array of `MAX_RANK = 8` integers (the
unused coordinates stay zero). Eight covers just intonation up to the 19-limit. Homomorphisms
between groups are integer matrices, and kernels (the intervals a map sends to zero) come from a
column Hermite reduction.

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
| `Names` | (fifths, octaves) | (0, 1) | letter steps | C♯4, E♭, M3, A4, d5 |
| `Equal<N>` | (steps) | N steps | steps | step numbers |
| `Ji<R>` | exponents of the first R primes | prime 2 | cents | ratios |

`Names` is the meantone lattice: 5-limit just intonation with 81/80 identified. `Equal<N>` does not
say which interval it divides; that is the tuning's job, so 13 steps of a tritave (Bohlen–Pierce) is
`Equal<13>` with a tritave tuning. Anyone can add a system by implementing the `System` trait.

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
- `.class()` forgets the period. `IntervalClass::lift()` and `PitchClass::at(n)` choose it
  explicitly.

### Tunings

A tuning maps pitches to cents. It is separate from the system.

- `Linear<S>`: a homomorphism, given as cents per coordinate. 12-TET, any meantone, any EDO and just
  intonation (cents per prime) are all linear. Only linear tunings can measure an interval by
  itself.
- `Table<S>`: cents per pitch class plus a period, with a linear fallback for classes it does not
  list. This covers well temperaments and imported scales. A table measures pitches, not
  intervals, because the size of an interval depends on where it is played; the types say so.

### Temperaments

`Temper<A, B>` is a homomorphism from A's intervals to B's, given by an integer matrix. It is checked
when built: A's period must land on a multiple of B's period. It maps intervals, pitches, classes,
chords and scales. `kernel()` lists what it identifies:

- `Ji<3> → Names` (meantone): 81/80.
- `Names → Equal<12>`: twelve fifths minus seven octaves, the gap between B♯ and C.
- `Names → Equal<31>`: only a very large interval, so C♯ and D♭ stay apart.

Composition is multiplication: `(Names → Equal<12>) * (Ji<3> → Names)` is `Ji<3> → Equal<12>`.

### Shapes and placed objects

- `Shape<S>`: interval classes above a reference point, in order. The order gives tone roles.
- `Chord<S>`: a set of pitch classes. Its identity is its notes; names are derived.
- `Mode<S>`: intervals within one period, starting at the unison and increasing in size.
- `Scale<S>`: a tonic and a mode, read as a map from degrees to notes.
- `Collection<S>`: a scale with its tonic forgotten (the same type as `Chord`). C ionian and D dorian
  have equal collections, and `rotate` moves from one to the other. As scales they stay distinct
  values, because that move changes every note's degree (D is II in C ionian and I in D dorian). If
  they were one value, the modulation between them would be the identity and could not be written.
- `Degree`: a point in ℤ. In an n-note scale, degree d + n is degree d one period up. Scale steps
  are plain integers.
- `StepShape`: scale steps above a degree. A triad is steps (0, 2, 4) in any scale; in a pentatonic
  scale those same steps give a different chord, by design.
- `Numeral`: a step shape placed on a degree. It belongs to no key until a scale realizes it.

Operations:

- `pc + shape → Chord`, `pc + mode → Scale`, `degree + n → Degree`, `degree + step_shape → Numeral`.
- `chord ± interval`: transposition. `chord | pc`, `chord & chord`, `chord − pc`: add a tone, common
  tones, omit a tone.
- `scale.apply(degree) → PitchClass`, `scale.apply(numeral) → Chord` (realization).
- `scale.analyze(chord, shapes) → Option<Numeral>` (the pullback).
- `scale.rotate(degree)`: the mode that starts there. `scale.tonicize(degree, mode)`: the scale for
  applied chords, so V7/V is `cmaj.tonicize(V, &ionian()).apply(V + seventh())`.
- Borrowing is realizing the same numeral in another scale with the same tonic:
  `(C + aeolian()).apply(VI + triad())` is A♭.

### Modulation

A key is a pair: a collection and a tonic in it. Every change of key combines three moves:

- `rotate(degree)`: same notes, new tonic (C ionian to D dorian, C major to A minor).
- `+ interval`: same mode, new notes (C ionian to G ionian trades F for F♯).
- `parallel(mode)`: same tonic, new mode (C ionian to C aeolian).

`modulation(from, to)` reports the tonic's motion and the notes kept, left and entered.
`pivots(from, to, shapes)` lists the chords both scales contain, with their numeral in each: from C
major to G major, Am is vi and ii. `relatives()` lists every scale on a scale's collection, and
`readings(collection)` lists every possible tonic for a set of notes, because from the notes alone
the tonic is an interpretation.

### Transformations

- `Affine<S>`: maps on pitch classes of the form x ↦ Lx + c, where L preserves the period and is
  a bijection on classes. Translations, inversions (`inv(a, b)` swaps a and b: p ↦ a + (b − p))
  and multiplications such as ×7 in `Equal<12>`, which turns the chromatic circle into the circle
  of fifths. Composition is `*`. They act on pitch classes, chords and scales.
- `Move<S>`: maps that depend on the chord, and can fail. `roles(chord, genus)` finds the single
  translated or inverted copy of a genus shape that equals the chord and returns its tones in
  order. It fails when there is none, or more than one (a symmetric chord). `contextual(i, j,
  genus)` inverts about the tones in roles i and j. P, L and R are `contextual(0, 2)`, `(1, 2)` and
  `(0, 1)` on a system's major-triad genus, so the same three definitions work on note names, on
  any `Equal<N>` and on the just-intonation Tonnetz.

Every map implements one trait, `Apply<X>`, so applying anything reads the same way:
`scale.apply(II + triad())`, `temper.apply(&chord)`, `l.apply(&chord)`.

### Symmetry

Stabilizers (the translations and inversions that fix a set) and normal forms are computed from the
set itself. A translation that fixes a finite set must move one chosen note onto another note of the
set, and an inversion that fixes it must send that note to one of them, so there are finitely many
candidates in any system. Messiaen's modes are the sets with a nontrivial translation in their
stabilizer. In `Names` an augmented triad has none (C E G♯ moves up a major third to E G♯ B♯); in
`Equal<12>` it has two.

## Geometry (views)

- Coordinates: every value's lattice point. `Names` classes sit on the line of fifths; `Ji<3>`
  classes sit on the Tonnetz (exponents of 3 and 5).
- Tuned position: cents from a tuning. Classes sit on a circle the size of the period.
- Voice-leading distance: the smallest total motion between two chords under a tuning, octave-free,
  with doubling when the target has fewer notes.
- Fourier: for `Equal<N>`, the DFT of a chord's indicator. Magnitudes do not change under
  translation or inversion.
- Maximally even sets (Clough–Douthett) for `Equal<N>`. The index r steps through the diatonic
  modes in order of brightness, and the same function makes Euclidean rhythms.
- Keys: a key sits over its collection. Rotation moves along one collection; transposition and
  parallel change move between collections, and the distance between two collections is their
  voice-leading distance (C to G major is one semitone; C ionian to D dorian is zero).

## Later layers

Recorded so the core leaves room for them. None of these is in the first build.

- Measures: roughness and harmonicity from a tuning and a timbre (pm-engine's modal tables can supply
  partials), stability ladders, attraction, motion, distance from home, expectedness from a corpus,
  phrase structure.
- Lenses: a theory as data (contexts, allowed moves, constraints, weights), written by hand or
  fitted to a corpus.
- Writing-mode solvers: spell, analyze, harmonize, reharmonize, voice, check counterpoint, generate
  along a tension curve. Each returns several answers.
- Live subset: causal operations only (gesture to chord through a lens, greedy voicing with a
  register pull).
- Voicings: multisets of pitches, and voice leading in pitch space.
- Time: onsets and durations are another point and vector pair. Cyclic time is `Equal<N>`, so
  maximally even rhythms and their Fourier view come free.
- Run-time systems (Scala files), checked at run time instead of compile time.
- Python bindings (PyO3) with typed stubs.

## Rust layout

```
src/
  lib.rs, prelude.rs, error.rs
  lattice.rs      Vector (ℤ^MAX_RANK), Matrix, kernel
  system.rs       System trait; reduce, lift, period numbers
  systems/        names.rs, equal.rs, ji.rs
  pitch.rs        Interval, IntervalClass, Pitch, PitchClass and their operators
  tuning.rs       Tune, Linear, Table
  temper.rs       Temper<A, B>
  chord.rs        Shape, Chord
  scale.rs        Mode, Scale, Collection, Degree, StepShape, Numeral; readings, modulation, pivots
  transform.rs    Apply, Affine, Move, roles, contextual
  symmetry.rs     stabilizers, normal forms
  geometry.rs     voice leading, Fourier, maximally even sets
  vocab/names.rs  constants and shapes for note names; chord symbols; P, L, R
tests/
  laws.rs         randomized laws
  examples.rs     worked examples
```

No dependencies. A chord prints as its symbols when the vocabulary has any (`{}`), or always as its
notes (`{:#}`).

The vocabulary names intervals the way musicians write them (`m3`, `M3`, `d5`). In Rust a lowercase
constant in scope turns `let m3 = ...` into a pattern match against that constant, so local bindings
need other names.

## Open questions

1. The project name; theory-engine is a placeholder.
2. Chords and scales are treated differently today: a scale keeps its tonic and forgets it on
   request (`collection()`), while a chord has no root and lists every name its notes allow (C6 and
   Am7). Chords could mirror scales instead, keeping a root and forgetting it on request.
3. When to add the Python bindings.
