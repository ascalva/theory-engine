# theory-engine

Music theory as a typed algebra. Pitches, intervals, chords, scales, degrees, transformations,
tunings and temperaments are values with operators, and randomized tests check the laws those
operators obey. Geometry (the line of fifths, the Tonnetz, voice-leading distance, Fourier) is a
second view of the same values. The core assumes no particular tuning, scale size or chord type;
note names, 12-TET and 5-limit just intonation are systems built on it.

```rust
use theory_engine::prelude::*;

let cmaj = C + ionian();
assert_eq!(cmaj.apply(II + triad()), D + minor());
assert_eq!(cmaj.rotate(II), D + dorian());               // same notes, new tonic
assert_eq!(cmaj.collection(), (D + dorian()).collection());
let [p, l, _] = plr();
assert_eq!((l * p).apply(&(C + major())).unwrap(), Ab + major());
```

DESIGN.md has the model, the decisions so far and the open questions.

```bash
cargo test
```

Rust comes from Homebrew's rustup here; its tools live in `/opt/homebrew/opt/rustup/bin`.
