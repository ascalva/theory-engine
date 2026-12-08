# theory-engine

Music theory as a typed algebra. Pitches, intervals, chords, scales, degrees, transformations,
tunings and temperaments are values with operators, and randomized tests check the laws those
operators obey. Geometry (the line of fifths, the Tonnetz, voice-leading distance, Fourier) is a
second view of the same values. The core assumes no particular tuning, scale size or chord type;
note names, equal divisions and just intonation are systems built on it.

Names in the Rust code are explicit. Short musical names (M3, Am7, II) belong to the Python
interface.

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

DESIGN.md has the model, the decisions so far and the open questions.

```bash
cargo test
```

Rust comes from Homebrew's rustup here; its tools live in `/opt/homebrew/opt/rustup/bin`.
