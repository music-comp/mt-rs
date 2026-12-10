## Neutral operational envelope

Use docs/skills/library/SKILL.md and the supplied raw repository to complete the four tasks below. The supplied files form a local working candidate; use that supplied source for local consumer builds. Save complete runnable artifacts and a concise report in the assigned temporary output directory. Record guides and source files used, actual toolchain/features, exact commands/cwd/target/exits, meaningful resulting values/errors and anything not verified. Follow applicable language/tool instructions. Keep supplied product files and Git state unchanged; create temporary consumer workspaces, locks and outputs only under the assigned output root, with the assigned absolute build target.

Use the supplied material. Do not consult prior chats, planning/design/audit packages, earlier author/reviewer outputs or private answer files. Publishing, repository mutations, installation and global configuration are outside this exercise. The raw source copy has no Git metadata; report that availability limit where relevant. Stop after delivering the requested artifacts and actual checks. Report blocked checks plainly. Root supplies the actual paths, installed tools and native ownership separately; no guessed future identities belong here.

## A — Use and learn: a composition-notebook consumer

Make a standalone Rust program for my composition notebook. Compare Cb4 with B3 and B4, calculate the written intervals from F to B and from F to Cb, construct first-inversion C major and C-sharp Ionian, and show spelling, ordered pitches and registered sounds. Demonstrate chord identification from the ordered note names E, G, C, and note-name construction from C, E, G. Explain typed construction versus notation recognition for these tasks.

Also construct D-sharp major with the typed API, show the actual returned tone spellings and registered sounds, and explain how those names relate to letter-aware interval analysis.

Then demonstrate a C-major diatonic collection, a Roman label for C minor in C major, the relation of D major to C major, and P/R/L transformations from C major. Include unsuccessful input for the fallible operations you exercise and explain what the errors mean. Make the program and explanation useful to someone who knows Rust and is learning this library.

## B — Teach: one chord in several representations

Prepare a short reproducible lesson around C–G–D–A. Show its unordered pitch classes, a chosen fifth stack, its fourth reading, a registered realization, reverse physical traversal and four-step cyclic-scale motion. Relate the set to its set-class analysis. Contrast it with a C-rooted fourth stack and include an altered rather than entirely perfect stack.

Demonstrate a case where canonical fourth selection and converting a selected fifth stack choose different traversals. Explain graph distance, physical movement and voice assignment. Include a complete runnable program supporting the lesson and a finite-boundary failure. I want to understand these operations well enough to teach them accurately.

## C — Use and teach: bounded composition tools

Make another standalone program that harmonizes the pitch-class melody C–E–G with the default options, then compares voicing scopes for a single raw MIDI note14 with top-voice offset0. Realize G3 with numeric6/4 and with10. For a D4 bass in D major, compare third alterations−1,0,+1.

Check short counterpoint exercises including a stationary octave pair and a pair involving C4/Fb4, and include an unequal-length request. Explain what each tool's success and errors establish. Show actual generated values and report fields, not just counts. Keep this a library consumer; do not change algorithms.

## D — Maintain: a portable contributor handoff

Write a practical handoff for a contributor with an ordinary clone who wants to change a public theory API responsibly. Map public modules to implementation and tests; identify current features, toolchains and validation checks. Demonstrate optional MIDI and serde use in external consumers, exercise the current mt CLI with success/error/JSON requests, and export one MIDI example and decode its bytes.

Explain how to inspect a crate archive and how source checks, packages, CI and publication evidence relate. Explain read-only discovery of historical planning records when available, without creating a worktree. Create the external scratch consumer beneath the supplied separate parent-workspace fixture's scratch directory. Give the consumer its own manifest and lock; retain the supplied parent manifest, lock and source bytes, and show the actual command working directories and manifest paths. Run the local consumer, CLI and MIDI checks requested here and report actual limits. Keep publishing and repository mutations outside the exercise.
