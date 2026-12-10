# Independent forward-use exercise — completed

All four requested tasks are implemented as external library consumers and supporting lessons/handoff. Supplied product files were not changed. All 182 manifest-listed source-file hashes match the input manifest at final inspection. Native commands selected Rust 1.100.1 and `/private/tmp/mt-rs-slice14-forward-01-target`; application manifests, lock and all exercise artifacts reside under this results directory.

## A — Composition notebook

Program: [a_notebook.rs](consumer/src/bin/a_notebook.rs). Explanation: [A-notebook.md](A-notebook.md).

Actual results include Cb4/B3/B4 sounds 59/59/71; spelling-sensitive augmented fourth versus diminished fifth; E4/G4/C5 first-inversion C major; fully spelled C# Ionian with E#/B#; ordered-name identification versus construction; C-major diatonic triads; C-minor Roman `i`; D-major `V/V`; and C-minor/A-minor/E-minor P/R/L outputs. Expected fallible-operation errors are printed and explained.

The first online run failed with exit 101 because index.crates.io DNS resolution was unavailable. The first offline A compile failed with E0382 because I moved non-Copy Note values before comparing them. I corrected the external consumer by comparing before moving; no product change was needed. The corrected run exits 0. Both failed attempts retain full original stderr/stdout separately.

## B — Representation lesson

Program: [b_representations.rs](consumer/src/bin/b_representations.rs). Lesson: [B-lesson.md](B-lesson.md).

Actual fifth set `[0,2,7,9]`, chosen traversal `[0,7,2,9]`, paired fourths `[9,2,7,0]`, physical `[48,55,62,69]`, reverse `[69,62,55,48]`, four t1 steps to `[60,67,74,81]`, and Forte `4-23` are printed. The altered recipe and `[0,1,6,7]` selection witness distinguish policies that pure fifths hide. Graph distance zero during physical motion of 12 makes the metric distinction observable. Finite predecessor MIDI −3 and raw step 19 fail as typed errors. Native exit 0.

## C — Bounded composition tools

Program: [c_bounded.rs](consumer/src/bin/c_bounded.rs). Explanation and all ten default-ranked paths: [C-bounded-tools.md](C-bounded-tools.md).

Default C/E/G targets `[60,64,67]`; first progression is `[[45,50,56,60],[45,50,58,64],[45,50,59,67]]`, edges `[6,4]`, total 10. All ten complete ranked paths and every raw-MIDI-14 scoped result are in full stdout. QuintalOnly fails at target 14; QuartalOnly and Both return the same 31 ordered one-chord paths with empty edge vectors and total 0. G3 6/4 produces C4/E4 `[60,64]`; tenth produces B4 `[71]`. D-major third deltas −1/0/+1 produce F/F#/F## plus implied A. Stationary octaves and E4 interior report valid; Fb4 at equal sound 64 reports one written-interval dissonance. Unequal counterpoint lengths reject. Native exit 0.

## D — Contributor handoff and integration checks

Handoff: [D-contributor-handoff.md](D-contributor-handoff.md). Feature programs: [d_midi.rs](consumer/src/bin/d_midi.rs), [d_serde.rs](consumer/src/bin/d_serde.rs), [d_features.rs](consumer/src/bin/d_features.rs).

External consumers ran in empty-default, midi-only, serde-only and combined feature states. C4 MIDI conversion returns 60; C10 rejects 132. Set/ordered-stack JSON round trips succeed; invalid PC and forged Chord inversion reject. Final external consumer all-target/all-feature cargo check and formatting check pass.

The supplied CLI builds offline/locked. Successful version, scale, chord, JSON and bounded-verifier requests exit 0. Invalid orbit exits 1; nonexistent harmonize command exits 2. [oth-export.json](oth-export.json) preserves the complete raw JSON; [inspection.json](inspection.json) checks 14 orbit records and 52 modes plus Q777 field meanings. The verifier explicitly reports a known collision and says uniqueness did not pass despite process success.

[MIDI file](midi/orbit-a7.mid), [decoded events](midi/decoded.json), [decoder](decode_midi.py), and [input](midi/orbits.txt) are provided. The actual file has 83 bytes, format 1, two tracks, 480 TPQ, 500000 µs/quarter, channel-0 notes 105/112/119/126 at velocity 80, note-offs at tick 480, and SHA-256 `5a21c82640c8d45a7959c5af5c2fbe64901ca31fb98acb6c712481cc12ecd461`. Inversion 1 exits 1 for voice 3/pitch 129 and leaves its destination absent. Decode assertions pass.

## Reproduce the external consumers

The consumer manifest points to the supplied local library member; change that one absolute path for a different clone. The crate import is `music_comp_mt`, Cargo package `music-comp-mt`. Library defaults are empty; consumer features forward midi/serde, and serde_json is an explicit optional application dependency.

Use the provided recorder to preserve a new attempt automatically. From any directory, for example:

```sh
python3 /private/tmp/mt-rs-slice14-forward-01/results/run.py a-reproduce /private/tmp/mt-rs-slice14-forward-01/results/consumer cargo run --offline --locked --manifest-path /private/tmp/mt-rs-slice14-forward-01/results/consumer/Cargo.toml --bin a_notebook
```

Select `b_representations` or `c_bounded` for B/C. For the feature consumers add `--features midi --bin d_midi`, `--features serde --bin d_serde`, or `--features midi,serde --bin d_features`. These complete programs compile independently as separate binary targets in the standalone consumer workspace.

`run.py` records argv, absolute cwd, exact selected toolchain/target/environment overrides, native exit, UTC times, and complete unmerged stdout/stderr before summarizing to the terminal. Each attempt directory uses timestamp plus UUID. The recorder itself exits successfully after saving evidence even when the native command failed; read `exit.json`. It does not retry implicitly. Original failure streams are never overwritten.

## Evidence inventory and scope

[attempts-index.json](attempts-index.json) records every native/decoder/inspection attempt with exact argv/cwd/environment and raw-evidence paths; [attempts.md](attempts.md) is its readable exit/path inventory. Each attempt owns `command.json`, `exit.json`, `stdout.txt`, and `stderr.txt`. `consumer/Cargo.lock` is the actual offline cached resolution; it is separate from the supplied workspace lock used by CLI/example builds.

Source manual used: `docs/skills/library/SKILL.md`; guides 01–05 and 08–12, physical-fiber/graph sections of 06, and the orbit/mode introductory sections of 07. Additional allowed source reads: root/member manifests and toolchain; CLAUDE.md; CI; Makefile validation/package sections; library export/test wiring; harmony/analysis owners; quintal fiber/distance/export owners; public signature discovery; CLI declarations, process entrypoint and integration examples; example MIDI/export-support discovery; figured-bass key-default helper. The general installed Rust guidance was used for consumer code conventions/error propagation. No prior mt-rs chats, blueprints, planning/audit packages, expected-answer files, other checkouts, or delegated helpers were used. The optional running-summary tool was not exposed in this agent's tool catalog.

Limits: online dependency resolution failed; cached offline dependencies worked. No full repository test/coverage/lint/docs gate, exact 1.91 run, remote CI run, package/archive verification, publish dry run, registry publication check, historical planning discovery, audio playback, broken-pipe injection, or filesystem-write-failure injection was performed. These are explained in the handoff with appropriate evidence boundaries. No Git metadata exists in the supplied raw source, so no commit/tag/branch or clean-Git assertion is made. The byte comparison covers all manifest-listed files, not a historical acceptance claim.

All owned command processes completed; no background process was intentionally launched. Work stops at the freeze record. Native/target custody returns to Root at STOP; no formal review is begun by this contributor.
