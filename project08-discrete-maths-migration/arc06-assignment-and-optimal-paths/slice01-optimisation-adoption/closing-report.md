# Project08 · Arc06 · Assignment and optimal paths · slice01-optimisation-adoption

[Plan](slice-plan.md) · [Assignment](cc-prompt.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

## Decision

Accepted locally on 24 December 2026. The reviewed provider is `62ab685055a23771f5e443b04b2fdffa5b18e513` and the consumer is `201904aa3839ca167e4ec9439985611cf7d9b29a`. Entry was `8e6cd5266a6b7bc0298403eef1754bc609b44ad7` and `24226d8cda266404ed5bc38cf1ba947bc31a769c` respectively. The public comparison is mt-rs 0.7.3 at `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef`. The CC patch has SHA-256 `558b536a901ad4c864345794076e5ca9f92e88b8098e70c59bbd6034f57bf30d`. Both projects review one consumer change. Preserve the distinction between local evidence and the pending registry gate.

The DM provider is the sole owner of rank matching, general L1, nonnegative checked addition and ordered top-K paths. I asked CC to preserve the early length check before any input-sized allocation. The caller retains Note spelling, ascending voice invariants, candidate eligibility, validation precedence and typed errors. Signed differences fit in i16 because the Note domain is −116 through 3210 semitones. No version, lockfile or published dependency change.

## Delivery checks

I ran the consumer from clean Git exports with isolated Cargo configuration. Both compilers resolved the locked package ID and exact manifest through the checkout action. I ran the action's actual shell step locally, including refusal to overwrite an existing patch. The ordinary version dependency and Cargo.lock stayed unchanged. Hosted CI for these new commits is pending.

Stable passed cargo fmt, make lint, make docs and make coverage-check. I ran cargo test --locked on stable and 1.91.0, with warnings denied. Counts sum reported passed tests across harnesses, including doc tests. The all row covers the workspace with all features. The remaining rows cover music-comp-mt with defaults, defaults disabled, and each named feature set with defaults disabled.

| Configuration | Stable | Rust 1.91.0 |
|---|---:|---:|
| all | 1113 | 1113 |
| default | 1018 | 1018 |
| none | 1018 | 1018 |
| midi | 1024 | 1024 |
| serde | 1040 | 1040 |
| midi,serde | 1046 | 1046 |

Integrated line coverage was 8,569 / 8,911 (96.16%). Standalone provider line coverage under cargo llvm-cov --locked --all-features was 830 / 873 (95.07%). The optimisation module covered 160 of 177 lines. The 90% threshold passed.

The unpatched make package-check failed at registry resolution for music-comp-discrete-maths. That remains a release blocker. I tested a separate disposable three-crate workspace using the exact exported provider, a versioned local path and offline caches. The staging copy added dm to workspace members and path = "../../dm" alongside the 0.1.0 dependency version in crates/mt. Both package checks and extracted clients passed. I checked the original pre-patch dependency records by comparing the locks inside the sealed archives against the actual archive checksums. Rust sources match the named Git commits byte for byte. Both metadata graphs point at the extracted manifests. The following SHA-256 values identify these staged archives only.

| Package | Rust files | Stable | Rust 1.91.0 |
|---|---:|---|---|
| music-comp-discrete-maths-0.1.0 | 13 | 3bfdabfcd70220325b0b1b412a8e3df3fa60f36afb8b423d3959bf873d44b472 | 81b37056937737276cec60b839862e011bade07861b0a528c6f9389137aaa8cb |
| music-comp-mt-0.7.3 | 157 | 511924e02104a3be59207e57f2efa52f4c942b39f47f5a317b5012e7bb304965 | d06727a88eeaf1d2e104160d214f9459005d4f2d78de03c35aea3c56cf1b5fcd |
| music-comp-mt-cli-0.7.3 | 4 | 0d2193e341d916b9d96299a51f7de83e5f7716d873fe5ad119801d36ea2ad536 | f7d46608f52bcb08c240a9d1200e78afeaf4498281b0d58293e255efa43b7d85 |

### Coverage accounting

The graph source was identical across the inspected builds (SHA-256 `8b41e98ed886469c6bab5d5e1f85cefc941a2466a96b731b40d1c6e7492861a1`). I compared cargo llvm-cov 0.6.21 report --json segments and function records for the standalone and integrated runs. The standalone suite executed the Graph::edges filter ten times. The integrated report omitted that closure. The only segment positions present on one side were line 147, columns 37, 38, 41 and 42 (the i < j predicate). The files reported 235 of 244 versus 208 of 243 lines respectively. Standalone tests exercise additional operations.

I also used llvm-cov export with each original Arc05 mt.profdata file and its nine test binaries. Both covered 208 lines of graph.rs. Only CDC's profile included that extra closure, with zero hits. This identifies the one-line difference. It leaves the reason for differing generated coverage records open. Inspect function records as well as line totals when repeating this check.

I repeated that comparison for the two integrated Arc06 profiles. My result was 8,569 / 8,911 and CDC measured 8,569 / 8,912 (96.15%). Both cover 208 graph lines. Again only the four positions of that zero-hit closure appear in the second export. The profiles agree on the covered count and pass the same floor.

A separate llvm-cov export --dump of my Arc06 profiles identified five unmatched records for memchr in the integrated run and ten for petgraph, hashbrown and foldhash in the standalone run. The warnings concern dependency records. Preserve them when checking toolchain reproducibility. Both configured line thresholds passed.

## Regression and music

The [replay.sh](artifacts/replay.sh) transcript compares 0.7.3, the immediate entry pair and the integrated commits. All three agreed on the following observations.

- 4,369 assignment pairs including signed extremes, ties and spelling, 26,244 physical chord pairs with 24 permutations, 108 melody requests including invalid cases and 228 returned paths in order. The public transcript SHA-256 was `e05e4109e6345d07bc0068436eff1f54e5860541073c58af726d790f15b01710`.
- All 228 graph vertices and 600 edges, 51,984 ordered pairs, 2,101,092 ordered shortest paths and centrality score bits matched. Graph SHA-256 was `a2e78b85fc5e88ed4774904b3892cf248dc2ae55903cf0ec6dbeb8a24c9c464b`. Wire SHA-256 was `c6220afabf58761f97c6f3c96365c831781d66622c2ba7cb0eded277b4978ca6`.
- Both geodesic selections, the nine-chord orbit progression and both harmonisation displays matched across versions, including MIDI bytes. The event reader checked all three new exports against their printed pitches and timing.

I compared the source and extracted implementations against the stored regression controls for 162,663 observation rows, 104 CLI lines and 64 dyad lines. The graph CLI matched in 7,018 lines across four distribution calls. I compared the distance matrix, ridge, geodesic and farthest examples, allowing line reordering in farthest. The three-way ridge tie remains a counterexample to uniqueness. Source and package clients repeated the assignment and graph transcripts. I also compared the complete source population of 10,668,000 ascending MIDI quartets against 0.7.3, including 3,494,016 complete bidirectional cycles.

The archived reproduction and the current harmony checks passed. Candidate enumeration and transport used `/private/tmp/paired-arc06.ltdpmBc0/pair.lpqOwL/target/debug/libmusic_comp_mt.rlib` with its adjacent deps directory, then `/private/tmp/discrete-maths-stage.wAAEC602/client-target/debug/deps/libmusic_comp_mt-06f107af1c9b1020.rlib`. The separate MIDI reader ran in each case. The stable and minimum-version staging roots were `/private/tmp/discrete-maths-stage.wAAEC602` and `/private/tmp/discrete-maths-stage.04ACpe8Z` respectively. These are temporary evidence paths. The original Four Returns walk matched all 49 rows. The generated MIDI matched the planning fixture byte for byte on source and extracted clients. A separate reader confirmed 13 attacks per voice, 52 total. This verifies the recorded output. Musical interpretation remains a listening question.

Guide 06 now points at quintal/fiber.rs line 224, verified against the l1_distance declaration. The file and line-range scan found no missing files or out-of-range source lines in 243 relative links under docs/skills. The full pass still needs to check that each old line reference describes the intended symbol.


## Ownership and historical coverage

[File reconciliation](artifacts/files.md) covers every Rust path in the inherited fork, project reference and final tree, including support code, private modules, CLI, examples and tests. Use this in conjunction with the Arc01–05 operation records. Those arcs own the underlying cyclic, coordinate, finite, traversal and graph primitives. They are not counted again. Here a site is a named production boundary performing or adapting the operation. Repeated calls, fields and independent test oracles are not additional sites. Paths below are relative to crates/mt/src unless qualified.

| Key | Entry symbol and history | Law, owner and disposition | Callers, witnesses and residual decision |
|---|---|---|---|
| O1 | quintal/fiber.rs · l1_distance (f723791) | Extract, positional_l1. Sum absolute differences in physical voice order. | Cycle edges in quintal/verification and quartal/voicing, O2 and public API. Four valid MIDI differences total at most 508. Verify both cycles and physical products. |
| O2 | voice_leading/min_l1.rs · min_voiced_chord_l1 (a0e30c9) | Delegate to O1. Uncrossing is exact for the ascending VoicedChord invariant. | Harmonization::new, ranked transitions, examples/geodesic.rs render_geodesic and render_geodesic_text, examples/orbit_progression.rs pick_next_chord and run. All 24 bijections independently tested. |
| O3 | voice_leading/mod.rs · minimal_movement (87956df, corrected 4871c6b) and checked_add_distance | Extract, rank_assignment. Pair by signed sound then original index. Its checked total absorbs the retired checked_add_distance helper. | Public caller, voice-leading tests and replay client. Restore source order and exact target spelling. Keep mismatch precedence and domain errors here. |
| O4 | harmonize/mod.rs · checked_add_movement (99414b6) and both example checked_total helpers (ecc80f0) | Extract, add_cost. Checked unsigned nonnegative prefix total. | Three adapters for Harmonization::new, geodesic render_geodesic and orbit_progression run. Keep error type and position. Also used within the provider. Check MAX + 0 and MAX + 1. |
| O5 | harmonize/viterbi.rs · top_k_viterbi (7c89f63, 99414b6) | Extract, top_k_layered_paths. Ordered multiset by cost then reversed candidate indices. | harmonize_melody via O2. Cartesian products test ties and multiplicity. Provider checks overflow before pruning. Rebuild checked Harmonization values locally. |
| R1 | harmonize/canonicalize.rs · canonicalize_melody (7c89f63) | Retain pitch interpretation, register and validation order. | harmonize_melody must reject invalid input before shortcuts. Coordinate primitives have earlier owners. |
| R2 | harmonize/candidates.rs · candidates_for_top and shift_to_top (7c89f63) | Retain eligibility and prescribed top voice. | harmonize_melody. Equal chord values at distinct candidate positions must survive O5. Register and family choice determine legality. |
| R3 | harmonize/mod.rs · Harmonization::new and deserialization (99414b6) | Retain checked construction and cache validation. | Public factory, O5 and wire clients. Recompute through O2/O4. Malformed caches exercise precedence. |
| R4 | examples/geodesic.rs · render_geodesic (06fec42) | Retain greedy register and endpoint policy. | run uses graph paths plus physical distance O2 and O4. Compare fixed route and selected route. |
| R5 | examples/orbit_progression.rs · pick_next_chord (c1f17b5) | Retain first admissible tied musical placement. | run, equal-cost selection test and nine-chord MIDI replay through O2 and O4. |
| R6 | counterpoint/mod.rs · staff_coordinate and vertical_interval (d5add36) | Retain interval family and first-species rules. | check_first_species distinguishes staff displacement and signed sound. Enharmonic and wide-note tests. |
| R7 | figured_bass/mod.rs · realize (3021dbd) | Retain figure resolution and key letter defaults. | Public bass realization tests. Prior coordinate owners supply arithmetic. A pitch class alone cannot choose the spelling. |
| R8 | examples/support/mod.rs · tempo_for_bpm (ecc80f0) | Retain integer division and nonzero 24-bit SMF field policy. | Geodesic and orbit examples check arguments and encode MIDI. 120 BPM yields 500,000 microseconds per quarter. Boundary tests include 4 and 60,000,000. |

This slice records 13 distinct operations at 18 entry sites. The newly counted inherited subset is zero in all four categories.

| Disposition | Operations | Entry sites | Keys |
|---|---:|---:|---|
| Extract | 4 | 7 | O1, O3 (two sites), O4 (three sites), O5 |
| Delegate | 1 | 1 | O2 |
| Retain | 8 | 10 | R1–R8. R2 and R6 each have two helpers. R3 counts the checked factory once, including its deserialization caller. |
| Unresolved live | 0 | 0 | The retired timing code has no current callers. |

Original chord, scale, pitch, interval and note laws belong to earlier slices. The former rustmt command moved through cb053f5 and d906a88. Current CLI presentation and formatting, example I/O, lookup constants, error types and test fixtures have no additional optimisation algorithm. Deleted duration and playback methods are a separate open scope decision with zero live uses.

These keys refer to music-comp/mt-rs at the immediate entry revision. Log history across moves, symbol introduction and blame distinguish the newer Duncan McGreggor work from the 2020 Ozan Kaşıkçı fork. The provider is a fresh generalisation. Its NOTICE.md traces the source paths. Preserve the existing MIT texts, including the original permission notice. No dependency code was copied.


## A listening check

[Return MIDI](artifacts/return.mid) · [Printed progression](artifacts/return.txt) · [Movement order](artifacts/melody.mid) · [Functional order](artifacts/functional.mid)

Listen to the second voice in the first change. G3 falls to F♯3 while C3, D4 and A4 stay still. The next change moves only A4 to G♯4. At the end, the open fifths return a semitone below the opening. The orbit has come home while every voice has shifted.

| Position | Orbit | Bottom to top | Step cost |
|---|---|---|---|
| 1 | Q777 | C3 G3 D4 A4 | 0 |
| 2 | Q786 | C3 F♯3 D4 A4 | 1 |
| 3 | Q686 | C3 F♯3 D4 G♯4 | 1 |
| 4 | Q776 | C3 F♯3 C♯4 G♯4 | 1 |
| 5 | Q787 | A♯2 F3 C♯4 G♯4 | 3 |
| 6 | Q786 | A♯2 F3 C♯4 G4 | 1 |
| 7 | Q686 | C3 F♯3 D4 G♯4 | 5 |
| 8 | Q786 | B2 F♯3 D4 G♯4 | 1 |
| 9 | Q777 | B2 F♯3 C♯4 G♯4 | 1 |

The eight steps spend 14 semitones of movement. The endpoint distance is just 4. I chose the orbit sequence and starting register. The orbit example picks the next voicing greedily. This is a witness for that local rule. A global minimum over all placements is a different question.

The separate harmonisation example ranks complete progressions over C4 D4 E4 D4 G4 A4 C5, with the upper harmony voice an octave below. The least movement in the combined search is 26, compared with 38 for each single family. The two presentation modes produce the same MIDI for this particular melody. No general equivalence of functional and movement ranking follows.

### Reproduction

From this slice use [replay.sh](artifacts/replay.sh) with local clones containing the pinned revisions, a stable Rust toolchain, Python 3, standard shell utilities and the locked dependencies.

```bash
bash artifacts/replay.sh "$HOME/lab/music-comp/discrete-maths" "$HOME/lab/music-comp/mt-rs"
```

The script exports the three revisions separately. It compares [public operations](artifacts/music6.rs), [graph transcripts](artifacts/graph-proof.rs), [serialized values](artifacts/wire.rs), the two earlier geodesic routes and [these performances](artifacts/perform.sh). The [event reader](artifacts/events.py) checks MIDI tracks against all nine voicings, then 77 harmonised positions per presentation, including pitches, timing, note releases and channel separation. It targets these fixtures only. The original Four Returns proof remains in the discrete-maths planning worktree.

### A second check on ranking

[CDC's independent musical enumeration](artifacts/musical-oracle.rs) uses the public inversion cycles to assemble all 384 single-note candidate lists (128 MIDI targets in three scopes). It builds the entire search space for C4 E4 G4 at zero offset. Across both families together and each separately, that is 4,389,760 three-chord paths. Sorting them by motion then last-to-first indices provides an independent answer for K = 0, 1 and 25. Only this verifier pays for complete enumeration. It also compares 4,900 four-voice pairs with all 24 assignments each. The stored copy is formatted with rustfmt.


## CC · Intake

### Arc06 paired adoption · CC intake

Provider 62ab685055a23771f5e443b04b2fdffa5b18e513, consumer 24226d8cda266404ed5bc38cf1ba947bc31a769c. Canonical planning DM 7b33887c36e362d71c259e96b6351d2f130e89e5 and mt af447234013ddd5b4422e631141683a24dfd5e05. The two installed prompts match the frozen previews byte-for-byte. Private exports only, isolated Cargo home with registry linked and exact provider path patch. No shared writes.

Read complete paired prompts, slice plans and ledgers, Arc06 plans/ledgers, accepted provider implementation and tests, provider CDC verification and close, source inventory files.md (249 lines), repository CLAUDE.md, relevant project delivery contracts and skill guidance. Read voice_leading modules and tests, quintal/fiber positional distance and verification callers, quartal delegation, harmonize public factory/validation/wire and candidate/canonicalization/DP bodies, examples' checked totals and rendering, affected tests, README and guides 06/07/09/12. Full caller search in callers.txt has 128 matching lines. Reviewed source history with log --follow and blame, including original fork. Recovered truncated initial skill output by reading the named guidance sections. No unresolved contract gap.

#### Contract readback

- quintal/fiber.rs l1_distance compares corresponding ascending MIDI voices, max 508. Quartal and verification delegate; preserve their behavior. min_l1.rs's 24 permutations can be replaced by positional_l1 on these carriers by uncrossing. Independent permutations remain in tests.
- voice_leading/mod.rs maps signed Note sounds via rank_assignment, then reconstructs exact original notes in source order and signed i16 differences. Map typed length/overflow errors to unchanged public errors; passive serde records remain unchanged.
- harmonize/viterbi.rs retains K histories with stable cost/colex order. Provider top_k_layered_paths preserves candidate indices and multiplicity, checks every retained prefix before pruning and reports destination layer. Rebuild through Harmonization::new and map overflow to its public error. canonicalize and candidates retain validation and placement order, including before zero-K shortcuts.
- harmonize/mod.rs and examples geodesic/orbit_progression checked_total use add_cost, preserving domain errors and positions. No duplicate generic checked-add or rank/DP implementation. Musical candidate generation, rendering and physical greedy choices remain local.
- Project01 S01 provider operations reach live consumers with ordinary versioned dependency and exact CI/docs pin. S02 independent musical permutation/path and error witnesses remain. S03 inventory, attribution and docs checked against changed ownership. S04 full paired package/native proof owned by Sophie and CDC. S05 composed historical and musical proof independently pending.
- Project08 S01 preserve signed/enharmonic source-order assignments, positional MIDI equality, errors and passive wire. S02 preserve ordered ranked paths and overflow precedence. S03 preserve factory/serde validation and example policy, update docs and pins. S04 independent inventory/lineage with Sophie. S05 native/staged, public/current, graph, physical, CLI, wire and existing music proofs remain independent.

## CC · Implementation and proposed evidence

### Arc06 paired adoption · CC proposed delivery

Consumer 24226d8cda266404ed5bc38cf1ba947bc31a769c, accepted provider 62ab685055a23771f5e443b04b2fdffa5b18e513. Candidate mt.patch SHA-256 558b536a901ad4c864345794076e5ca9f92e88b8098e70c59bbd6034f57bf30d. See intake.md for canonical planning pins and reading. Sophie owns live integration and CDC independently verifies. No shared source, index, remote or version mutations were made.

#### Files and ownership

- crates/mt/src/quintal/fiber.rs delegates positional MIDI distance to positional_l1. Four u8 voices imply a maximum 508, and checked conversion preserves the u32 API. Quintal and quartal verification retain their musical policy.
- crates/mt/src/voice_leading/mod.rs maps full signed sounds to rank_assignment and reconstructs exact original notes and spelling. The length guard precedes allocation. The note coordinate extrema are −116 and 3210, so signed i16 movement differences fit. Typed errors retain existing public values and text. Passive wire records remain unchanged.
- crates/mt/src/voice_leading/min_l1.rs delegates to the positional adapter. Ascending MIDI makes rank pairing optimal. crates/mt/tests/voice_leading/test_min_l1.rs retains an independent 24-permutation oracle for 36 ordered sample pairs.
- crates/mt/src/harmonize/viterbi.rs delegates bounded ranking and reconstructs original chords through Harmonization::new. Candidate order and multiplicity remain intact. An independent 18-path musical fixture checks colex ties, complete outputs and several K values. crates/mt/src/harmonize/mod.rs maps provider add_cost overflow into the existing position-bearing error. Existing MAX success and overflow controls remain to prove the consumer accepts a finite maximum and translates errors.
- crates/mt/examples/geodesic.rs and orbit_progression.rs use add_cost for their existing checked_total error adapters. Physical register selection, greedy tie policy, rendering and I/O remain local.
- README.md, guides 06, 07, 09 and 12 describe the provider and musical ownership accurately. Guide 06's positional source anchor moves to fiber.rs#L224. The guide 09 fixed-24 production claim and local ranking ownership were corrected. Rustdoc for min_l1 reflects the shared positional adapter.
- .github/actions/discrete-maths/action.yml and both references in docs/discrete-maths-development.md pin the accepted provider. No manifest or Cargo.lock changes were needed. No direct petgraph dependency was added.

Full current/inherited file inventory is Sophie's files.md. Checked its affected rows and caller search in callers.txt. Candidate/canonicalize/functional and CLI paths retain domain policy and public wrappers; counterpoint, figured bass and other musical types retain named rules. Tests remain independent witnesses. Graph distance and physical/register searches retain their distinct contracts. Timing helpers in retired code remain a separate CTO decision.

#### Provenance

Git log --follow and blame attribute the voice-leading rank implementation and fixed L1 to Duncan McGreggor, including 4871c6b; the module originated at 87956df and the directory move is cc84e27. Harmonization's historical sketch 7c89f63 and checked result 99414b6 precede the adopted adapter. The examples' checked output history includes ecc80f0. The original fork 20c9f2a predates these current modules. Existing MIT notices and licences are preserved; provider NOTICE links the exact musical witness. No generic implementation was copied back into mt-rs.

#### Focused evidence

check.sh and check.log record commands and exit 0 for both stable 1.95.0 and exact 1.91.0.

- cargo +TOOLCHAIN fmt --all -- --check
- cargo +TOOLCHAIN clippy --locked --workspace --all-targets --all-features -- -D warnings
- cargo +TOOLCHAIN test --locked -p music-comp-mt --all-features --lib — 115 passed
- The same package/features with --test tests and filters voice_leading::, harmonize::, quintal::test_fiber — 21, 23 and 23 passed respectively
- The same package/features with --example geodesic and --example orbit_progression — 11 and 13 passed
- RUSTDOCFLAGS="-D warnings" cargo +TOOLCHAIN doc --locked --workspace --all-features --no-deps
- cargo +TOOLCHAIN metadata --locked --format-version 1 — provider path identifies the accepted private export at version 0.1.0, petgraph registry ID is 0.8.3 and mt is 0.7.3 on both toolchains. The provider patch exists only in the private Cargo home.

Initial all-target draft checks failed with E0425 for a test-only import and E0689 for an untyped test fixture. Both were corrected before the final patch and all focused gates passed. Fresh baseline git apply --check and apply succeeded, followed by exact tree equality. The lock and manifests compare byte-for-byte with the baseline.

#### Proposed ledger dispositions

| Project01 | Proposed evidence |
|---|---|
| S01 | All four provider operations reach live adapters. Exact action/docs pin and locked package identities verified. |
| S02 | Independent permutation and complete-path musical tests pass. Existing spelling, validation and error controls pass on both compilers. |
| S03 | Source history and affected inventory rows reviewed. Docs and source anchors updated. Full installed inventory belongs to Sophie. |
| S04 | Focused dual-toolchain gates pass. Full native/staged package and coverage histories remain independent. |
| S05 | Existing public/physical/graph/CLI/wire and music witnesses remain for exact-pair independent review. |

| Project08 | Proposed evidence |
|---|---|
| S01 | Signed/enharmonic source-order assignment and positional MIDI adapters preserve public errors and passive records. Independent 24-permutation samples pass. |
| S02 | Musical complete-path oracle and original stable tie controls pass. Provider tests own synthetic arithmetic/overflow and the adapters test translation. |
| S03 | Existing validation, factory/wire, physical selection and example tests pass; docs and exact provider pins updated. |
| S04 | Focused gates pass. Sophie and CDC own full native/staged/coverage histories and registry boundary. |
| S05 | Full graph, physical, CLI, wire, existing-music and installed-child comparisons remain pending independent reproduction. |

No provider defect was found in the focused work. The known Q686 unique-stability diagnostic remains unchanged. The full fixes pass, unpatched registry gate and installed-child review remain separate. These are proposed dispositions only.
