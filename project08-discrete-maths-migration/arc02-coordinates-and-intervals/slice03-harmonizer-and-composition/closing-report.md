# Arc02 · slice03 · Harmonizer inputs and composition · Close

[Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Accepted locally on 22 December 2026. Provider `26ec9b1324bb46d7b75e04ee8e090bcf60278e9c`, mt-rs `b9322363edf24d8aa60a36efba6343bbc5d9c7cb`. One adopter change serves Project01 slice05-harmonizer-and-composition and Project08 slice03-harmonizer-and-composition. Each ledger reflects the same evidence. The provider and adopter are counted once.

## Applied result and proof

Sophie applied the reviewed patch and ran independent checks from committed Git exports under /private/tmp/paired-arc02.uEr2LOTb/pair.8ugArf. Locked metadata and the normal dependency tree located the direct 0.1.0 provider at the selected archive. Formatting, make lint, make docs, make coverage-check and ten warnings-denied locked feature runs passed. Line coverage was 8,144/8,413 (96.80%). Tests ran on stable 1.95.0 and exact 1.91.0 with isolated default, midi, serde and midi plus serde library configurations and all workspace features per toolchain. Coverage used a separate owned target.

Both the source and staged libraries reproduce the unchanged 25,714 public rows, all 20,736 ordered dyad inputs and 9,569 coordinate observations. Additional tests compare 35,280 exact written scale and chord cases and 6,161 staff and harmonizer outcomes. The five stack and three dyad CLI outputs match the 0.7.3 reference. The source replay passed the harmony and orbit checks and reproduced all 49 walk rows and every MIDI byte. The strict reader verified all 52 note attacks. See the parent arc close for commands, hashes and execution conditions.

The isolated three-package build at /private/tmp/discrete-maths-stage.EUUuGsSH passed. Three packaged lock edges agree with the archives and both external-client and CLI metadata resolve the extracted manifests. The separate online unpatched make package-check returned Make 2 / Cargo 101 because the provider is absent from the index. Registry availability, registry locks, installation, version selection and hosted checks remain open.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | b6793958fe9d7ce8db492d191663a1a335b659a940b1e656ae2800d2106d647e |
| music-comp-mt-0.7.3 | dd1cecab8a92e049239e4c89814a920d705ba2820f9534d1f365cf88a8ba5350 |
| music-comp-mt-cli-0.7.3 | f5a4b0e7af87a34bf628c7b6da39ae581621060bb1e165f38b7bc4725984de5d |

Sophie additionally compiled check-harmony.rs and transport.rs against the extracted default-feature mt library, repeated the walk and MIDI comparison, and ran the strict reader in a separate target. All four voices matched, with 13 attacks each.

## Contributor evidence

The following intake and proposed return predate independent acceptance. Temporary paths identify local observations. The source commits, saved probes and arc instructions are the durable references.

## Harmonizer · CC intake

Planning mt-rs 409cbe7 and discrete-maths 567ccb0. Source mt-rs b55770c35c800b6e02af5812bd18c48e1e220f7b and provider 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c. Both source worktrees clean at intake and final read. All edits, Cargo homes, indexes and targets are private scratch. Sophie owns application and commits. CDC owns independent review.

Read both issued prompts, plans and ledgers, project and arc instructions, prior joint source, framework and Rust guidance, source build guidance and candidate, canonicalization, ranking and note helper code and tests. Checked the historical source tree and current candidate history. The preceding interval close is still under independent review.

Readback: target and voiced-top projection can share transpose_pitch_class from canonical zero. Validate MIDI before projection. Keep the signed i16 shift and physical range checks, the full raw-input pass and linear octave bias. No ranking or provider changes.

## Project08 Arc02 Slice03 / Project01 Arc02 Slice05 · CC proposed return

CC (GPT-6 Luna High), 2026-12-22. See intake.md for exact pins. harmonizer.patch SHA-256 84f785e331034a583daf58a496e342bab44edff0d9e832ca7420ead66dda4d45. git apply --check against the original archive and git diff --check passed. No project writes.

### S01 — pair and provenance

Proposed pass for the scoped change. Only crates/mt/src/harmonize/candidates.rs changes. The existing candidate history includes Duncan McGreggor's OTH carrier validation at 87f3d08, scientific octave alignment at 7b26537 and finite harmonization checks at 99414b6. The historical 20c9f2a tree has no harmonizer path. The signed translation and pitch-class helper are inherited from the reviewed provider/adopter work. No ranking, graph, assignment or template code changes.

### S02 — projection

Proposed pass. midi_pitch_class projects a validated MIDI coordinate from canonical zero through the existing transpose_pitch_class helper. Target filtering and both inversion families use it. shift_to_top validates target range before projecting target and voiced top. canonicalize_melody retains its separate full raw-input validation pass and i16 linear octave bias/addition. No primitive remainder remains in production candidate projection.

### S03 — placement

Proposed pass. Signed i16 delta and all four unwrapped shifted values retain the existing physical MIDI bounds check. A mismatched class remains a typed error with position and actual class. A matching impossible placement remains Ok(None). The new direct oracle checks all 128 legal targets against four chords, including quintal and quartal examples, underflow, valid MIDI zero and high placement. All 128 invalid u8 targets are checked with exact position and value in both candidate entry points. Existing canonicalization tests cover raw validation precedence and signed target payloads.

### S04 — ranked output and package evidence

Proposed pass for the scoped probes. New public tests compare equivalent MIDI and pitch-class melodies for all three duality scopes, four alternatives, monotone movement, top voices and k=0. Existing suites cover stable colex ties, movement, low targets and typed errors. External old/new clients compared 155 lines of real public results, including alternatives and motion, low/high targets, validation precedence and all 128 invalid MIDI values. Outputs match byte-for-byte, SHA-256 8fe0394d8f9eb8d6a2eb0f355a5488981cd000067f56d8d2add9398c10a8ee56.

The external clients resolved the provider from a freshly extracted cargo package. Locked metadata confirms the direct mt edge to that extracted manifest in extracted-metadata.json. package.log records cargo package --locked verification. This is a provider-extracted client check. The full three-package staged proof remains Sophie's responsibility.

### S05 — delivery and ownership

Proposed partial evidence pending full paired review. test.sh and test.log record cargo fmt --all -- --check, locked metadata and tree, cargo test -p music-comp-mt --lib harmonize:: --locked (43 passed) and cargo test -p music-comp-mt --test tests harmonize --locked (21 passed). Rust 1.95.0, isolated offline home and targets. The existing test suites cover canonicalization and rank ties. Probe source and both outputs are retained here.

An initial external-client lock generation failed because its fresh Cargo home had no offline registry index. The retry used the already copied private registry cache with the provider patch pointing to the extracted archive. Both clients then passed. No user configuration changed.

Sophie owns the full paired gates, OTH/dyad/coordinate transcripts, Four Returns, staging and separate unpatched gate, and the cross-arc count. CDC independently reviews the assembled pair. The preceding interval acceptance remains a dependency for application, and full composition acceptance is pending. Stop at return.
