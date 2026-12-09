# CC implementation assignment: checked OTH metadata and canonical graph ingestion

Prepared initial assignment, 2026-12-08. **Not issued.** Root reviews, commits/pins this packet and explicitly transfers source/build ownership before execution. After issue this prompt's path/content is immutable; any correction receives the next numbered slice-root prompt.

## Assignment and authority

Implement Project 07 / Arc 02 / Slice 03, arc criterion A11, under the already authorized whole Rust audit/remediation/release 0.7.0 project. The usable improvement is reliable public metadata construction and machine ingestion: invalid mode/parent/cache/topology data returns an error before methods format false facts, report infinite coverage or traverse invalid indices. Preserve useful current musical, graph and CLI behavior. Return a frozen, tested, self-reviewed candidate for independent CDC review; do not claim integration, publication, whole-finding or project acceptance.

Source is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`, branch `release/0.7.x`, accepted HEAD `87f3d086df0ca023aa904a87db2cde8c0ff364da`. It is clean at preparation. Audit-time ignored Cargo.lock SHA256 is `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`; preserve it and dependency resolution. This is not a historical release lock. Revalidate actual source/dirty state at dispatch/recovery. Do not assume an in-progress tree or stale c5 interfaces.

Planning/slice home is `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/arc02-remediation/slice03-metadata-and-graph-ingestion`. The Operator selected Autonomous Mode with Expedited Mode, CDC `/root/cdc` OpenAI GPT 6.1 Sol High and CC `/root/cc` OpenAI GPT 6 Luna High. Root owns transport, Git/index/source integration/commits/push and publication. No CC/CDC commit, stage, stash, push, tag, release, external repository mutation or new agent dispatch. Root alone transfers exclusive `.7` source mutation and `.7/target` to CC; no concurrent builder. CDC uses its separate review target after final freeze. No extra budget/permission gate is introduced; existing independent and final Operator gates remain.

## Required reading and execution preflight

Use these exact absolute roots:

- `SKILLS = /Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`
- `SOURCE = /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x`
- `PROJECT = /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release`
- `ARC = PROJECT/arc02-remediation`; `SLICE = ARC/slice03-metadata-and-graph-ingestion`.

The substitutions below denote exact paths, not shell environment variables. Load full text in bounded reads; recover omitted/truncated portions. Existence, hashes, headings, grep hits, previous contexts' claims and this design summary are not full reading. Before dependent edits, record actual source/extent/conditional applicability and any gaps in `SLICE/artifacts/cc-intake.md`; record complete query coverage separately from text reads. Add a concise source-cited readback connecting scope, formulas, order, errors, schema and gates to intended code/tests. Especially explain why strict parent wire differs from its unordered factory, why standalone pattern validity differs from target containment, and why a default Octatonic tie must not gain the nested PCS key. If recovered context no longer contains a consequential contract, reload it. Gaps block affected work; after coherent preflight proceed under existing issue authority without a new confirmation.

| Order | Exact path/state | Scope | Purpose / deadline |
| --- | --- | --- | --- |
| 0 | SOURCE/CLAUDE.md; /Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/AGENTS.md | Required-full | Repository/layout instructions before work. Operator-supplied installed Rust 2.0.0 authority overrides the older repo symlink's priority; verify that required local symlink still resolves, disclose a missing prerequisite. Stale Core Trait: Notes prose is owned by the later core increment, not this change |
| 1 | SLICE/cc-prompt.md, slice-plan.md, ledger.md at root's issued planning pin | Required-full | Exact current assignment, nine immutable criteria, ownership and artifact/return rules before edits |
| 2 | PROJECT/project-plan.md: Definition of done and boundaries; Binding Open Tone Harmony acceptance; Workflow, authority and ownership; PROJECT/ledger.md all rows; ARC/arc-plan.md current status, approved sizing refinement and second usable increment bubble-up/integration; ARC/ledger.md all rows | Required-section, complete named sections/rows | Higher-scale scope, P01 done/P02–08 open, A01/A02 done/A11 open; no inherited release acceptance |
| 3 | ARC/metadata-design.md | Required-full | Binding approved metadata choices. Its c5 reconnaissance/revalidation prerequisites are historical; this prompt and current revalidation identify actual 87f |
| 4 | ARC/metadata-readiness.md: Exact parent templates, types and ordering; Modes and dependent snapshot cases; Canonical graph fixture recipes | Required-section, complete three sections | Source-defined patterns, exact ties/counts and negative controls; no retrospective Rust run |
| 5 | SKILLS/rust-guidelines/SKILL.md, guides/11-anti-patterns.md | Required-full; chapter 11 before implementation | Installed Rust 2.0.0 authority, full mandatory safety net; repo assets/ai/rust is complementary, not a substitute |
| 6 | SKILLS/rust-guidelines/guides/02-api-design.md API-18/20/39; 05-type-design.md TD-05; 03-error-handling.md EH-01/04/09/10/12/19; 13-documentation.md DC-01/04/05 | Required-section: complete named patterns/examples/rationale | Checked dependent state, exact errors/source, optional serde, public summaries/examples/Errors before corresponding code/docs |
| 7 | SKILLS/work-verification/SKILL.md and guides/01-ledger-discipline.md through 05-independent-verification.md; SKILLS/testing/guides/01-testing-discipline.md and 03-validation-gates.md; SKILLS/project-management/guides/04-closing-slices.md; 02-canonical-planning-worktree.md sections Existing records and supporting evidence, Slice iteration filenames and preservation | Required-full for named standalone files; required-section for the two PM02 sections | Attestation vs reproduction, nine-row silent-drop check, original acceptance wording, truthful native evidence and return/inventory/bubble-up |
| 8 | SOURCE/crates/mt/src/quintal/{modes.rs,base_space.rs,types.rs,error.rs,fiber.rs,stack.rs,mod.rs}; SOURCE/crates/mt/src/quartal/{types.rs,error.rs,modes.rs,mod.rs}; SOURCE/crates/mt/src/scale/scale_type.rs | Required-full at accepted 87f before editing their dependents | Actual checked getters/errors/serde; current metadata factories/wire; graph assumptions; wrapper/export visibility |
| 9 | SOURCE/crates/mt/src/quintal/orbit.rs through the complete Orbit::representative body and ALL_ORBITS declaration; SOURCE/crates/mt-cli/src/cli.rs complete CliError, run_oth dispatch, run_oth_modes, run_oth_orbits, run_oth_parent_scales, run_oth_export, run_oth_verify and metadata unit-test bodies; SOURCE/README.md all five complete Open Tone Harmony Rust fences and adjacent affected migration prose (only the mode-analysis fence changes here) | Required-section, full owning items including definitions needed to use them | Real 14 recipes, two raw Result callers, separate custom DTOs, actual public examples |
| 10 | SOURCE/crates/mt/tests/quintal/{test_modes.rs,test_base_space.rs}; SOURCE/crates/mt/tests/quartal/test_modes.rs; SOURCE/{Cargo.toml,crates/mt/Cargo.toml,crates/mt-cli/Cargo.toml}; SOURCE/Makefile test/lint/docs/coverage-check targets | Required-full tests/manifests; required-section complete Make targets | Preserve existing assertions/features and know native gates; fragile coverage wrapper remains later RUST-013 |
| 11 | SLICE/artifacts/queries.json plus both complete logs; SLICE/artifacts/source-revalidation.json; ARC/artifacts/metadata-prerequisites/{derive_oracles.py,oracles.json} | Required-data for full structured population, full derivation body for meaning | Replay exact tracked-source metadata/graph queries, inspect all hits and owning affected bodies. Oracle: all 14 records/52 modes/four complete ordered parent lists/templates/collisions/graph coordinates, not a sample. Inspect provenance; do not equate Python with Rust execution |
| 12 | PROJECT/arc01-diagnosis/slice01-oth-representation/artifacts/cdc-public-probe/{geometry-oracle.py,src/bin/geometry.rs,geometry-oracle.json,geometry-release.log} | Conditional: load complete method/consumer and summary JSON before adapting or claiming retained independent all-pairs geometry proof; parse the complete GRAPH_JSON data record in geometry-release.log programmatically, retaining projection/coverage/results rather than dumping its huge single line | Existing 51,984-pair method. Any adapted consumer belongs in this slice's artifacts; never overwrite historical probes |
| 13 | ARC/slice02-checked-oth-operations/{cdc-verification.md,cdc-retrospective.md}, original audit report, other provisional designs and historical plans | Reference-only, except a concrete retained claim needs its exact identity/method loaded before reuse | Historical provenance and separate owners; not new instructions or fresh candidate results |

The full current metadata query has 162 hits/eight paths; graph projection has 245 hits/38 paths. These are baseline denominators, not numbers to force after new docs/tests. Replay `queries.json` commands, then run equivalent current-working-source queries after edits, preserving complete outputs/classifications and errors. Newly discovered changed caller/allowlist needs go to CDC/root before expansion. A structured hit projection is not a claim to read every unchanged geometry source; the graph public API/algorithm does not change. No blanket second audit.

## Applied guidance and accepted predecessor facts

CDC reloaded installed Rust SKILL/full chapter 11, complete API-18/20/39, TD-05, EH-01/04/09/10/12/19 and DC-01/04/05; framework/test/verification/prompt-authoring contracts govern this packet. Apply them concretely:

| Rule | Applied decision | Proof |
| --- | --- | --- |
| TD-05 / API-39 / AP-06 (MUST/AVOID) | Existing private metadata fields are insufficient when factories and derived Deserialize bypass dependent invariants; every public/wire route validates | Actual constructor and JSON negative tests, then safe getter/Display/traversal use |
| EH-01/04/09/10/12/19 / AP-09/25/33 | Typed recoverable rotation/parent/target failures, lossless source chain, contextual CLI propagation; no silent empty fallback or user-data expect | Exact variants/precedence/source and real callers |
| API-18 | Optional serde only, preserve valid shape/enum spelling, validate caches rather than trusting derives | Four isolated library TEST states and actual wire positives/negatives |
| API-20 / DC-01/04/05 | Precise affected public summaries/examples/Errors, musical order and canonicalization rules | Actual rustdoc tests and complete actual README consumer |
| AP-23/27/43 | Reuse current patterns/canonical computation; no graph rewrite, generic graph builder, dependency or broad optimization | Delta/allowlist review and geometry preservation |
| Testing 01/03; verification 01–05 | Independent arithmetic and discriminating negative inputs, fresh binding gates, all nine immutable criteria, truthful evidence strength | Full row walk/source-pinned receipts, independent CDC acceptance later |

Current PcChord::new validates raw PCs, sorts them and rejects duplicates; it permits non-OTH sets. Its wire canonicalizes unordered valid PCS. VoicedChord validates physical MIDI/order and permits repeated PCs; ChordScale projection and fiber operations are fallible. ChordScale wire is strict about sorted PCS/indexed steps. PcStack stores validated traversal, with distinct quintal/quartal selection policies unchanged. These protected interfaces and enum mappings are accepted dependencies, not edit targets. ModeError currently includes FiberModeMismatch/MultisetCollision/InvalidStepSum; retain those existing variants and safe-reference verification behavior, adding only the rotation variant below.

## Binding implementation contract

### 1. OthMode derives its arrays

In `quintal/modes.rs` change the public factory to:

```rust
pub fn new(orbit: Orbit, rotation: u8) -> Result<Self, ModeError>;
// Add to ModeError:
InvalidRotation(u8)
```

Reject rotation above 3 first, using that exact variant. For legal values obtain the existing orbit representative sorted chord-scale steps, rotate left by rotation and compute PCS `[0,s0,s0+s1,s0+s1+s2]`. Store only derived arrays; retaining them privately is fine. No public supplied-array factory/unchecked alternative. Preserve Copy/Eq/Ord/getters/Display. Existing `orbit_modes` loops 0..4, builds each checked mode with a precisely documented closed-index invariant, deduplicates by steps retaining the first rotation, computes the same multiset/cluster and keeps parents empty. `all_modes`, filters and quartal wrapper remain infallible with their current signatures.

All 14×4 = 56 standalone indices are valid, including repeated symmetric rotations 2/3 for Q676/Q686. Canonical distinct snapshots have two modes for those two orbits and four for the other 12, total 52. A valid Q686 rotation 2 displays M3 even though its arrays equal rotation 0. Do not confuse standalone bounds with distinct count.

Use existing steps helpers, not stack intervals: mode steps are cyclic sorted-scale gaps including wrap and sum 12. `pcs_from_c` is cumulative modal order normalized to start PC 0, omitting terminal octave, not a PcStack or physical voice sequence. Q777 r0: steps[2,5,2,3], PCs[0,2,7,9]; r1: [5,2,3,2]/[0,5,7,10]. Q686 r0 and r2: [2,4,2,4]/[0,2,6,8]. Preserve the mechanical provisional cluster precedence and raw `step_size_multiset` utility for arbitrary supplied arrays.

Preserve serialization keys `orbit`, `rotation`, `steps`, `pcs_from_c` and exact enum spelling. Replace Deserialize with a feature-gated deny_unknown_fields Wire, call new, compare both supplied arrays exactly, return computed object only on agreement. Wrong-but-positive/arrays summing to 12 are still errors. Do not normalize contradictory dependent caches or reject symmetric standalone indices.

### 2. ParentScale validates pattern/root, derives coverage

In the same owner introduce/re-export through quintal/mod.rs:

```rust
pub fn new(scale_type: ScaleType, root: u8, pcs: Vec<u8>)
    -> Result<Self, ParentScaleError>;
pub fn parent_scales(pcs: &[u8; 4]) -> Result<Vec<ParentScale>, ParentScaleError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParentScaleError {
    RootOutOfRange(u8),
    WrongCardinality { expected: u8, actual: usize },
    PitchClassOutOfRange(u8),
    DuplicatePitchClasses,
    PatternMismatch { scale_type: ScaleType, root: u8 },
    InvalidTarget(QuintalError),
}
```

Use the existing manual Display/Error style or already available thiserror without a dependency change; exact categories/payloads/precedence are binding. Display provides concrete context. Error::source for InvalidTarget exposes the original QuintalError; `From<QuintalError>` maps losslessly to InvalidTarget. No serde derive/error-wire protocol is needed for either error enum. Preserve existing ModeError traits; new ParentScaleError must support Error+Send+Sync+'static.

Factory order: root 0..11; exact expected cardinality using usize before any narrowing; first out-of-range raw PC in input order; sort then duplicate check; named pattern/root equality. A 256-element vector reports actual 256, never narrowed 0. Inputs are raw, not modulo-normalized. Accept unordered valid input and return canonical sorted distinct PCS. Store only type/root/PCS; derive cardinality, exact **unreduced** coverage_ratio=(4,n), finite display f32=4/n. No independently writable cache survives.

Reuse/share the existing nine search templates in their existing order, as fully specified in metadata-readiness: major/minor pentatonic (5), Ionian diatonic (7), ascending melodic minor (7), harmonic minor (7), whole tone (6), blues (6), two octatonic orientations (8). Constructor additionally accepts existing Chromatic type with all 12 PCs, at any recorded root 0..11; do not add it to default search or force root 0. For Octatonic accept either orientation at that root. Avoid two conflicting tables: a shared private pattern representation/helper can serve search and validation. Do not add new modes/patterns. Diatonic root denotes the existing Ionian basis, not a Dorian tonic without a mode field.

Standalone factory proves the named pattern/root, not containment of an unspecified chord. The raw query first uses PcChord::new(*pcs), mapping to InvalidTarget; valid non-OTH four-PC sets remain legal. Then enumerate template-first/root 0..11, check all target PCs contained and build validated parents. Closed internal pattern/root generation has a precise proof if expect is retained. `all_parent_scales` remains an infallible 14-record collection using only closed valid representatives, with a documented precise expectation.

Default ordering is stable ascending `(cardinality, scale_type declaration order, root)`; cardinality ascending is exactly coverage 4/n descending. **No final PCS key in default search.** Keep stable template-order ties. For target [1,4,7,10], Octatonic root 1 first PCS[1,2,4,5,7,8,10,11], then[0,1,3,4,6,7,9,10]; adding PCS lex order would reverse them. Q777 target [0,2,7,9] has 13 matches, Q686[0,2,6,8] has 16, [0,3,6,9] has 20 and [1,4,7,10] has 20; compare complete ordered records, not only counts or monotonic coverage. All 14 per-orbit counts remain in the retained oracle.

Serialize the existing six keys in existing field order: `scale_type`, `root`, `cardinality`, `pcs`, `coverage_num`, `coverage_den`; computed facts are canonical. A private Serialize helper or SerializeStruct is suitable. Deserialize a deny_unknown_fields six-field Wire, call the factory, compare supplied PCS with canonical sorted output, and require supplied cardinality == canonical length, coverage_num == 4 and coverage_den == canonical length. **Strict wire rejects unsorted PCS even though the factory accepts an unordered set.** Reject false/zero/wrapped caches and equivalent fractions 8/10,1/2,1/3 when canonical 4/5,4/8,4/12 is required. Do not silently repair contradictions. Keep this distinct from accepted PcChord's separate unordered wire normalization.

### 3. OrbitModes validates canonical modes and contained parent subsets

Preserve current private fields, Serialize keys/enum spellings, public getters and collection/filter APIs. Replace Deserialize with feature-gated deny_unknown_fields Wire using checked OthMode/ParentScale records. Rebuild `orbit_modes(&wire.orbit)` and require exact equality of multiset, cluster and **entire modes vector, including rotation/order/orbit**. Do not sort/dedup modes, accept a prefix, infer equality from count or use multiset identity as orbit identity. Real collisions Q777/Q877, Q787/Q786, Q686/Q688, Q878/Q876 remain valid; `verify_multiset_uniqueness` continues Err, not a new impossible success gate.

An empty supplied parent list remains empty/valid. A nonempty list can be any validated, non-exhaustive subset containing the named orbit representative's actual sorted four-PC set. Validate containment of every target PC; do not use arbitrary normalized-C rotated mode PCS as the target. Reject exact duplicates by `(type,root,PCS)`; same PCS at a different valid root/type remains distinct. Normalize this supplied subset by `(cardinality,type,root,PCS lexicographic)` and retain it, without filling missing exhaustive parents. This final PCS key applies **only here**, never to default search. Private serde construction suffices; no public snapshot builder. distinct_count remains derived from a checked canonical two/four-mode vector.

For Summit, C major pentatonic[0,2,4,7,9] and F major pentatonic[0,2,5,7,9] form a valid two-parent subset; reversed input normalizes to roots 0,5. A valid C# major pentatonic standalone parent is non-containing and rejected here. For Saddle, whole-tone parents rooted 0 and 2 can have identical PCS but are distinct records, not duplicates. A supplied duplicated full parent identity is rejected rather than deduplicated.

### 4. BaseSpace wire means the exact canonical indexed graph

In base_space.rs retain current Serialize, new/default/query signatures and ALL enumeration, adjacency, BFS and graph algorithms unchanged. Implement feature-gated Deserialize via deny_unknown_fields Wire `{chords:Vec<PcChord>, adjacency:Vec<Vec<usize>>}`. Build `canonical=BaseSpace::new()` and compare both decoded vectors exactly, including chord index order and neighbor order. On disagreement return serde::de::Error::custom; on equality return canonical. Do not traverse/index supplied adjacency before comparison. No public graph-error enum, generic graph constructor, relaxed isomorphism API or algorithm rewrite.

The canonical topology has 228 sorted vertices, 600 undirected edges, degrees {4:90,5:48,6:60,8:30}, connected. First vertex [0,1,4,6], row 0[1,4,12,114], edge 0↔1 and non-edge 0↔2 are independent fixture coordinates. PcChord decoding may sort PCs within a single vertex; it does not allow reordering the indexed vector or adjacency. Ordinary JSON object key order is immaterial. Use mutations of actual canonical serialization, not giant duplicate graph snapshots.

### 5. Caller migration and truthful public explanation

Migrate every affected current unit/integration test and README call. OthMode uses `new(orbit,rotation)?`; ParentScale and raw parent_scales similarly handle Result. Closed internal generators document their precise proof; arbitrary user/wire input never uses expect/unwrap to force acceptance. Public affected types/getters/factories get accurate summaries/examples/Errors; document wire strictness, source/type/root meanings and empty/non-exhaustive nested subsets. Avoid a broad missing-doc rewrite/lint-policy change.

In cli.rs the actual raw query calls are in run_oth_parent_scales and run_oth_export (87f lines 438/568). Use:

```rust
let scales = parent_scales(&repr_pcs)
    .map_err(|e| CliError::Oth(format!("parent-scale analysis failed: {e}")))?;
```

Do not convert failure into an empty list or partial export. Preserve custom ExportParentScale keys/type text/ratio tuple and ExportMode rotation/steps/normalizedPCS/spelled_from_c/opening; these are separate from library serde. Preserve all 52/14 facts and current clusters/default parent output. Do not fix RUST-011's permissive parser or wrong prime_form label here; cite their existing owner, not a new deferral. Keep quartal_orbit_modes delegating through retained QuartalOrbit::to_quintal; document that matching modal PC facts do not identify fourth-stack order. Sharps-only PC labels do not promise letter-aware enharmonic spelling or register.

The README mode fence must use the real fallible calls and precise order vocabulary, and its **entire actual final fence** must compile/run as a public consumer, including any `?` context. Native cargo doc does not execute README. Keep unrelated accepted stack/fiber examples and all historical original documents unchanged.

## Implementation sequence and discretion

1. Complete intake/state/readback and current queries. Record invalidated old factory/serde routes and intended public migration before edits.
2. Implement checked OthMode/ParentScale factories and exact errors/shared patterns; migrate closed internal generation/default query plus public re-export. Keep full valid behavior while deleting independently trusted caches.
3. Implement feature-gated serializers/checked deserializers with exact field lists. Test one ordinary and one contradictory record end to end before expanding the already-defined cases. OrbitModes validates modes separately from parent normalization; BaseSpace compares safe canonical vectors.
4. Migrate the two CLI calls, existing test callers and actual README. Add all meaningful cases below to existing mode/BaseSpace tests; no new dependency or generic validation framework.
5. Run real native/focused/public checks on final source; preserve failures and reruns. Self-review complete delta, source/wire/order/errors and all nine immutable row identities. Return and freeze for CDC; root integrates only accepted bytes.

Local private helper names/serialization helper arrangement/test organization are discretionary within this exact contract. New public signatures/schema/patterns, changed default ordering, graph algorithms, extra error categories, broad callers outside allowlist or consequential ambiguity require concrete escalation to CDC/root before affected edits. Do not implement a speculative alternative to make a test pass.

## Falsifiable behavioral proof

Extend existing `test_modes.rs` / `test_base_space.rs` and owning unit tests; use a common `metadata_` test-name component for the new boundary suite, and feature-gate real JSON tests. Existing assertions remain meaningful, not weakened. Use the retained oracle's complete expected records/independent definitions; production functions cannot serve as their own expected oracle.

| Rows | Actual inputs/action | Exact expected/discriminating observation |
| --- | --- | --- |
| S02 | All 14 orbits × rotations 0..3; independent recipe→sorted cyclic gaps→rotation/cumulative sums | All 56 derived arrays correct, 52 canonical modes/14 snapshots, exact Q777/Q686 controls; Q686 rotation 2 accepted/display M3. Factory inputs 4/255 returns InvalidRotation(raw) in debug/release, no panic/M0 |
| S03 | Every named template at roots 0..11, including both Octatonic orientations and Chromatic; permuted valid constructor PCS | All 10 patterns / 9 types accepted with sorted set, correct root, finite 4/n; Diatonic root uses Ionian semantics. No extra default Chromatic result |
| S03 | Compound-invalid inputs test precedence: root 255+empty; valid root empty/256; correct-length PC 12/255 before duplicates; duplicate vs pattern; mismatch named root | Exact root→usize cardinality→first raw PC→duplicate→pattern variants/payloads. Eg PentMajor root 0,[255,0,0,2,4] gives PitchClassOutOfRange(255); [0,0,2,4,7] duplicate; [0,1,2,4,7] PatternMismatch. Error source for raw query [0,0,2,7] preserves QuintalError::DuplicatePitchClasses; raw [0,2,7,255] preserves range 255 |
| S03/S04 | Valid non-OTH target [1,4,7,10]; full ordered parent witnesses Q777/Q686/diminished/non-OTH and all 14 counts | Exact 13/16/20/20 lists, type/root/PCS/4-n, including existing Octatonic root 1 tie. Standalone valid C# pentatonic proves pattern but does not magically contain Summit |
| S05 | Actual serde JSON for standalone OthMode and ParentScale, including nonzero root, symmetric rotation 2, Chromatic and both Octatonic patterns | Existing exact keys/enum spellings; all supplied computed fields true. Unsorted constructor positive vs unsorted parent-wire negative; PcChord unordered-wire positive separate |
| S05 | Mutate rotation 255 / wrong positive steps summing to 12 / wrong cumulative PCS / wrong array length; parent root 255 / PC 12 / duplicate PCS / wrong pattern / cardinality / numerator / denominator / equivalent ratio; unknown/duplicate/missing/incorrect type/enum keys for all four records | Ordinary Err before methods. Test duplicate raw JSON keys via a string, since serde_json::Value cannot represent duplicate object fields. No false claim from a mutation that serialization had already normalized away |
| S05 | Canonical all 14 OrbitModes snapshots; missing/duplicate/reordered/other-orbit mode, wrong multiset/cluster; empty/reversed valid parent subset/duplicate/non-containing parent | Exact canonical modes enforced even through legitimate multiset collisions; empty stays empty; roots 0,5 normalize for Summit subset; same PCS different valid root survives; false containing metadata Err |
| S06 | Serialize canonical new(), round-trip, inspect topology/getters; reorder JSON keys and permute PCS inside one vertex | 228/600/degree distribution/connectedness; per-vertex unordered PCS canonicalizes, exact indexed topology unchanged |
| S06 | Actual graph mutations: duplicate/non-OTH vertex; remove/add vertex+row; missing/extra row; consistently remapped isomorphic swap 0/1; delete one-way edge 0→1; delete both 0↔1; add both non-edge 0↔2; duplicate 1 / self 0 / index 228 in row 0; reverse row 0; empty arrays; missing/unknown/type/duplicate fields | Every noncanonical shape Err, no panic/traversal of untrusted index. Symmetric/in-range/isomorphic alone is insufficient |
| S06/S07 | Existing mode/quartal 14/graph/distance/geodesic suites; independently derived 51,984 ordered-pair distance/count oracle on valid round-tripped graph | 228 vertices/600 edges, diameter 8, max shortest-path count 1136; current algorithms/rankings unchanged. Adapt a consumer in this slice or retain previously reproduced independent geometry only with exact unchanged-algorithm/topology/input justification; do not relabel old results as fresh |
| S07 | Execute all five actual complete final OTH README Rust fences as real public consumers (only the mode-analysis fence changes); actual binary `oth modes`, `oth modes --orbit Q686`, `oth parent-scales --orbit Q777`, `--orbit Q686`, unfiltered parents and `oth export` | Fresh correct Result examples; 52/14, Q686 two canonical modes, 13/16 parent rows, all 14 counts; JSON metadata/records exact by oracle and existing DTO keys. Inspect output, not exit alone. Preserve existing CLI parser/prime_form ownership |
| S08/S09 | Final fresh native commands and complete close below | Zero unresolved failure/ignored/weakened assertions; nonzero selected boundary tests in both profiles; exact source/lock identity and nine-row accounting |

Required fresh gates, serially from SOURCE with CC's transferred target ownership:

```bash
cargo test --workspace --all-features --locked
cargo test -p music-comp-mt --no-default-features --locked
cargo test -p music-comp-mt --no-default-features --features midi --locked
cargo test -p music-comp-mt --no-default-features --features serde --locked
cargo test -p music-comp-mt --all-features --locked
make lint
make docs
cargo llvm-cov --workspace --all-features --locked --summary-only --fail-under-lines 90
cargo test -p music-comp-mt --all-features --locked metadata_ -- --nocapture
cargo test -p music-comp-mt --all-features --locked --release metadata_ -- --nocapture
```

The four isolated package commands are TESTS including doctests, not check; workspace CLI serde unification cannot substitute. Native lint performs fmt check and default/all-feature all-target Clippy with -D warnings. Native docs denies rustdoc warnings. Direct llvm-cov enforces the existing 90% line floor; do not use the known false-green wrapper or reduce floor/exclude code/ignore tests to pass. Record command/exits/selected populations, full useful logs, coverage percentage and unresolved failures. Offline is an allowed additional flag when dependencies are cached; dependency/net failures are substrate failures, not successful tests. Ordinary Cargo cache/network approval follows existing tools; no blind make check-all/push/publish/installation target. No package/publication change belongs here.

Debug and release must actually select/run new mode/parent/serde/graph boundaries, not a zero-match filter. The whole `metadata_` suite is a convenient stronger equivalent to individual boundary cases. Mandatory fresh candidate gates are not inherited from slice02. For a later corrective review, only independent evidence satisfying the exact correction-retention rule can be retained, with its original candidate/method/date and an inspected dependency-equivalence rationale. New/affected and binding fresh checks remain actual executions.

## Allowed paths, stop conditions and return

Only these absolute source paths may change; all other source, main and sibling worktrees remain protected:

1. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/modes.rs` — factories/errors/pattern helpers/canonical generation/serde and precise affected docs/unit tests.
2. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/base_space.rs` — checked Deserialize and exact wire documentation only; no graph algorithm/query behavior change.
3. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quintal/mod.rs` — explicit ParentScaleError re-export and necessary associated docs only.
4. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/src/quartal/modes.rs` — truthful modal/set/stack documentation only, no mapping/API change.
5. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt-cli/src/cli.rs` — two raw parent-query Results/context, directly affected metadata tests/docs only; no parser/export-label/output-format redesign.
6. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/tests/quintal/test_modes.rs` — migrated/extended constructor/order/error/serde tests.
7. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/tests/quintal/test_base_space.rs` — canonical wire/geometry positive/negative tests.
8. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/crates/mt/tests/quartal/test_modes.rs` — retained 14-wrapper equivalence/preservation tests.
9. `/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/README.md` — affected metadata Result example, exact representation/wire migration explanation only.

No new source test file or module wiring is necessary: put meaningful cases in these existing homes. Supporting public consumers/scripts/logs are allowed under SLICE/artifacts only, with their concrete claim named; avoid duplicate whole snapshots and preserve distinct original observations. Do not modify the retained oracle/history or old issued prompts. Planning writes: CC owns only this slice's `artifacts/cc-intake.md`, newly produced evidence under `artifacts/`, `closing-report.md` and ledger status/evidence/notes. Slice-plan administrative progress may be appended only with actual source/assignment state; do not change its decisions, issued prompt or first five ledger columns. Do not author CDC verification/retrospective or parent acceptance.

Stop affected work and return concrete source/evidence for source mismatch, unavailable binding input, unresolved consequential choice, needed protected path/API/schema/order change or mandatory gate failure that cannot be repaired within scope. No silently broader repair and no invented deferral. Root/CDC settle the issue through the existing workflow. This is bounded implementation, not open-ended research; no external theory research, benchmark or new dependency is needed.

Before return self-review the entire diff and requirements, including scoped active prose. Preserve any failed/unrun command as such. Record baseline HEAD plus exact changed source paths/new-file status, actual source/lock hashes and source state, commands/results/populations, complete current caller query dispositions, intake/readback, self-review and deviations. Never call the old source graph a generic wire API or bless doubled centrality. RUST-003 core/Harmonization, RUST-004 and later findings remain explicitly with their existing arc owners; P08/full001/project/release closure stays open.

Write `closing-report.md` with all nine opening IDs and proposed done/deferred/no-op evidence at **attested** strength, exact source and planning lists, usable improvement/integration state, and explicit durable-artifact inventory (exclude first-class prompt/plan/ledger/close documents). End with **Bubble-up to the arc**, explicitly answering: (1) assigned A11 capability delivered, revision/state and real check or blocker/owner; (2) unanticipated dependency, sequencing/scope change or none with reasons; (3) complete scope-as-specified versus delivered silent-drop diff and all remaining owners. Root alone later pins/commits accepted bytes. Freeze all source/build activity and explicitly hand ownership back; CDC independently reviews the complete delta/intake/real proofs/all nine rows and authors verification/retrospective/bubble-up before acceptance. Failed reviews and every issued prompt are retained through the same slice's five-refinement loop.
