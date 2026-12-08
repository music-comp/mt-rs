# Metric space algorithms

Status: historical-reconstructed-unverified.



## Historical capability and source

Original authority: `docs/design/06-final/0005-quintal-fiber-bundle-implementation-project-plan.md`. Resolve preserved bytes via the migration manifest.

## Phase 2: Metric Space Algorithms (mt-rs)

**Goal:** Implement shortest-path distance, geodesic enumeration, and betweenness centrality on B.

### Milestone 2.1: Shortest-Path Distance & Eccentricity

**Scope:** BFS-based shortest-path computation, diameter, eccentricity.

**Deliverables:**

- Extend `BaseSpace` in `graph.rs`:
  - `distance(a: &PcChord, b: &PcChord) -> u8` — BFS shortest path
  - `all_distances_from(a: &PcChord) -> HashMap<PcChord, u8>` — single-source BFS
  - `eccentricity(a: &PcChord) -> u8` — max distance from a to any other chord
  - `diameter() -> u8` — max over all eccentricities (must be 8)
  - `center() -> Vec<PcChord>` — chords with minimum eccentricity (must be 54 chords with eccentricity 7)

**Tests:**

- Diameter is exactly 8
- Eccentricity range is 7–8
- Center contains 54 chords
- Distance from C-G-D-A to A♭-E♭-B♭-F is 7 (antipodal)
- Distance from C-G-D-A to C-F♯-D-A is 1 (adjacent)
- Distance is symmetric: d(a,b) = d(b,a) for all sampled pairs
- Triangle inequality holds for sampled triples

**Estimated session size:** ~250 lines of Rust + ~200 lines of tests

---

### Milestone 2.2: Geodesic Enumeration

**Scope:** Enumerate all shortest paths between two chords.

**Deliverables:**

- `geodesics.rs`:
  - `geodesics(space: &BaseSpace, a: &PcChord, b: &PcChord) -> Vec<Vec<PcChord>>` — all shortest paths from a to b. Uses modified BFS that tracks all parents at each distance level, then reconstructs paths.
  - `count_geodesics(space: &BaseSpace, a: &PcChord, b: &PcChord) -> usize` — count without materializing paths
  - `passing_chords(space: &BaseSpace, a: &PcChord, b: &PcChord) -> Vec<PcChord>` — all chords that lie on any geodesic from a to b (i.e., Z where d(a,Z) + d(Z,b) = d(a,b))

**Mathematical context for CC:**

> **Geodesic:** A shortest path in the graph. If d(A,B) = k, a geodesic is a sequence A = C₀, C₁, ..., Cₖ = B where each Cᵢ and Cᵢ₊₁ are adjacent and k is minimal.
>
> **Betweenness (metric):** A chord Z is metrically between A and B if d(A,Z) + d(Z,B) = d(A,B). Z lies on at least one geodesic from A to B.
>
> **Geodesic count:** From C-G-D-A to A♭-E♭-B♭-F (distance 7), there are 298 distinct geodesics. The count grows dramatically with distance (see paper §6 table).

**Tests:**

- Geodesics from C-G-D-A at distance 1: exactly 8 paths of length 1
- Geodesic count to antipodal chord: 298
- Every path in the geodesic list has correct length d(a,b)
- Every chord in passing_chords satisfies d(a,Z) + d(Z,b) = d(a,b)
- Geodesics example from paper §9 verified step by step

**Estimated session size:** ~300 lines of Rust + ~200 lines of tests

---

### Milestone 2.3: Betweenness Centrality

**Scope:** Compute betweenness centrality for all chords; identify the saddle chords (formerly called "crossroads" in earlier drafts of this plan).

**Deliverables:**

- `centrality.rs`:
  - `betweenness_centrality(space: &BaseSpace) -> HashMap<PcChord, f64>` — normalized betweenness centrality using Brandes' algorithm (O(VE) rather than O(V³))
  - `saddle_chords(space: &BaseSpace) -> Vec<PcChord>` — the 6 chords with highest betweenness (all [d5,A5,d5] orbit members). Also exported as a deprecated alias `crossroads_chords` for backward compatibility.

**Mathematical context for CC:**

> **Betweenness centrality (Brandes' algorithm):** For each vertex s, perform BFS to compute shortest-path distances and counts (σ). Then, traversing vertices in reverse BFS order, accumulate dependency scores δ. The centrality of vertex v is the sum of δ values across all sources, normalized by (n-1)(n-2)/2 for an undirected graph.
>
> **Expected result:** The 6 [d5,A5,d5] chords each have ~13.9% betweenness centrality, making them the dominant saddle of the space.

**Tests:**

- Top 6 chords by centrality are all [d5,A5,d5] orbit members
- Each saddle chord has approximately 13.9% betweenness
- Centrality values sum correctly (normalization check)
- Centrality is invariant under transposition: T₁(C) has same centrality as C

**Estimated session size:** ~250 lines of Rust + ~150 lines of tests

---

## Slice decomposition

- [Milestone 2.1: Shortest-Path Distance & Eccentricity](slice01-milestone-2-1-shortest-path-distance-eccentricity/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 2.2: Geodesic Enumeration](slice02-milestone-2-2-geodesic-enumeration/slice-plan.md) — extracted original scope; acceptance unknown.
- [Milestone 2.3: Betweenness Centrality](slice03-milestone-2-3-betweenness-centrality/slice-plan.md) — extracted original scope; acceptance unknown.

## Dependencies and verification

The original phase/task sequence and dependencies govern the reconstruction. Numeric directory order is a stable migration identifier; no historical branch or acceptance boundary is inferred from it. Source design has priority over implementation details; conflicts and known spec deviations remain in the preserved source. Composition has not been independently reconstructed.

## Version history

- 2026-12-08 v1.0 — Historical source grouping; no newly commissioned implementation.
