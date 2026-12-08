# theory-engine

Music theory as algebra on lattices. Pitches, intervals, chords, scales, tunings and temperaments are
typed values; their operators obey laws that randomized tests check, and geometry is a second view of
the same values. A Rust core with no dependencies, a typed Python package (`python/`), and a live MIDI
middleman (`live/`). DESIGN.md has the design in full.

## Values

A system fixes an interval lattice $`\Lambda = \mathbb{Z}^r`$, a period $`\pi \in \Lambda`$, and a
linear size $`\sigma : \Lambda \to \mathbb{R}`$ with $`\sigma(\pi) > 0`$. Pitches form a
$`\Lambda`$-torsor $`P`$, and classes forget the period:

```math
P \times \Lambda \to P, \qquad P \times P \to \Lambda, \qquad
\bar\Lambda = \Lambda / \langle \pi \rangle, \qquad \bar P = P / \langle \pi \rangle .
```

Pitch + interval and pitch − pitch type-check; pitch + pitch does not, and values of two systems
meet only through a temperament.

| System | $`\Lambda`$ | $`\pi`$ | $`\sigma`$ |
|---|---|---|---|
| `NoteNames` | fifths and octaves $`(f, o)`$ from C0 | $`(0, 1)`$ | letter steps $`4f + 7o`$ |
| `EqualDivision<N>` | steps | $`N`$ | steps |
| `JustIntonation<R>` | exponents $`e`$ of the first $`R`$ primes | the prime 2 | cents $`1200 \sum_i e_i \log_2 p_i`$ |

In `NoteNames`, M3 $`= (4, -2)`$ and P5 $`= (1, 0)`$; C♯ and D♭ sit at $`f = 7`$ and $`f = -5`$ on
the line of fifths and stay distinct.

A chord is a root $`r \in \bar P`$ and a shape $`(c_0, \dots, c_k) \in \bar\Lambda^{k+1}`$ in role
order. A voicing of a chord forgets its way down, losing octaves (but not the bass), then the bass,
then the root:

```math
\text{Voicing} \;\to\; \text{SlashChord} \;\to\; \text{Chord} \;\to\; \text{PitchClassSet}
```

C6 and Am7 are two chords with one image; C, C/E and C/G are three slash chords over one chord.

A scale with tonic $`t`$ and mode $`0 = \sigma(m_0) < \dots < \sigma(m_{n-1}) < \sigma(\pi)`$ maps
degrees to classes, and realizes a Roman numeral (a degree $`d`$ and scale steps $`k_i`$) as a chord
rooted on $`s(d)`$:

```math
s(k) = t + m_{k \bmod n} + \left\lfloor k/n \right\rfloor \pi, \qquad
s(d;\, k_0, \dots, k_j) = \bigl(s(d + k_0), \dots, s(d + k_j)\bigr).
```

## Maps

A tuning is a homomorphism $`\tau : \Lambda \to \mathbb{R}`$ to cents; meantone with fifth $`w`$ is
$`\tau(f, o) = wf + 1200\,o`$, and 12-TET is $`w = 700`$. A temperament is an integer matrix
$`T : \Lambda_A \to \Lambda_B`$ with $`T\pi_A \in \langle \pi_B \rangle`$; its kernel is what it
tempers out:

```math
\begin{aligned}
T_{12} &= \begin{pmatrix} 7 & 12 \end{pmatrix}, & \ker T_{12} &= \langle (12, -7) \rangle
  && \text{twelve fifths less seven octaves: B}\sharp = \text{C} \\
T_{31} &= \begin{pmatrix} 18 & 31 \end{pmatrix}, & \ker T_{31} &= \langle (31, -18) \rangle
  && \text{C}\sharp \ne \text{D}\flat \\
T_{\mathrm{mt}} &= \begin{pmatrix} 0 & 1 & 4 \\ 1 & 1 & 0 \end{pmatrix}, & \ker T_{\mathrm{mt}} &= \langle 81/80 \rangle
  && \text{5-limit JI} \to \text{NoteNames} \\
T_{12}\, T_{\mathrm{mt}} &= \begin{pmatrix} 12 & 19 & 28 \end{pmatrix} &&&& \text{each prime to its nearest step}
\end{aligned}
```

## Symmetries

Transposition $`T_c(x) = x + c`$ and reflection $`I_{a,b}(x) = a + b - x`$ (it swaps $`a`$ and $`b`$:
set theory's inversion, kept apart from chord inversion) act on classes, chords and scales. In
$`\mathbb{Z}_{12}`$ they form the dihedral group of order 24, and $`x \mapsto 7x`$ exchanges the
chromatic circle and the circle of fifths.

P, L and R are contextual reflections. If $`g \in \langle T, I \rangle`$ carries the genus
$`(\gamma_0, \gamma_1, \gamma_2)`$ (root, third, fifth of a major triad) onto a triad, then

```math
P = I_{g\gamma_0,\, g\gamma_2}, \qquad L = I_{g\gamma_1,\, g\gamma_2}, \qquad R = I_{g\gamma_0,\, g\gamma_1},
```

one definition in every system. On the 24 major and minor triads of $`\mathbb{Z}_{12}`$,
$`\langle P, L, R \rangle`$ is dihedral of order 24, acts simply transitively, and commutes with
all 24 maps $`T_n, I_n`$ (checked exhaustively; the commutation is also checked in note names and
5-limit JI).

## Dualities

| Algebra | Geometry | Music |
|---|---|---|
| $`p + v`$, $`q - p`$ | translation in $`\Lambda`$ | transposing a note; the interval between two notes |
| $`\bar P = P/\langle \pi \rangle`$ | the line of fifths $`\mathbb{Z}`$; the circle $`\mathbb{Z}_N`$; the Tonnetz $`\mathbb{Z}^2`$ (5-limit) | octave equivalence |
| $`T_{12} : f \mapsto 7f \bmod 12`$ | wrapping the line of fifths onto the circle of fifths | enharmonic equivalence |
| the lift $`f \in 7n + 12\mathbb{Z}`$ nearest the key's mean $`\bar f`$ | unwrapping the circle onto the line | spelling MIDI note $`n`$: E♭ in C major, D♯ in E major |
| $`T_c`$ | rotation | transposition |
| $`I_{a,b}`$ | reflection | inversion; $`I_{\mathrm{C},\mathrm{G}}`$ is negative harmony in C, sending G7 to Fm6 |
| $`P, L, R`$ | flipping a Tonnetz triangle across an edge; an edge of the dual graph | parallel, leading-tone exchange, relative |
| $`\langle T, I \rangle`$ commutes with $`\langle P, L, R \rangle`$ | one motion, global and local | C to Em is $`L`$, and also $`I_{\mathrm{E},\mathrm{G}}`$ |
| $`k \mapsto s(k + d)`$ | one collection read from another point | relative modes: C ionian to D dorian, a modulation with no new notes |
| $`s + v`$; a new mode on $`t`$ | moving the collection; changing it | transposed key; parallel key (borrowing) |
| $`x = s(d) + \alpha`$ | nearest scale point and the offset from it | degree and accidental: ♭6, ♯5 |

The circle views are Fourier coefficients. For $`A \subseteq \mathbb{Z}_n`$ and $`\omega = e^{-2\pi i/n}`$:

```math
F_A(k) = \sum_{a \in A} \omega^{ka}, \qquad
F_{A + t}(k) = \omega^{kt} F_A(k), \qquad
F_{-A}(k) = \overline{F_A(k)}, \qquad
\lvert F_A(k) \rvert^2 = \sum_{d} \#\{(a, b) \in A^2 : a - b = d\}\, \omega^{kd}.
```

Drawn on the circle of step $`k`$, $`A`$ has centroid $`F_A(k) / \lvert A \rvert`$; transposition
rotates it and reflection mirrors it, so the magnitudes depend only on interval content. On the
circle of fifths ($`k = 7`$, and $`\lvert F_A(7) \rvert = \lvert F_A(5) \rvert`$) the twelve
diatonic collections, and no other seven-note sets, reach $`2 + \sqrt 3`$. The maximally even sets
$`\{\lfloor (nj + m)/k \rfloor : 0 \le j < k\}`$ with $`n = 12`$, $`k = 7`$ run from locrian
($`m = 0`$) to lydian ($`m = 6`$); on a time grid they are Euclidean rhythms.

Voice-leading distance is octave-free motion under a tuning: the cheapest covering assignment
$`\phi`$ between two chords of $`\sum_a \lvert \tau(\phi(a)) - \tau(a) \rvert`$, measured on the
circle $`\mathbb{R} / \tau(\pi)\mathbb{Z}`$. C to Am is 200 cents.

## Chords in keys

Each tone of a chord in key $`s`$ is $`x = s(d) + \alpha`$, with $`d`$ the degree nearest $`x`$ by
$`\sigma`$ (ties go to the degree above) and $`\alpha \in \bar\Lambda`$ its alteration, zero in the
key. Three ways to move a chord to key $`s'`$:

```math
\text{reread}: x \mapsto x, \qquad
\text{transfer}: s(d) + \alpha \mapsto s'(d) + \alpha, \qquad
\text{snap}: s(d) + \alpha \mapsto s(d).
```

Reread keeps the notes and relabels them (Am is vi in C and ii in G). Transfer keeps the labels, and
transferring back is the identity (ii in C is Fm in E♭; ♭VI in C is E♭ in G). Snap is an idempotent
projection onto the key (E7 in C snaps to Em7).

## Solvers

Placement: a chord $`A`$ asked of key $`K`$ costs $`c_{\mathrm{out}} \lvert A \setminus K \rvert`$
in the key itself, and $`b(K') + c_\Delta \lvert K' \setminus K \rvert`$ in any candidate context
$`K' \supseteq A`$ (parallel modes, scales on a degree, transposed keys). The cheapest wins: in C
major, E♭ is ♭III borrowed from C aeolian, E major is V/vi, D7 is V7/V, and Dmaj7 modulates to D.

Voicing: one chord at a time, no lookahead. Among pitch sets that meet the count, range, span and
low-interval limits, the solver minimizes (in cents under the tuning)

```math
w_r \sum_{i \notin V} \rho_i + \frac{1}{100}\Bigl(w_m\, \delta(V, V_{\mathrm{prev}})
+ w_c \bigl\lvert \bar V - c \bigr\rvert + w_s \bigl\lvert \mathrm{span}(V) - s^{*} \bigr\rvert\Bigr),
```

where $`\rho_i`$ weighs role $`i`$, $`\bar V`$ is the mean pitch, $`c`$ the register center,
$`s^{*}`$ the preferred span, and the motion is the symmetric nearest-pitch distance

```math
\delta(U, V) = \sum_{u \in U} \min_{v \in V} \lvert u - v \rvert + \sum_{v \in V} \min_{u \in U} \lvert u - v \rvert .
```

## Use

```rust
use theory_engine::prelude::*;
use theory_engine::vocab::note_names::{chords::*, modes::*, notes::*, step_shapes::*};
use theory_engine::vocab::note_names::neo_riemannian_moves;

let c_major = C + ionian();
let second = ScaleDegree::from_ordinal(2);
assert_eq!(c_major.chord_of(&(second + triad())), D + minor_triad());
assert_eq!(c_major.rotated_to(second), D + dorian());
assert_eq!(c_major.collection(), (D + dorian()).collection());

let moves = neo_riemannian_moves();
let hexatonic_step = moves.leading_tone_exchange * moves.parallel;
assert_eq!(hexatonic_step.apply(&(C + major_triad())).unwrap(), A_FLAT + major_triad());
```

```python
from theory import *                      # classes are generic: Chord[NoteNames], Chord[Edo12]

c_major = C + ionian
c_major(II + triad)                       # Dm
c_major.tonicize(V)(V + seventh)          # D7
(Ab + major).in_key(c_major).symbol       # '♭VI'
(L @ P)(C + major)                        # A♭
```

`theory-live` sits between a controller and a DAW. A MIDI key is spelled in the key, placed,
voiced from the previous chord and sent on the channel it came in on; every other message (pedals,
wheels, clock, SysEx) passes through. Chords go out on the virtual port "theory-engine".

```bash
cargo run --release -p theory-live -- --input NAME
```

| Keys | Does |
|---|---|
| 1 2 3 4 | triad, seventh, ninth, quartal chord on the root's degree in the key |
| q w e r t y u i o p a s d f g | maj, min, 7, maj7, m7, ø7, dim, o7, sus4, sus2, aug, 6, m6, 9, add9 |
| z x, c v, b, n m | fewer or more notes, narrower or wider spread, bass role, octave |
| k then a key, j, h, l | set the tonic, next mode, follow modulations, latch |
| ; then a key, ', 0 | split (melody passes through above it), no split, bypass |
| space, esc | all notes off, quit |

## Tests

```bash
cargo test --workspace
```

`python/README.md` builds the package and runs its tests: examples, randomized laws in three
systems, the claims above, `mypy --strict` and `stubtest`.
