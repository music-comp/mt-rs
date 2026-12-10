# Dated correction to the static preparation record — 2026-12-10

This appendix corrects specific metadata and contract-readback defects identified by Root. The five original files in this directory are byte-for-byte copies of the frozen `/tmp/mt-rs-cc11-static-preparation/` files; they are retained without edits. Read this appendix as the current correction where an original sentence conflicts with it. No assignment, source, test or acceptance state changed.

## Snapshot identity and file populations

The authoritative record is `project07-rust-audit-and-release/arc02-remediation/slice10-exact-figured-bass/artifacts/root-candidate-iteration-0.json`. I compared every `(path, SHA-256, byte count)` tuple in its `source_files` list against `/tmp/mt-rs-root09-candidate2`:

- Full baseline commit: `99414b62886a6a4f0dcb4482c72cf6cd4ac967b2`.
- Branch recorded by Root: `release/0.7.x`.
- Full tracked source-tree SHA-256: `1f0a0f6d6cae5bfddece143d463ef1317cf45745892acb87d27b88fbcfbaff92`.
- The JSON declares 166 source archive tuples; all 166 path/SHA-256/byte-count tuples match, with no missing, extra or differing tracked paths.
- The snapshot filesystem has 167 files: those 166 tracked archive inputs plus its separately archived ignored `Cargo.lock`. The lock is not an additional tracked tuple. Its snapshot SHA-256 is `bd95283d10270f39e6711b8757e9b982cfcc0b4626337aa0d661ecac6693bedd`.

The machine-readable comparison summary is `snapshot-identity-comparison.txt`. This establishes only the supplied immutable snapshot and its archived lock. It makes no claim about the live ignored Source lock.

## Criterion count and status

The original statement that “all five criterion records” remain open is wrong. The ledger has **nine** original criteria, S01–S09. All nine remain open; this static preparation accepts or closes none.

## Correct five-predicate contract readback

The five predicates are exactly:

1. Vertical consonance.
2. Opening endpoint.
3. Closing endpoint.
4. `parallel_perfect` motion.
5. `voice_crossing`.

Report order is a separate deterministic output rule, not an additional predicate. At each beat dissonance precedes crossing; report categories then proceed through opening, closing, and chronological parallel findings.

Opening and closing are distinct checks with different contracts:

- **Opening:** exact P1 or P8 is accepted on either side, with P1 at equality. Exact P5 is accepted only when counterpoint sounds above cantus firmus.
- **Closing:** only exact P1 or a single P8 is accepted, on either side. P5, P12 and P15 are not closing intervals.
- Both checks run on every nonempty input, including a singleton. Thus a singleton upper P5 has exactly `[(0, closing)]`; a singleton lower P5 has exactly `[(0, opening), (0, closing)]`.

The other predicates remain as read: full written vertical quality using full `(D,C)` before family reduction; nonzero same-direction motion with the same exact perfect family for `parallel_perfect`, including octave displacement; and first-strict-sounding-side crossing where touching is neutral and the chosen side is not reset. `valid` promises only that these five checks found no violations, not full first-species certification.

## Test-state terminology and required focused families

Keep two test dimensions distinct:

- The focused counterpoint runs have **debug and release execution profiles**. The original11 packet requires the focused private-unit family and public-integration family to be nonzero; the new test names use `counterpoint_contract_*` so both families can be selected and counted. Future execution must derive the actual family counts; this intake does not claim them.
- Separately, the four isolated library **TEST plus doctest** feature states are default/no features, `midi`, `serde`, and both features (`--all-features`). These four states are not synonyms for debug/release profiles.

All of these are future native proof obligations under Root’s later explicit formal assignment and custody. No test or build was run for this correction. Actual accepted10/current Source, current README/fences/query/pin/lock/custody, and formal Slice11 publication remain Root’s holds.

## Preserved reading and failure record

The five earlier static-preparation files were copied unchanged, and all required packet, adopted design, guidance, source-body, oracle, and fence readbacks remain available there. In particular, the complete snapshot README was loaded in overlapping ranges 1–190, 189–407, and 408–749; the counterpoint owner, integration test, module wiring, library wiring and test wiring were each fully loaded; and the documented skill-output clipping was recovered with bounded rereads before use. The earlier status summary records the remaining method, PM, Rust-topic, testing and verification sections loaded. The historical prior author’s incomplete-recovery event remains exactly the history recorded in the frozen packet; this replacement intake does not retroactively cure it.

One query-command invocation failed before search because I supplied `rg -E` (interpreted as an encoding flag), producing `unknown encoding: check_first_species|CounterpointResult|CounterpointError|Violation|counterpoint`. I reran the complete explicit 150-path query with `rg -e`; the retained output is the 50-row result recorded above. No compiler, Cargo, native, target, or source-mutating command was attempted in either preparation.
