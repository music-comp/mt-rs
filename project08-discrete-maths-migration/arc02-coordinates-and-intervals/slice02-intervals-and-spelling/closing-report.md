# Arc02 · slice02 · Intervals and directed spelling · Close

[Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Accepted locally on 22 December 2026. Provider `26ec9b1324bb46d7b75e04ee8e090bcf60278e9c`, mt-rs `b55770c35c800b6e02af5812bd18c48e1e220f7b`. One adopter change serves Project01 slice04-intervals-and-spelling and Project08 slice02-intervals-and-spelling. Each ledger reflects the same evidence. The provider and adopter are counted once.

## Applied result and proof

Sophie applied the reviewed patch and ran independent checks from committed Git exports under /private/tmp/paired-arc02.uEr2LOTb/pair.V97iUB. Locked metadata and the normal dependency tree located the direct 0.1.0 provider at the selected archive. Formatting, make lint, make docs, make coverage-check and ten warnings-denied locked feature runs passed. Line coverage was 8,033/8,306 (96.71%). Tests ran on stable 1.95.0 and exact 1.91.0 with isolated default, midi, serde and midi plus serde library configurations and all workspace features per toolchain. Coverage used a separate owned target.

Both the source and staged libraries reproduce the unchanged 25,714 public rows, all 20,736 ordered dyad inputs and 9,569 coordinate observations. Additional tests compare 35,280 exact written scale and chord cases and 6,161 staff and harmonizer outcomes. The five stack and three dyad CLI outputs match the 0.7.3 reference. The source replay passed the harmony and orbit checks and reproduced all 49 walk rows and every MIDI byte. The strict reader verified all 52 note attacks. See the parent arc close for commands, hashes and execution conditions.

The isolated three-package build at /private/tmp/discrete-maths-stage.NJYg9Xur passed. Three packaged lock edges agree with the archives and both external-client and CLI metadata resolve the extracted manifests. The separate online unpatched make package-check returned Make 2 / Cargo 101 because the provider is absent from the index. Registry availability, registry locks, installation, version selection and hosted checks remain open.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | b6793958fe9d7ce8db492d191663a1a335b659a940b1e656ae2800d2106d647e |
| music-comp-mt-0.7.3 | 489232a944203a01b12a5a9197537708be49897b396d59e17d787d6402fc9bf6 |
| music-comp-mt-cli-0.7.3 | 53aeffa121426875b2fd6508fa36e57fafbeb40bf206d0771c9a44fd6128dd41 |

During implementation Sophie asked CC to share the terminal offsets used by note spelling and physical targets. The accepted patch constructs the offset map once per requested set of tones. Two small intermediate vectors replace scalar accumulation on the chord path. No timing claim is made.

## Contributor evidence

The following intake and proposed return predate independent acceptance. Temporary paths identify local observations. The source commits, saved probes and arc instructions are the durable references.

## Joint intervals and spelling · CC intake

Planning mt-rs 1021827 and discrete-maths 5c656a4. Source mt-rs 8b7b964e8ba09a7ee45ac9ef474e0fd59b047068, provider 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c. Both source worktrees clean at intake. All edits, Cargo configuration, targets and Git index are private scratch only. Sophie owns application and commits. CDC owns independent review.

Read both issued prompts, plans and ledgers, root planning guidance, project and arc instructions, prior joint handoff, framework and Rust guidance. Inspected pinned source build guidance, manifests, CI, development guide, note, interval, scale, chord, figured-bass and counterpoint code and tests, and the accepted provider operations. Relevant source scopes were reread after truncated combined output. Historical source and authors were checked in the preceding joint intake and through Git reads.

Readback: use the provider for canonical distances and signed translations, retaining musical spelling, octave bias, raw octave inversion, direction and error policy locally. Use the existing prefix operation for chord and directed scale offsets, retaining inversion rotation and physical octave lifting. Restrict staff decomposition to the proven nonnegative domains. Keep manifests, public definitions, wire formats and unrelated modules unchanged.

## Project08 Arc02 Slice02 / Project01 Arc02 Slice04 · CC proposed return

CC (GPT-6 Luna High), 2026-12-22. See intake.md for pins and ownership. One adopter.patch serves both records. SHA-256 9befd315a55dcf9a8d2a7de391778698c2e77a4039527de9e87317984af62140. It passes git apply --check against the original archive and git diff --check. No project worktree writes.

### S01 — scope and credit

Proposed pass. Ten files change: note/mod.rs, note/pitch.rs, note/key_signature.rs, new note/directed_tests.rs, interval/mod.rs, scale/mod.rs, chord/mod.rs, figured_bass/mod.rs, counterpoint/mod.rs and the development guide. Both guide pins now name the exact provider. Locked metadata and tree show its direct mt edge at the scratch provider manifest. No manifest, lock, version, public API or wire changes. Original inversion traces to Henry Sloan at a474afa, with corrected octave and signed sound policy at Duncan McGreggor's 1923fcf. The prior accepted provider operations are used through local musical adapters. Musical spelling and policies remain local.

### S02 — distances and inversion

Proposed pass. New tests cover 49 letter pairs, 144 canonical pitch-class pairs and all 256 raw interval counts, preserving the special raw 12 inversion. The directed tests also check both note target directions and zero spelling. Existing interval tests cover quality and invalid spellings. The ordered parser still uses forward_gap.

### S03 — spelling policy

Proposed pass. Tests cover all byte transpositions in both directions and contextual spelling modes, plus diatonic scale directions across 21 tonic spellings and seven modes. Chord spelling maps only canonical differences 0, 1 and 11 to the selected letter and otherwise retains canonical fallback. Chord and scale share inclusive prefix offsets for spelling and physical targets. Each root/tonic pitch class is computed once per tone map. Chord inversion rotation and octave lifting stay local. The existing chord, scale, note and interval suites pass.

An external old/new public probe compared 17,157 output lines, including 1,225 spelled pitch pairs for Interval::between and Chord::identify, all raw transpositions and inversions, relative modes, scale directions and chord samples. Exact transcripts match, SHA-256 44b6fa9c554294c3be23af82cae941f3012cd628aa934a172dbccab33d48e96f. Probe source is probe.rs, with client sources and outputs retained here.

### S04 — staff arithmetic

Proposed pass. Figured-bass realization and key defaults use checked seven-position translation, and key defaults take the already validated scale prefixes. The counterpoint family uses the nonnegative written staff difference established by voice ordering. Signed sound comparison and accidental-before-octave errors remain in place. Existing figured-bass and counterpoint suites exercise octave seams, extreme figures, signed sound and error precedence. No tables changed.

### S05 — composition evidence

Proposed partial evidence pending independent and full paired gates. test.sh and test-final.log record cargo fmt --all -- --check, locked metadata/tree, cargo test -p music-comp-mt --lib --locked (104 passed) and --test tests --locked (752 passed), using Rust 1.95.0 and the exact provider patch in an isolated Cargo home. The complete source diff was checked for unrelated changes. Sophie owns the full feature/toolchain matrix, 9,569-row comparison and staged package gates. CDC owns independent verification and retrospective. No hosted or registry release claim is made.

### Recovery

A scratch substitution assertion failed because rustfmt had changed the scale closure layout. The chord change had already applied in scratch. The scale edit was then completed against the formatted source and all focused tests rerun successfully. No failing test remains. Stop at return.
