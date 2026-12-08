# Extended space and fiber bundle

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0005-quintal-fiber-bundle-implementation-project-plan.md`. Resolve preserved bytes via the migration manifest.

## Phase 3: Extended Space E & Fiber Bundle (mt-rs)

**Goal:** Implement Tymoczko inversions, the fiber bundle structure, the Universal L1 Law, and quartal/quintal duality.

### Milestone 3.1: Chord-Scale & Tymoczko Inversion Operators

**Scope:** Implement the chord-scale derivation and the t₁/t₋₁ operators.

**Deliverables:**

- `fiber.rs`:
  - `chord_scale(chord: &VoicedChord) -> Vec<u8>` — extract pitch classes, sort in ascending order within one octave, return as the chord's intrinsic scale (step sizes between consecutive elements)
  - `chord_scale_steps(chord: &VoicedChord) -> Vec<u8>` — the step sizes [s₀, s₁, ..., s₃] where sᵢ = (pcᵢ₊₁ − pcᵢ) mod 12, with wrap-around
  - `t1(chord: &VoicedChord) -> VoicedChord` — one step up the inversion cycle: each voice moves up to the next chord-scale degree in its local register
  - `t_minus1(chord: &VoicedChord) -> VoicedChord` — one step down
  - `inversion_cycle(chord: &VoicedChord) -> [VoicedChord; 4]` — all 4 inversions (root, 1st, 2nd, 3rd)
  - `project(chord: &VoicedChord) -> PcChord` — π: E → B, the canonical projection

**Mathematical context for CC (critical — no concept cards exist for this):**

> **Tymoczko's interscalar transposition (t₁):** Given a voiced chord (p₁, p₂, p₃, p₄) in ascending order, with pitch-class set S = {pc(p₁), pc(p₂), pc(p₃), pc(p₄)}, the chord scale is S sorted within one octave. The step sequence is the circular sequence of intervals between consecutive chord-scale degrees.
>
> **Computing t₁:** For each voice pᵢ with pitch class pcᵢ, find the next chord-scale degree above pcᵢ in the circular ordering of S. The step size is the interval from pcᵢ to that next degree. Add this step to pᵢ to get the new pitch. Then re-sort the result into ascending order.
>
> **Concrete algorithm for t₁(p₁, p₂, p₃, p₄):**
>
> 1. Compute the chord scale: sort the 4 pitch classes into ascending order within [0,11]: cs = [c₀, c₁, c₂, c₃]
> 2. For each voice pᵢ, find its pitch class pcᵢ = pᵢ mod 12
> 3. Find the index j such that cs[j] = pcᵢ
> 4. The next scale degree is cs[(j+1) mod 4]
> 5. The step size is (cs[(j+1) mod 4] − cs[j] + 12) mod 12
> 6. New pitch = pᵢ + step_size
> 7. Sort the 4 new pitches into ascending order
>
> **Key property:** t₁⁴ = T₁₂ (four applications raise all pitches by one octave). The cycle always closes after exactly 4 steps.
>
> **t₋₁ is the reverse:** each voice moves DOWN to the previous chord-scale degree. t₋₁ = t₁³ ∘ T₋₁₂ (equivalently, t₋₁(chord) is the chord that t₁ maps TO chord, shifted down an octave).
>
> **Verified example — C3-G3-D4-A4:**
>
> - Chord scale {C,D,G,A}, steps [2,5,2,3]
> - Root: (48,55,62,69) intervals (7,7,7) — in [6,8]
> - t₁ → (50,57,67,72) → sort → (50,57,67,72) intervals (7,10,5) — NOT in [6,8]
> - t₁ → (55,60,69,74) intervals (5,9,5) — NOT in [6,8]
> - t₁ → (57,62,72,79) intervals (5,10,7) — NOT in [6,8]
> - t₁ → (60,67,74,81) = (48+12,55+12,62+12,69+12) = T₁₂(root) ✓

**Tests:**

- C3-G3-D4-A4 inversion cycle matches paper exactly (all 4 voicings, all intervals)
- t₁⁴ = T₁₂ for all tested chords
- t₋₁ reverses t₁: t₋₁(t₁(C)) has same pc set as C (shifted by one inversion position)
- `project` maps all 4 inversions of any chord to the same PcChord
- Chord scale of {C,D,G,A} is [2,5,2,3]
- Saddle chord C-F♯-D-A♭ inversion cycle: root (6,8,6)✓, 1st (6,10,6)✗, 2nd (6,8,6)✓, 3rd (6,10,6)✗

**Estimated session size:** ~400 lines of Rust + ~350 lines of tests

---

### Milestone 3.2: L1 Distance, Fiber Classification & Universal L1 Law

**Scope:** Implement L1 distance on voiced chords, classify fibers, verify the Universal L1 Law.

**Deliverables:**

- Extend `fiber.rs`:
  - `l1_distance(a: &VoicedChord, b: &VoicedChord) -> u32` — sum of absolute pitch differences: Σ|aᵢ - bᵢ|
  - `fiber_class(chord: &PcChord, space: &BaseSpace) -> FiberClass` — determine whether 1 or 2 inversions re-enter [6,8]
  - `inversions_in_base(chord: &VoicedChord) -> Vec<usize>` — which inversion indices (0–3) have interval structure satisfying [6,8]
  - `inversion_l1_distances(chord: &VoicedChord) -> [u32; 4]` — L1 distances between consecutive inversions: [d(inv0→inv1), d(inv1→inv2), d(inv2→inv3), d(inv3→root')]

- `verification.rs`:
  - `verify_universal_l1_law(space: &BaseSpace) -> Result<(), Vec<PcChord>>` — for every chord in B, compute its inversion cycle and verify the [12,12,12,36] pattern. Returns Err with counterexamples if any.
  - `verify_fiber_classes(space: &BaseSpace) -> BTreeMap<Orbit, FiberClass>` — map each orbit to its fiber class

**Mathematical context for CC:**

> **L1 (Manhattan) distance on voiced chords:** For two voiced chords a = (a₁,a₂,a₃,a₄) and b = (b₁,b₂,b₃,b₄), the L1 distance is |a₁−b₁| + |a₂−b₂| + |a₃−b₃| + |a₄−b₄|. This is NOT the same as the graph distance in B (which counts single-semitone moves). L1 measures total voice displacement in pitch space.
>
> **Universal L1 Law:** For EVERY chord in B, the L1 distances between consecutive inversions in the Tymoczko cycle follow the pattern [12, 12, 12, 36]. The first three steps each cost 12 semitones; the "closing" step (from 3rd inversion back to root one octave higher) costs 36. Total cycle cost: 12+12+12+36 = 72 = 6×12. This holds universally across all 14 orbits.
>
> **Fiber classification:**
>
> - Class A (10 orbits): exactly 1 of 4 inversions satisfies [6,8] — the root position
> - Class B (3 orbits: [d5,P5,d5], [d5,A5,d5], [d5,A5,A5]): exactly 2 of 4 inversions satisfy [6,8]
> - Class B orbits have chord-scale step sequences with period-2 or palindromic symmetry

**Tests:**

- L1 distance is symmetric and satisfies triangle inequality
- Universal L1 Law verified for ALL 228 chords (no exceptions)
- L1 between root and 1st inversion of C-G-D-A is 12
- Fiber class of [P5,P5,P5] orbit is ClassA
- Fiber class of [d5,A5,d5] orbit is ClassB
- Saddle chord has exactly 2 inversions in [6,8] (indices 0 and 2)
- Total cycle cost is 72 for every chord

**Estimated session size:** ~300 lines of Rust + ~300 lines of tests

---

### Milestone 3.3: Quartal/Quintal Duality

**Scope:** Formalize and verify the duality theorem.

**Deliverables:**

- `duality.rs`:
  - `quartal_reading(chord: &VoicedChord) -> IntervalStructure` — read intervals top-to-bottom (fourths perspective)
  - `quintal_reading(chord: &VoicedChord) -> IntervalStructure` — read intervals bottom-to-top (fifths perspective)
  - `t1_reversal_equivalence(chord: &VoicedChord) -> bool` — verify that t₋₁ traverses the same fiber as t₁ in reverse
  - `orbit_self_duality(orbit: &Orbit, space: &BaseSpace) -> bool` — verify that interval reversal maps orbit to itself
  - `verify_all_orbits_self_dual(space: &BaseSpace) -> bool` — all 14 orbits are self-dual

**Mathematical context for CC:**

> **Quartal/quintal duality as orientation reversal on the fiber:**
> The t₁ operator traverses the ℤ₄ fiber in one direction (quintal = "stacked fifths, reading up"). The t₋₁ operator traverses the same fiber in the reverse direction (quartal = "stacked fourths, reading down"). They visit the same 4 chords in reverse order.
>
> **Formally:** If the inversion cycle under t₁ is [C₀, C₁, C₂, C₃], then the cycle under t₋₁ is [C₀, C₃, C₂, C₁] — the same set, reversed (with C₀ as the shared starting point since it's a cycle).
>
> **Orbit self-duality:** The quartal dual of interval structure (i₁,i₂,i₃) is (i₃,i₂,i₁) — the same intervals read backwards. Under the T/I group, (i₁,i₂,i₃) and (i₃,i₂,i₁) always belong to the same orbit, because pitch-class inversion Iₙ reverses interval sequences. This is why we get 14 T/I orbits from 20 T-orbits: 6 asymmetric pairs collapse.
>
> **ℤ₂ symmetry:** The fiber ℤ₄ has a natural ℤ₂ action (orientation reversal: k ↦ −k mod 4). This ℤ₂ is the quartal/quintal duality.

**Tests:**

- For C-G-D-A: quintal reading (7,7,7), quartal reading from A-D-G-C gives (5,5,5) = complementary fourths
- t₋₁ cycle visits same 4 chords as t₁ cycle in reverse order
- All 14 orbits are self-dual
- Interval reversal of (7,7,7) → (7,7,7) (palindromic, same orbit)
- Interval reversal of (7,7,6) → (6,7,7) (different T-orbit, same T/I orbit)

**Estimated session size:** ~200 lines of Rust + ~200 lines of tests

---

## Slice decomposition

- [Milestone 3.1: Chord-Scale & Tymoczko Inversion Operators](slice01-milestone-3-1-chord-scale-tymoczko-inversion-operators/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 3.2: L1 Distance, Fiber Classification & Universal L1 Law](slice02-milestone-3-2-l1-distance-fiber-classification-universal-l1-law/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 3.3: Quartal/Quintal Duality](slice03-milestone-3-3-quartal-quintal-duality/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.
