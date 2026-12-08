# theory-engine

Music theory as a typed algebra. Pitches, intervals, chords, scales, degrees, transformations,
tunings and temperaments are values with operators, and randomized tests check the laws those
operators obey. Geometry (the line of fifths, the Tonnetz, voice-leading distance, Fourier) is a
second view of the same values. The core assumes no particular tuning, scale size or chord type;
note names, equal divisions and just intonation are systems built on it.

Names in the Rust code are explicit. Short musical names (M3, Am7, II) belong to the Python
interface in `python/`.

```rust
use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{chords::*, modes::*, notes::*, step_shapes::*};
use theory_engine::vocab::note_names::neo_riemannian_moves;

let c_major = C + ionian();
let second = ScaleDegree::from_ordinal(2);
assert_eq!(c_major.chord_of(&(second + triad())), D + minor_triad());
assert_eq!(c_major.rotated_to(second), D + dorian()); // same notes, new tonic
assert_eq!(c_major.collection(), (D + dorian()).collection());

let moves = neo_riemannian_moves();
let hexatonic_step = moves.leading_tone_exchange * moves.parallel;
assert_eq!(hexatonic_step.apply(&(C + major_triad())).unwrap(), A_FLAT + major_triad());
```

## Python

The `theory` package wraps the engine with short names and generic classes (`Chord[NoteNames]`,
`Chord[Edo12]`), type stubs, and the same operators:

```python
from theory import *

c_major = C + ionian
c_major(II + triad)                       # Dm: a scale maps numerals to chords
c_major.tonicize(V)(V + seventh)          # D7
(Ab + major).in_key(c_major).symbol       # '♭VI'
(L @ P)(C + major)                        # A♭
```

`python/README.md` has the tour and the build steps.

## Live

`theory-live` plays chords from a MIDI keyboard: a key picks the root, the computer keyboard picks
the chord, and chords go out on a virtual MIDI port named "theory-engine" for any synth or DAW.
Connect the controller first, then:

```bash
cargo run --release -p theory-live
```

`--list` shows the ports, `--input NAME` and `--output NAME` pick them, `--virtual-input` takes
input from other software instead of a controller. Keys:

| Keys | Does |
|---|---|
| 1 2 3 4 | triad, seventh, ninth, quartal chord built by the key on the root's degree |
| q w e r t y u i o p a s d f g | maj, min, 7, maj7, m7, ø7, dim, o7, sus4, sus2, aug, 6, m6, 9, add9 |
| z x | fewer or more notes |
| c v | narrower or wider spread |
| b | bass: free, root, first, second, third inversion |
| n m | octave down or up |
| k, then a key | set the tonic |
| j | next mode |
| h | follow modulations (adopt the new key) |
| l | latch |
| ; then a key | split: from that key up, notes pass through as a melody |
| ' | no split |
| 0 | bypass: every note passes through |
| space, esc | all notes off, quit |

A root outside the key is placed in the nearest context that holds its chord: borrowed from a
parallel mode, read as an applied dominant, or a modulation. The status line says which.

It is meant to sit between the controller and the DAW. Everything that is not a note (pedals, pitch
bend, knobs, clock, SysEx) passes through unchanged, and chords keep the channel they were played
on. In the DAW, take the track's input from "theory-engine" rather than from the controller, or
you will hear both.

DESIGN.md has the model, the decisions so far and the open questions.

```bash
cargo test --workspace
```

Rust comes from Homebrew's rustup here; its tools live in `/opt/homebrew/opt/rustup/bin`.
