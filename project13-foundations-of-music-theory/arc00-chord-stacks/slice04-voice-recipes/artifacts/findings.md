# What a chord can tell its caller

[Slice04](../slice-plan.md) · [Ledger](../ledger.md) · [Original audit](../../slice02-construction-audit/artifacts/audit.md) · [New results](audit-replay.txt)

31 December 2026. Author evidence on local `feature/chord-stacks`. Construction commit `a56b437dae90847ba634fbfaa0277b9bee22953a`, trait commit `c21497f7e4daf10270631ba3c7560dcc52f5af59`. Source paths below are relative to `crates/mt/src`. No publication or independent acceptance.

## A fourth reading

The [three readings](../../slice03-shared-language/artifacts/one-voicing.md) now run with the library retaining player positions and dependencies. The packaged example `which_notes_follow_c` matches the original output byte for byte. The application no longer concatenates or interleaves results by hand.

The [downstream Rust client](client/src/main.rs) adds the earlier suggested fourth reading. Give each upper player a direct interval above C4. All three upper voices follow C in both this construction and the consecutive chain of thirds. Both predict C♯4, E♯4, G♯4, B♯4 after the change. Equality before and after one intervention still leaves two different explanations. The client can inspect the source of each interval and distinguish them. Its local type implements the library traits without modifying mt-rs.

## Public surface

`chord/traits.rs` separates capabilities. `PitchContent` exposes set comparison and distinct cardinality even if no order is known. `ToRecipe` takes the register information appropriate to the source and returns editable instructions. Use `AsRef<Recipe>` to inspect existing instructions without copying them. `Recipe` supports `note::Notes`. Materialising an inversion or applying legacy spelling policy remains separate from reading the original generating moves.

| Input | Common access in addition to PitchContent |
|---|---|
| Chord, DiatonicChord, PivotChord | Borrow the stored recipe or replay at a specified written root octave. |
| Stack, Dyad, OthSymbol | Supply one written root octave. A slash bass is a placement choice. |
| PcStack, VoicingOrigin | Replay the actual order at the requested octave with a canonical root spelling. Retain the original object for signed register data. |
| DyadPair, OthReading | A pair accepts two independent octaves. The enum offers one common octave, or callers can match the pair variant. |
| Recipe | Borrow or clone with unit input, preserving all starts. Compare instructions, classes or exact notes. |
| PcDyad, PcChord, VoicedChord, QuartalVoicedChord, VoicingState, ChordScale, PitchClassSet, figured_bass::Realization | Content only. A bare set or performance supplies no generating intervals. Use a selected traversal, an explicit reading or the original figure request to obtain a recipe. |

`Recipe::as_stack` accepts a single consecutive chain and returns its original octave. `PcChord::try_from` projects four distinct classes. `PcStack`, `Dyad` and `OthSymbol` require actual directed steps through checked conversions. When two separate fifths happen to spell the same voices as a stack, content comparison succeeds while strict stack conversion rejects the unsupported connection.

## Construction routes

| Audit concern | Local disposition |
|---|---|
| CH-01 · Named construction | `chord/named.rs` supplies one written vocabulary. `chord/mod.rs` builds and stores a Recipe. The intervals field caches the compatibility view. Setters and wire restoration use the same definitions. Neo-Riemannian transforms inherit the named constructor. Roman labels use the realised extension when a suspended request falls back to a triad. |
| CH-02 · Recognition | Both ordered matching and rooted comparison derive from the catalogue. The [probe](audit-replay.txt) has 35 of 35 ordered recoveries and 35 of 35 original-root recipe recoveries, formerly 24 and 16. Includes C minor and major ninth. Aliases need not reproduce the original token. Rooted comparison retains multiplicity. |
| CH-03 · Jazz input | `Chord::from_jazz` recognises a bounded compact vocabulary. The CLI’s `from_regex` dispatches compact extensions to it. `D7sus4/C` now produces C, D, G, A. Unsupported compact alterations may return errors where older clients got a fallback. This is not a comprehensive jazz grammar. Tests verify supported output and rejection across the selected OTH orders, basses and jazz styles. |
| CH-04 · Scale chords | `harmony/diatonic.rs` takes registered scale degrees and keeps those written thirds. The catalogue names the result. All 1,176 checks agree. Serde rejects contradictory reports and out-of-range degrees. Public fields remain editable. The key is unavailable on the wire. |
| CH-05 · OTH | `oth/dyad.rs` uses checked steps and two independent starts for pairs. `quintal/stack.rs`, both families’ constructors, symbol voicing and `oth/voicing_space.rs` use the common voice instructions in fixed arrays for pitch classes and signed placement. Harmonisation consumes these root builders. All 456 selected register comparisons agree. Four physical voices may still have fewer than four pitch classes. |
| Figures and observations | `figured_bass::recipes` resolves written movements from the common bass. `realize` plays those instructions. Replaying an edit holds the intervals fixed. Resolve the figures again for a different key. Inversion cycles, set selection, raw observations and transport retain their own semantics. |

The current domain has seven written letters and twelve pitch classes. Each derived voice names one earlier player, irrespective of pitch height. Forward references, cycles and simultaneous constraints on one player are outside this first model. Stable slots are local to a recipe. Context labels do not prove provenance or entail validation. The new traits and the existing system-specific interfaces serve different purposes.

## Verification

Author ran workspace tests with defaults and all features, including 75 library doctests, the three targeted integration suites without default features and on Rust 1.91.0 with all features, formatting, all-target all-feature workspace Clippy with warnings denied, rustdoc and package verification. The [provider register](../../../mathematics.md) still applies. The resolved music-comp-discrete-maths 0.2.0 supplies cyclic movement, rooted steps, periodic scale shifts, walk, integration, differences, sets and placement. No new provider dependency or general-purpose algorithm was needed.

From the source root with the planning worktree present, use the checked-out revisions and the default target directory for packaging. The client reads the extracted package and registry release separately. The local package still has the baseline version string. The archived audit observes the checkout, so compare its output with [this run](audit-replay.txt) and [the earlier run](../../slice02-construction-audit/artifacts/results.txt).

```text
cargo test --locked --workspace --all-features
cargo test --locked --workspace
cargo test --locked -p music-comp-mt --no-default-features --test chord_traits --test voice_recipes --test chord_stacks
cargo +1.91.0 test --locked -p music-comp-mt --all-features --test chord_traits --test voice_recipes --test chord_stacks
cargo run --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice01-shared-construction/artifacts/replay/Cargo.toml
cargo run --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice02-construction-audit/artifacts/probe/Cargo.toml
cargo package --locked -p music-comp-mt
cargo run --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice04-voice-recipes/artifacts/client/Cargo.toml
```

Run the last command also with `--example which_notes_follow_c` and `--example chord_stacks`. Both outputs matched [Slice03](../../slice03-shared-language/artifacts/results.txt) and [Slice01](../../slice01-shared-construction/artifacts/c-major.txt) respectively. The [client result](consumer.txt) covers 960 JSON exchanges. The earlier release client compared 24,192 named chord note results, including errors and pitch-class order. Neither comparison certifies every historical interpretation or guarantees identical parser behaviour.
