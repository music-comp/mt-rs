# Arc02 · slice01 · Written register · Close

[Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Accepted locally on 22 December 2026. Provider `3c874e91f38fc4f2aff3432ed657dc3ce27821ce`, mt-rs `8b7b964e8ba09a7ee45ac9ef474e0fd59b047068`. One adopter change serves Project01 slice02-written-register and Project08 slice01-written-register. Each ledger reflects the same evidence. The provider and adopter are counted once.

## Applied result and proof

Sophie applied the reviewed patch and ran independent checks from committed Git exports under /private/tmp/paired-arc02.uEr2LOTb/pair.0mig3W. Locked metadata and the normal dependency tree located the direct 0.1.0 provider at the selected archive. Formatting, make lint, make docs, make coverage-check and ten warnings-denied locked feature runs passed. Line coverage was 7,866/8,144 (96.59%). Tests ran on stable 1.95.0 and exact 1.91.0 with isolated default, midi, serde and midi plus serde library configurations and all workspace features per toolchain. Coverage used a separate owned target.

Both the source and staged libraries reproduce the unchanged 25,714 public rows, all 20,736 ordered dyad inputs and 9,569 coordinate observations. The five stack and three dyad CLI outputs match the 0.7.3 reference. The source replay passed the harmony and orbit checks and reproduced all 49 walk rows and every MIDI byte. The strict reader verified all 52 note attacks. See the parent arc close for commands, hashes and execution conditions.

The isolated three-package build at /private/tmp/discrete-maths-stage.B0v6huhP passed. Three packaged lock edges agree with the archives and both external-client and CLI metadata resolve the extracted manifests. The separate online unpatched make package-check returned Make 2 / Cargo 101 because the provider is absent from the index. Registry availability, registry locks, installation, version selection and hosted checks remain open.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | 174a51a85024704aa3e9e65cc4d060d168b206fb96ab2d7ca38fb7135e80c68c |
| music-comp-mt-0.7.3 | 8d67de112af948012207816df4a6531262e5e010e1f14ae98306f63caee25b99 |
| music-comp-mt-cli-0.7.3 | 7eeb3807f102760949abba4a44eae22ea41fd59bfb67c653bb64c27a02313677 |

## Contributor evidence

The following intake and proposed return predate independent acceptance. Temporary paths identify local observations. The source commits, saved probes and arc instructions are the durable references.

## Joint written-register intake

Issued planning mt-rs 567b4106656d915dbc6b82d6483ea6ce9f96cedf and discrete-maths 480acf26ec17814471bfd37b5f51ab6624a6fe72. Source eac868ecdf78d2d1f202e5c854c2d11157c0e30f and provider 3c874e91f38fc4f2aff3432ed657dc3ce27821ce. Both release worktrees were clean at intake and final read. All execution, Cargo configuration, target directories and temporary Git index reside under this scratch directory. No commits or checkout writes.

Read the paired prompts, plans, ledgers, arc and project instructions, planning root AGENTS, framework and Rust guidance, source build guidance, manifest, Makefile, CI and development guide. Inspected note and pitch production, tests, error types and the pinned provider operation. Historical current-layout paths were absent at 20c9f2ad; recovered src/note/note.rs and src/note/pitch.rs using git ls-tree and git show. Initial combined output was truncated; relevant source and contract portions were reread separately.

Readback: use natural pitch class as canonical start with signed accidental, and translate the widened spelling-adjusted target from zero. Reject a nonzero remainder before applying the octave bias and checked u8 conversion. Retain linear widened sound arithmetic for the signed i16 parser and u8 written notes. Preserve spelling, errors and public interfaces. Only note production, focused tests and the provider pin change.

## Project08 Arc02 Slice01 / Project01 Arc02 Slice02 · CC proposed return

CC (GPT-6 Luna High), 2026-12-22. One shared adopter patch, paired planning identities and source pins in intake.md. Patch paired.patch has SHA-256 50be994fa5b64fd820e45c13edefda7c7da816bb2ec85d1c3d70286e18d31838. It passed git apply --check against the original immutable archive and git diff --check in a scratch index. Sophie owns application and source commits. CDC owns independent verification and retrospective.

### S01 — paired scope

Proposed pass. Four files changed, crates/mt/src/note/mod.rs, crates/mt/src/note/pitch.rs, new crates/mt/src/note/register_tests.rs and docs/discrete-maths-development.md. The two guide pins now name 3c874e91f38fc4f2aff3432ed657dc3ce27821ce. No manifest, lock, version, public API or wire changes. cargo metadata --locked and cargo tree --locked -p music-comp-mt --edges normal resolve the direct edge to the exact provider archive in this directory. metadata.json and tree.txt retain the paths.

### S02 — signed coordinate

Proposed pass. Pitch::as_u8 translates from the canonical natural pitch class by the signed accidental through the private fixed-period adapter. The independent natural-letter table checks all 1,792 letter/accidental combinations against Euclidean integer arithmetic, including negative crossings and extreme accidentals. The normal public provider call translate_with_carry(16, 1, -3) returns (-1,14), a rhythm coordinate witness.

### S03 — written reconstruction

Proposed pass. For all 458,752 written notes, independent linear arithmetic checks absolute sound and reverse round-trip. Every note also checks a mismatched target. Each of the 1,792 spellings checks both out-of-range octave neighbours and i32 MIN/MAX, retaining exact pitch and target in UnrepresentableNote. The widened spelling-adjusted coordinate is translated from zero, nonzero residual rejected, and the biased quotient checked for u8 conversion. B♯3 and C♭4 retain their spelling and sound at 60 and 59.

### S04 — parser and MIDI

Proposed pass. Linear absolute_sound shares the signed i32 computation for written notes and the signed i16 parser octave. Written-note result is checked for i16 fit. Parser tests cover -32768 and 32767, syntax errors, out-of-domain octave text and MIDI coordinates -1, 0, 127, 128. MIDI feature tests check every written note and exact error payload. Identical external client source was built against original and changed mt with midi enabled. The 458,767-line transcripts (all written notes plus 15 parser inputs) compare byte-identically, SHA-256 982fac12d0a3f8f47e4f71dd1953e8824742b5440f8ca219fb8dc4336f4e1823.

### S05 — delivery and attribution

Proposed partial evidence, independent and full gates pending. test.sh and test.log record cargo fmt --all -- --check, locked metadata/tree, cargo test -p music-comp-mt --lib note::register_tests --locked (2 passed), its --features midi variant (2 passed), and note::tests in default (10 passed) and midi (15 passed). Stable Rust 1.95.0 used. External client sources and transcripts are retained in client-original and client-mt. No tests failed.

Historical 20c9f2ad source paths are src/note/note.rs and src/note/pitch.rs. The inherited spelling, octave and MIDI concepts and basic tests include Ozan Kaşıkçı and Henry Sloan. That older pitch expression used a single added octave before remainder and the old MIDI conversion used a normalized pitch class. The corrected signed sound, checked MIDI and spelling solver in the pinned adopter are attributed to Duncan McGreggor at 1923fcf, with the parser origin at 78024a7 and its signed sound correction at 1923fcf. The provider operation is attributed to Duncan at 3c874e9. This patch revises the coordinate delegation and adds exhaustive tests. It retains ordinary octave bias, multiplication, addition and spelling-offset subtraction as bounded linear arithmetic. Git blame and historical files were inspected.

Sophie owns full native, staged and paired gates and the local application. CDC owns independent reproduction, acceptance and retrospective. Registry-only release readiness, hosted checks and later slices remain outside this return.

### Intake recovery

A first historical git show used current paths and failed. Tree inspection located the original paths and both were read successfully. Combined skill output truncated and relevant portions were reread separately. All patch and test commands completed successfully. No source worktree, user configuration, network or remote actions were made. Stop at return.
