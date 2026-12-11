0.7.0 hardens the core music-theory APIs and Open Tone Harmony, with explicit distinctions between pitch-class sets, ordered stacks and registered voices. The README and repository library skill provide worked examples and maintenance guidance across the library and CLI.

## Breaking changes

- **OTH octave inputs now use scientific pitch notation.** `quintal_root` and `quartal_root` take signed scientific octaves: C4 is MIDI 60; octave −1 covers MIDI 0–11. To preserve pitches from an old numeric octave block `b`, use scientific octave `b − 1`, widening before subtraction and checking the signed range. Old block 4 becomes scientific octave 3. Absolute MIDI inputs retain their values.
- Use `PcStack`/`StackKind` and `PcChord::quintal_stack`, `quartal_stack`, or `quartal_stack_from_quintal` for the intended ordered traversal. Removed `quintal_reading`/`quartal_reading` helpers must be replaced according to that meaning. Physical MIDI gaps remain on the voicing types. Replace free `to_quartal` with `QuartalVoicedChord::from_voiced`; use `into_voiced` to recover the carrier.
- Physical note production and affected constructors/operations return checked `Result` values. Handle failures from `Notes`, MIDI conversion, voice assignment, figured bass and counterpoint input validation. Unsupported spelling, finite MIDI overflow and mismatched voice lengths produce errors.
- Invariant-bearing chord, scale, OTH and harmonization values use checked construction, mutation and accessors. `Harmonization::new` derives movement costs; use `chords()`, `per_step_movements()` and `total_movement()` rather than editing result fields. Optional serde validates each supported model's own contract; malformed dependent state and forged caches are rejected where that model promises validation.
- Generic voice movements use signed `i16` values and `u64` totals. OTH movement edges use `u32` and checked aggregate totals use `u64`.
- CLI JSON `prime_form` now contains the actual transposition/inversion prime form. The added `representative_pcs` field retains the orbit representative previously returned there. For Q777 these are `[0,2,5,7]` and `[0,2,7,9]` respectively.
- Both packages require Rust 1.91.0. The workspace tracks its reviewed lockfile and uses locked validation. The library keeps empty default features, with optional `midi` and `serde` support.
- Local `make build` copies the executable into `<CARGO_TARGET_DIR>/bin` (`target/bin` by default). Build and documentation outputs follow the selected target directory.

## Correctness and usability

- Core producers keep chosen spellings, written octaves, signed sound and checked MIDI conversions consistent, including Cb/B# octave carry, descending compound intervals and full accidental ranges. Chord naming retains its documented single-accidental/canonical pitch-class fallback; it does not promise every theoretical letter spelling. Notation parsing preserves documented prefix/default rules and correct UTF-8 match origins.
- OTH sets, selected fifth/fourth traversals, physical voicings and dual readings have distinct contracts. Independent quartal selection can differ from the dual of a selected quintal stack. Normal-order packing, prime form, interval vectors and the supported Forte subset retain their separate meanings.
- Normalized undirected betweenness is corrected while topology, graph distances and geodesic counts are preserved. The manual distinguishes graph paths from physical movement.
- Harmonization validates raw and transformed melody requests before search, filters expected finite placement failures, and ranks its selected playable candidates with deterministic ties and honest cached costs. Figured bass realizes exact numeric figures and key-relative alterations. Counterpoint applies its documented five predicates using written intervals and signed motion.
- CLI Orbit filters accept exact names with case/outer-whitespace handling. Help/version and application output handle I/O failures consistently. Verification labels the known informational collision explicitly: uniqueness did not pass.
- All six examples retain their purposes. MIDI exporters check keys, durations and tempos before narrowing or opening the destination. A one-vertex geodesic requires matching physical endpoints. The ridge report preserves its explicitly falsified exploratory claim.
- Native coverage uses the command's actual failure status and a 90% line threshold. Packaging, licenses, dependency resolution, isolated feature checks and exact-MSRV CI have been reconciled.

## Documentation and validation

The checked-in library skill covers use, learning, teaching and maintenance with complete examples, source/test maps and portable contributor workflows. [Library field manual](https://github.com/music-comp/mt-rs/blob/release/0.7.x/docs/skills/library/SKILL.md).

The [source CI run](https://github.com/music-comp/mt-rs/actions/runs/48680440235) passes all six jobs: stable Linux, macOS and Windows; Rust 1.91.0; lint/docs; and the 90% native line-coverage gate (96.43% observed). The workspace all-feature suite has 1,057 passing tests including doctests. README and manual programs were validated in their required feature configurations. FINAL_PAIRED_ARCHIVE_AND_REGISTRY_VALIDATION_TO_BIND_AFTER_ACTUAL_RESULTS.

The documented counterpoint subset, finite harmonization candidate policy and supported Forte catalogue remain the scope of those APIs. Their successful results do not certify every musical style or convention.
