# Core types and enumeration

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0005-quintal-fiber-bundle-implementation-project-plan.md`. Resolve preserved bytes via the migration manifest.

## Phase 1: Core Types & Enumeration (mt-rs)

**Goal:** Define all fundamental types and enumerate the 228-chord base space B with its adjacency graph.

### Milestone 1.1: Core Quintal Types

**Scope:** New module `mt/src/quintal/` with foundational types.

**Deliverables:**

- `types.rs` — Core type definitions:
  - `PcChord` — unordered 4-element pitch-class set (stored as sorted `[u8; 4]` with values 0–11). Implements `Eq`, `Hash`, `Ord`. Constructor validates uniqueness and range.
  - `VoicedChord` — ordered ascending 4-tuple of MIDI pitches (`[u8; 4]` with `p[0] < p[1] < p[2] < p[3]`). Constructor validates ascending order.
  - `IntervalStructure` — 3-tuple of semitones `(u8, u8, u8)` representing consecutive intervals `(i₁, i₂, i₃)`. Method `is_legal() -> bool` checks each ∈ {6, 7, 8}.
  - `Orbit` — enum of the 14 T/I orbit types, each carrying its representative interval structure, orbit size, degree, and analogy label (e.g., `MajorAnalogue` for [P5,P5,P5]).
  - `FiberClass` — enum `{ ClassA, ClassB }` indicating how many inversions re-enter [6,8] (1 vs 2).
- `mod.rs` — Module root re-exporting public API
- `conversions.rs` — `PcChord::interval_structure()`, `VoicedChord::interval_structure()`, `VoicedChord::to_pc_chord()` (the projection π: E → B)

**Concept cards for CC to read:**

- `pitch-and-pitch-class` (fundamentals)
- `pitch-class` (post-tonal-theory)
- `pitch-vs-pitch-class` (open-music-theory)
- `set-class` (geometry-of-music)
- `transposition-symmetry` (geometry-of-music)
- `inversion-symmetry` (geometry-of-music)
- `quartal-harmony` (20th-century-harmony)
- `four-note-quartal-chords` (20th-century-harmony)

**Mathematical context for CC (no concept cards available):**

> **ℤ₁₂ (integers mod 12):** Pitch classes are elements of the cyclic group ℤ₁₂ = {0,1,...,11} under addition mod 12. This models octave equivalence: C=0, C♯=1, ..., B=11.
>
> **Pitch-class set:** An unordered subset of ℤ₁₂. A 4-element pc set is a subset {a,b,c,d} ⊂ ℤ₁₂ with |{a,b,c,d}| = 4. Two pc sets are the same if they contain the same elements regardless of ordering.
>
> **Interval structure:** For a pc set sorted as a₀ < a₁ < a₂ < a₃ (within one octave), the interval structure is the 3-tuple ((a₁−a₀) mod 12, (a₂−a₁) mod 12, (a₃−a₂) mod 12). The [6,8] constraint requires each component ∈ {6,7,8}.
>
> **T/I group (ℤ₁₂ ⋊ ℤ₂):** The semidirect product of transposition (Tₙ: add n mod 12 to each pc) and inversion (I: replace each pc x with (12−x) mod 12, then optionally transpose). This group has order 24 and partitions the 228 legal chords into 14 equivalence classes (orbits).

**Tests:**

- Constructors reject invalid inputs (duplicate pcs, out-of-range values, non-ascending voices)
- `IntervalStructure::is_legal()` correctly classifies all 27 combinations
- `VoicedChord::to_pc_chord()` round-trips correctly
- `PcChord::interval_structure()` matches known examples from the paper (e.g., {C,G,D,A} → (7,7,7))

**Estimated session size:** ~400 lines of Rust + ~300 lines of tests

---

### Milestone 1.2: Base Space Enumeration & Adjacency Graph

**Scope:** Enumerate all 228 legal chords, build the adjacency graph, compute basic graph properties.

**Deliverables:**

- `enumeration.rs`:
  - `enumerate_all() -> Vec<PcChord>` — brute-force all C(12,4) = 495 four-note pc sets, filter by [6,8] constraint across all rotations of the sorted pc set. Must produce exactly 228 chords.
  - `is_adjacent(a: &PcChord, b: &PcChord) -> bool` — true iff a and b differ by exactly one semitone in exactly one voice (single-semitone voice move) AND both are legal.
- `graph.rs`:
  - `BaseSpace` struct holding:
    - `chords: Vec<PcChord>` (the 228 vertices)
    - `adjacency: HashMap<PcChord, Vec<PcChord>>` (adjacency lists)
  - `BaseSpace::new() -> Self` — builds the graph
  - `BaseSpace::degree(chord: &PcChord) -> u8` — vertex degree
  - `BaseSpace::degree_distribution() -> BTreeMap<u8, usize>` — must match {4→90, 5→48, 6→60, 8→30}

**Concept cards for CC to read:**

- `chord-space-formal-construction` (geometry-of-music)
- `higher-dimensional-chord-spaces` (geometry-of-music)
- `boundary-behavior` (geometry-of-music)
- `distance-in-music` (geometry-of-music)
- `voice-leading-in-pitch-space` (geometry-of-music)

**Mathematical context for CC:**

> **Adjacency in the [6,8] space:** Two pc chords A and B are adjacent iff there exists a bijection σ: A → B such that exactly one pair (a, σ(a)) differs by ±1 mod 12 and all other pairs are equal. Both A and B must satisfy the [6,8] constraint. This definition captures "single-semitone voice move staying in [6,8]."
>
> **Checking all rotations:** A pc set {a,b,c,d} can be arranged in multiple cyclic orderings. The interval structure depends on which note is considered "bottom." For a pc set to satisfy [6,8], at least one cyclic ordering must produce all intervals in {6,7,8}. Concretely: sort the pcs as a₀ < a₁ < a₂ < a₃, then check all 4 rotations: (a₀,a₁,a₂,a₃), (a₁,a₂,a₃,a₀+12), etc., computing consecutive differences for each. If any rotation has all differences in {6,7,8}, the chord is legal.

**Tests:**

- Exactly 228 chords enumerated
- Degree distribution matches paper: {4:90, 5:48, 6:60, 8:30}
- Known adjacencies verified (e.g., C-G-D-A is adjacent to C-F♯-D-A)
- Graph is fully connected (BFS from any vertex reaches all 228)
- Every adjacency is symmetric

**Estimated session size:** ~350 lines of Rust + ~250 lines of tests

---

### Milestone 1.3: Orbit Classification

**Scope:** Implement T/I group actions, classify all 228 chords into the 14 orbits.

**Deliverables:**

- `symmetry.rs`:
  - `transpose(chord: &PcChord, n: u8) -> PcChord` — Tₙ: add n mod 12 to each pc
  - `invert(chord: &PcChord) -> PcChord` — I: replace each pc x with (12−x) mod 12
  - `invert_transpose(chord: &PcChord, n: u8) -> PcChord` — TₙI composition
  - `orbit(chord: &PcChord) -> Vec<PcChord>` — compute full T/I orbit (up to 24 elements, deduplicated)
  - `classify_orbit(chord: &PcChord) -> Orbit` — determine which of the 14 orbit types
  - `classify_all(chords: &[PcChord]) -> BTreeMap<Orbit, Vec<PcChord>>` — partition all 228

**Mathematical context for CC:**

> **Transposition Tₙ:** Acts on a pc set S by adding n to each element mod 12. Tₙ(S) = {(s+n) mod 12 : s ∈ S}. The set of all transpositions forms the cyclic group ℤ₁₂.
>
> **Inversion I:** Acts on a pc set S by replacing each element with its mod-12 complement. I(S) = {(12−s) mod 12 : s ∈ S}. Note: this maps 0→0, 1→11, 2→10, etc.
>
> **T/I orbit:** The set of all chords reachable from a given chord by any combination of transpositions and inversions. For each chord C, its orbit is {TₙI^k(C) : n ∈ {0,...,11}, k ∈ {0,1}}. An orbit's size divides 24. A chord with no T/I symmetry has orbit size 24; one with a non-trivial stabilizer has a smaller orbit.
>
> **The 14 orbit representatives and their sizes:** (see paper §8 table). Orbits of size 6 have a stabilizer of order 4; orbits of size 12 have stabilizer of order 2; orbits of size 24 are generic (trivial stabilizer). Total: 6+6+12+12+12+12+24+24+24+24+24+24+12+12 = 228.

**Tests:**

- `transpose` is cyclic: T₁₂ = identity
- `invert` is involutory: I² = identity
- Exactly 14 distinct orbits produced
- Orbit sizes match paper table (two size-6, four size-12, eight size-24, summing to 228)
- Each orbit's degree is uniform (all members have same degree)
- Analogy labels assigned correctly for the four "named" orbits

**Estimated session size:** ~300 lines of Rust + ~250 lines of tests

---

## Slice decomposition

- [Milestone 1.1: Core Quintal Types](slice01-milestone-1-1-core-quintal-types/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 1.2: Base Space Enumeration & Adjacency Graph](slice02-milestone-1-2-base-space-enumeration-adjacency-graph/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 1.3: Orbit Classification](slice03-milestone-1-3-orbit-classification/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.
