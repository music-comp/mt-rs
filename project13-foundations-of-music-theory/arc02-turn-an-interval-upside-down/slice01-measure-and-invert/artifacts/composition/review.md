# Independent Arc02 composition replay

Pass within the checked public composition. No blocking defect found at `31ba6ba6f166b6988d62cd2ed77c305d04651c00`.

The client was prepared from the issued public plans, ledgers and teaching study before the implementation package was available. No CC implementation source, tests or replay client was consulted. The integrated package's `.cargo_vcs_info.json` records the full source SHA above, matching live HEAD. The crate was not repackaged or edited.

## Results

- Arc01 parsing preserves B3, Cb4, C♭4 and F4 with the expected spellings, written octaves, signed sounds and MIDI results.
- Registered B3→F4 measures d5 and C♭4→F4 measures A4, both at six semitones. Written inverses are A4 and d5 respectively. Both complete values survive double written inversion, including Tritone Step metadata. The retained chromatic inverse gives d5 for both.
- Literal inverted endpoint choices F4→B4 and F4→C♭5 measure those expected inverses. Their measured DirectedIntervals convert to StackSteps and drive the actual Arc00 Recipe evaluator to reproduce exact spelling, octave and sound. No new placement policy is inferred from unsigned inversion.
- The same recipe bridge passes descending F4→B3 and E4→C4, both zero-sounding written seconds B#3→C4 and C4→B#3, the same-staff descending A1 C4→Cb4, stationary P1 and the altered-second/minor-third comparison.
- C4→E5 retains M10, reduces to M3 and inverts to m6. Double inversion restores its complete simple value while preserving the distinction from its original compound value.
- C-1→E-1 remains measurable as M3. Narrowing the negative written octave to Note fails explicitly, so the client keeps signed measurement separate from Recipe's Note domain.
- Multiple augmentation, a span beyond Fifteenth, contrary staff/sound motion, A8 inversion, a forged endpoint sound and missing canonical Step metadata return the literal errors specified in the plan.
- Default and all-feature runs both passed. The all-feature run additionally checked feature-gated Note MIDI conversion for every replayed endpoint. Their stdout files are byte-identical.

The client has 13 exact Recipe endpoint replays and separate literal assertions for parsing, inversion, reduction and failure boundaries. Expected answers are musical fixtures. It contains no general mathematics implementation or independent movement engine.

## Reproduction

Artifacts are [Cargo.toml](Cargo.toml), [Cargo.lock](Cargo.lock), [src/main.rs](src/main.rs), [default.txt](default.txt) and [all-features.txt](all-features.txt). The original manifest used the absolute extracted-package path. The saved copy uses the relative path verified in the [integration record](../integration.md).

Ran from this directory on Rust 1.95.0, `aarch64-apple-darwin`.

```text
cargo generate-lockfile --offline
cargo run --offline --locked --target-dir target/default > default.txt
cargo run --offline --locked --all-features --target-dir target/all-features > all-features.txt
cargo tree --offline --locked -i music-comp-discrete-maths
diff -u default.txt all-features.txt
```

Final executions all exited zero. One registry `music-comp-discrete-maths 0.2.0` resolves through the extracted mt-rs package. Its lock checksum is `76b42580c97314ec6650fa9f227e53b4877abc92eb74ec38fdcc379320a8aa2c`.

## Adjustment and limits

The first compile in each feature state exited 101 because the prewritten client treated the existing `Interval::invert` result as an Interval. Compiler diagnostics identified its Result return. Added `?` to those two client calls and reran both configurations successfully. No expectation, new API usage or source implementation was changed.

This is an independent composition check, not a full child review, exhaustive compatibility comparison, provider audit or feature/toolchain matrix. Serde is enabled in the all-feature run, but no serialization contract is asserted for DirectedInterval. The packaged lesson, full supported inverse-pair domain, all forged metadata combinations and full Tonal comparison remain with the slice reviewer and root. No source or planning edits, Git mutations, external actions, release authorization or acceptance on Duncan's behalf occurred.

## Replay after the provider-ownership correction

Repeated both unchanged independent client runs against the replacement extracted package. Its `.cargo_vcs_info.json` identifies `af185874dadddce95e4d4b82b4dcd4afa5db6117`. The default and all-feature commands above both rebuilt the package and exited zero. `diff -u default.txt all-features.txt` again exited zero with empty output. The adjacent stdout files now record this revision's replay.

No new client adjustment or expectation change was required. All previously listed composition assertions still pass, including the legacy complement checks and exact recipe bridges. This follow-up checks observable composition only. It does not independently review the inherited negation repair or expand the original provider, compatibility, toolchain or acceptance scope. No repackaging, source or planning edit, Git mutation or external action was performed.
