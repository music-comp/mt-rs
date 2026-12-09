# Metadata prerequisites for slice 03

Status: source-grounded readiness facts, not an implementation assignment. The approved metadata design in `checked-oth-design.md` stands. Slice 02 is still owned by CC; this record neither reads its changing source nor assumes its eventual interfaces. A detailed slice 03 packet must wait for independently accepted slice 02 and revalidate its actual private fields, checked constructors, error conversions, `Result` APIs and serde behavior.

CDC: OpenAI GPT 6.1 Sol High. Inspection date: 2026-12-08. All new source reads below used immutable Git objects at `c5b8af857c3bfff3639cb44eff716b249dd5ce48`; no live `.7` source or target was read, written or built for this preparation. The separate Python calculation uses source-defined templates and mathematical definitions, not Rust library calls. Its output is an expected preservation oracle, not an observation that current or future deserializers pass validation.

## Source and wiring inspected

| Pinned source | Actual loaded extent | Relevant facts |
| --- | --- | --- |
| `crates/mt/src/quintal/modes.rs` | Complete lines 1–782, in bounded contiguous reads with overlap at 190 and 560 | Fields, derives, factories, search table, stable ordering, tests and mode verification |
| `crates/mt/src/quintal/base_space.rs` | Complete 183 lines | Canonical enumeration, adjacency order, fields, unchecked derive and graph query assumptions |
| `crates/mt/src/quintal/orbit.rs` | Lines 1–135 | Exact 14 enum variants, declaration order and representative interval recipes |
| `crates/mt/src/scale/scale_type.rs` | Complete file | Nine variants and their derived comparison/serialization order |
| `crates/mt/src/quintal/mod.rs` | Complete file | Metadata is internally implemented in `pub(crate) mod modes` and publicly re-exported here |
| `crates/mt/src/quartal/modes.rs` | Complete file | `quartal_orbit_modes` delegates through retained `QuartalOrbit::to_quintal` |
| `crates/mt-cli/src/cli.rs` | Lines 410–473 and 474–629, completed in bounded reads | Parent query and export callers, custom export DTOs and existing `CliError::Oth` path |
| `README.md` | Lines 355–400 | Actual mode/parent example will require the raw parent query's new `Result` handling |
| `crates/mt/tests/quintal/test_modes.rs` | Lines 325–382; other factory hits identified by pinned query | Existing parent-positive/order and mode display checks to retain and expand later |

A pinned `git grep` also identified factory calls inside `modes.rs`, integration tests and the README. Existing audit reading and previously accepted mode-boundary witnesses remain revision-scoped evidence, not a new full-file reading claim here. The supporting calculation records SHA-256 and line counts of its seven source inputs. No CC implementation or acceptance record was altered.

## Existing records and wire shapes

All four invariant-bearing records below already have private fields but derive unchecked `Deserialize` at this pin. Therefore privacy alone is insufficient. Default serde enum variant spellings remain PascalCase or the exact orbit variant, independent of the CLI export's custom lowercase cluster IDs.

| Record | Existing fields serialized by the derive | Existing factory behavior |
| --- | --- | --- |
| `OthMode` | `orbit`, `rotation`, `steps`, `pcs_from_c` | Public four-argument constructor accepts the two derived arrays and any `u8` rotation |
| `ParentScale` | `scale_type`, `root`, `cardinality`, `pcs`, `coverage_num`, `coverage_den` | Public constructor narrows vector length to `u8`, caches it and uses ratio `4/cardinality` |
| `OrbitModes` | `orbit`, `step_size_multiset`, `step_cluster`, `modes`, `parent_scales` | `orbit_modes` builds distinct first rotations and intentionally leaves parents empty; no public independent snapshot constructor |
| `BaseSpace` | `chords`, `adjacency` | `new` creates the complete sorted graph; no public generic graph factory |

Supporting `oracles.json` includes source-derived valid JSON examples for a Summit mode, a C major pentatonic parent and the Summit snapshot with an empty parent list. These examples are not additional wire fields or a new schema. Actual accepted slice 02 serializers/deserializers must be checked before these become product test inputs.

The CLI export DTO is a separate representation. `ExportParentScale` contains type text, root, PCs and a ratio tuple; it does not serialize the six-field `ParentScale` record directly. `ExportMode` contains rotation, steps, anchored PCs, sharps-only note names and opening interval. Slice 03 must migrate fallible parent-query calls at pinned lines 438 and 568 without assuming those DTOs are the library serde schema. The already diagnosed export `prime_form` issue remains RUST-011, not a metadata ingestion repair.

## Exact parent templates, types and ordering

The default search enumerates these nine templates, each at roots 0 through 11. They represent eight `ScaleType` variants because Octatonic occurs twice and Chromatic is absent.

| Template index | Type | Root-relative pitch classes | Cardinality |
| --- | --- | --- | --- |
| 0 | PentatonicMajor | 0, 2, 4, 7, 9 | 5 |
| 1 | PentatonicMinor | 0, 3, 5, 7, 10 | 5 |
| 2 | Diatonic | 0, 2, 4, 5, 7, 9, 11 | 7 |
| 3 | MelodicMinor | 0, 2, 3, 5, 7, 9, 11 | 7 |
| 4 | HarmonicMinor | 0, 2, 3, 5, 7, 8, 11 | 7 |
| 5 | WholeTone | 0, 2, 4, 6, 8, 10 | 6 |
| 6 | Blues | 0, 3, 5, 6, 7, 10 | 6 |
| 7 | Octatonic | 0, 1, 3, 4, 6, 7, 9, 10 | 8 |
| 8 | Octatonic | 0, 2, 3, 5, 6, 8, 9, 11 | 8 |

These are the current named patterns, not a claim to implement all traditional scale modes. The Diatonic pattern uses an Ionian-pattern tonic; the constructor has no separate mode field. The approved Chromatic constructor validation adds all 12 PCs as a supported named pattern while leaving it out of the default search. Thus constructor validation covers ten patterns across nine types, while default search preserves nine templates across eight types.

The source loops template first, then root. It stable-sorts matches by coverage descending, then derived `ScaleType` order, then numeric root. The enum order is Diatonic, MelodicMinor, HarmonicMinor, PentatonicMajor, PentatonicMinor, Blues, Chromatic, WholeTone, Octatonic. Coverage is `4/n`; among the default sizes, sorting by ascending cardinality is equivalent. Equal keys retain template enumeration order. There is no final PC-array comparison in the default query.

An important preservation case is the valid non-OTH set `[1, 4, 7, 10]`. It has 20 matching parent records. At Octatonic root 1, both patterns match: the first template gives `[1, 2, 4, 5, 7, 8, 10, 11]`, followed by `[0, 1, 3, 4, 6, 7, 9, 10]`. Adding a PC-array tie key would reverse these records and change the existing query. Preserve the stable default order. Root explicitly confirmed that the approved final PC tie key applies only to normalizing a supplied nested `OrbitModes.parent_scales` list.

The independent calculation gives 13 parents for Summit set `[0, 2, 7, 9]` and 16 for Saddle set `[0, 2, 6, 8]`. It also retains the two diminished-set witnesses with 20 matches each. Full ordered expected parent records are in the supporting JSON, with the source templates and calculation method disclosed. No Rust execution is claimed for these counts.

| Orbit representative | Expected parent count |
| --- | --- |
| Q777 | 13 |
| Q767 | 2 |
| Q787 | 16 |
| Q676 | 8 |
| Q686 | 16 |
| Q878 | 10 |
| Q868 | 9 |
| Q776 | 4 |
| Q877 | 8 |
| Q867 | 11 |
| Q876 | 9 |
| Q788 | 3 |
| Q786 | 14 |
| Q688 | 9 |

Before issue, compare the accepted slice 02 library's unchanged default query against these source-grounded expectations. The future constructor/query errors and actual serde ingestions remain unimplemented/unverified here.

## Modes and dependent snapshot cases

Representative PCs are formed from the declared interval recipe, then sorted. The four scale steps are successive sorted gaps plus the closing octave gap. A rotation shifts those four steps left; `pcs_from_c` starts at 0 and cumulatively adds the first three rotated steps. It is a C-anchored scale-mode record, not the harmonic `PcStack` order introduced in slice 01.

All 14 orbits have four legal standalone rotation indices, 0 through 3. Only Q676 and Q686 have two distinct rotated step sequences; the other 12 have four, for 52 distinct modes. Canonical snapshots retain the first occurrence of each step sequence. For Q686 this means canonical rotations 0 and 1, while standalone rotation 2 remains a legal mode with the same steps as rotation 0 and display label M3. Do not mistake distinct count for the constructor's rotation bound.

Multisets are not globally unique. The independent calculation finds collisions Q777/Q877, Q787/Q786, Q686/Q688 and Q878/Q876, matching the source's deliberate `verify_multiset_uniqueness().is_err()` expectation. A valid snapshot must match its own orbit's canonical modes and facts; a global uniqueness test would reject legitimate data.

Useful future fixture cases, under the approved design:

- Rebuild the exact four Summit modes and both Q686 distinct modes; preserve the default empty parent list.
- Reject rotation 255, contradictory steps or anchored PCs, wrong array lengths and unknown fields through actual ingestion. Accept all standalone indices 0 through 3, including repeated symmetric modes.
- Reject missing, duplicated or reordered canonical modes in an `OrbitModes` snapshot, even when each individual mode is valid. Reject wrong multiset or cluster, including a valid other orbit with the same multiset.
- Accept a validated contained parent subset without inventing exhaustive search metadata. For Summit, C and F major pentatonic are valid examples; sort a supplied reversed subset by the approved nested-list keys. Reject a valid but non-containing parent and duplicate records.
- Preserve exact canonical coverage `4/n`; equivalent fractions such as `8/10` do not validate the cached wire record. Test root 255, empty and 256-entry input, duplicate/out-of-range PCs, mismatched type/tonic pattern and false cardinality/denominator before any method can report infinity or truncated counts.

The existing root-authored `mode_bounds.rs` and debug/release outputs under the first diagnosis slice already reproduce unchecked metadata boundaries. Reuse those pointers for history; do not copy them or claim new execution.

## Canonical graph fixture recipes

The independent mathematical enumeration gives 228 legal sets and 600 undirected edges. The first sorted chord is `[0, 1, 4, 6]`; its neighbor indices are `[1, 4, 12, 114]`. Therefore edge `(0, 1)`, non-edge `(0, 2)` and out-of-bounds index `228` are concrete fixture coordinates. These calculations use all 495 sets, all permutations for interval legality, and the stated one-semitone adjacency relation; they do not call the production enumerator or graph API.

Create eventual negative inputs by mutating a fresh actual serialization of `BaseSpace::new()` at the accepted predecessor. Keep one mutation recipe per discriminator rather than preserving duplicate complete graph snapshots.

| Mutation of canonical serialized graph | Required outcome under the approved contract |
| --- | --- |
| Replace one chord with a duplicate of another, leaving 228 slots | Recoverable serde error |
| Replace one chord with valid non-OTH set `[0, 1, 2, 3]` | Recoverable graph error; generic PcChord itself still permits that set |
| Remove a vertex and its row, or append a vertex and row | Reject incomplete/extra canonical population |
| Swap vertices 0 and 1 and consistently remap all rows and neighbor indices | Reject an isomorphic graph in noncanonical indexed order |
| Remove edge 0→1 only | Reject asymmetry |
| Remove edge 0↔1 in both directions | Reject an incomplete graph, even though remaining rows are symmetric |
| Add non-edge 0↔2 symmetrically | Reject illegal adjacency |
| Append a second neighbor 1 to row 0 | Reject duplicate edge |
| Add neighbor 0 to row 0 | Reject self edge |
| Put 228 in a neighbor list | Return error before graph traversal/indexing |
| Remove or append an adjacency row | Reject outer shape mismatch |
| Reverse row 0's neighbor order | Reject noncanonical ordered adjacency under the approved exact-comparison contract |
| Supply empty chord/adjacency arrays | Reject a proper subset masquerading as complete BaseSpace |
| Omit a required field, use an unknown field or wrong element type | Ordinary recoverable serde error |

Positive controls matter: canonical actual serialization round-trips and still gives 228 vertices, 600 edges and the retained distance/path-count behavior. Reordering JSON object keys is harmless. Reordering PCs within a single chord can legitimately canonicalize through the checked unordered `PcChord` decoder; that is different from reordering the indexed vector of chords. The graph comparison must inspect validated decoded values without indexing untrusted adjacency first. No public generic-graph constructor or invalid-serde loophole is proposed for future small-graph centrality tests.

## Revalidation still required

After slice 02 acceptance, pin its actual commit and inspect every changed metadata dependency. Recheck `QuintalError` shape/source conversion, checked PcChord/ChordScale serde, private accessors and fiber `Result` wiring. Then derive the full current caller population, settle the final source-specific implementation packet and fresh gates. This readiness work does not issue that packet, create slice 03 ledgers or transfer source/build ownership.

The source-grounded nine-template/default ordering facts, expected mode records, parent counts and graph mutation coordinates are available now. Their application to the actual accepted predecessor and candidate requires real public constructor/serde/native feature tests later. No acceptance is inferred from this document, a Python oracle or a successful source read.
