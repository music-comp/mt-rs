# CC correction 01 · P11 and P12 original populations

This addendum preserves the initial [CC report](cc-verification.md). It supplies the original populations requested in independent review. All probes below ran against each of mt 0.7.3, 0.8.0 and 0.9.0 using the source pins and isolated builds in the initial report. All seven outputs were compared byte for byte between releases. The original transport probe ran unchanged. A new Rust renderer reproduces the preserved original MIDI from each generated walk.

| Probe | Result on each release |
|---|---|
| parity.rs | 25,714 public observation rows |
| coordinates.rs | 9,569 output rows. All seven letters, all signed byte accidentals, and all 256 octaves checked against widened pitch arithmetic. All 256 interval counts and byte/register boundaries exercised. |
| finite-music.rs | 4,096 pitch-class subsets, independent bit-mask normal/prime forms, interval vectors, transposition/inversion and scale identification. Also finite musical and harmony observations, 25,610 output rows. |
| actions.rs | 2,359,296 compositions over 4,096 subsets, 495 quartet classifications, 228 OTH sets. Independent provider linked alongside the mt library. |
| stack-check.rs | 648 recipes, 504 legal, 2,016 names, 495 quartets, 5,472 orders and 1,824 accepted, 1,987 physical cases. 10,874 output rows. |
| check-harmony.rs | Original archived harmony checks passed on all three. |
| four-returns/transport.rs | 228 vertices, 600 undirected edges, 9,600 directed voicing checks, cycle rank 373. 49 musical rows plus header match the original walk. |
| cc-four-returns.rs | Rust rendering from each generated walk matches the original 698-byte SMF. SHA-256 31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0. The strict decoder independently confirms 52 paired attacks/releases, cutoff tick 32640. |

The original walk SHA-256 is fff984696df138559666f633445ca7e04984794f95c4706a7c2fdb69f016fe29. The public parity source is named parity.rs in the archive. The original renderer is Python and was read as a format reference. It was never executed. The new Rust renderer implements its timing, metadata, note sustain and track encoding.

## Reproduce

Use the initial report's fresh W, M, D and P, build each mt release, and retain its rlib and dependency directory before building the next release. Set Q to the discrete-maths planning worktree and B to Project08. Build the two provider libraries separately as below. Offline Cargo requires cached dependencies.

```console
Q="$D/.worktrees/planning"
B="$P/project08-discrete-maths-migration"
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$W/dm-previous-target" cargo +1.95.0 build --release --lib --manifest-path "$W/previous/dm/Cargo.toml"
CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$W/dm-current-target" cargo +1.95.0 build --release --lib --manifest-path "$W/current/dm/Cargo.toml"
A1="$Q/project01-extract-general-maths/arc01-cyclic-structure/artifacts/parity.rs"
A2="$B/arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts/coordinates.rs"
A3="$B/arc03-finite-sets-and-transformations/slice01-set-actions/artifacts/finite-music.rs"
A4="$B/arc03-finite-sets-and-transformations/slice02-identification-and-harmony/artifacts/actions.rs"
A5="$B/arc04-ordered-stacks-and-voicings/slice01-stack-identities/artifacts/stack-check.rs"
A6="$Q/artifacts/check-harmony.rs"
A7="$Q/artifacts/four-returns/transport.rs"
```

For each V in reference, previous and current, set DM to previous for reference and previous, or current for current. The baseline mt has no maths dependency. Its comparison probe receives 0.1.0 as a separate direct dependency. Set SRC to each of A1 through A7 and N to its number, then run the following. The external provider is needed by actions.rs.

```console
rustc +1.95.0 --edition 2021 -O \
  -L "dependency=$W/$V/deps" -L "dependency=$W/dm-$DM-target/release/deps" \
  --extern "music_comp_mt=$W/$V/bin/libmusic_comp_mt.rlib" \
  --extern "music_comp_discrete_maths=$W/dm-$DM-target/release/libmusic_comp_discrete_maths.rlib" \
  "$SRC" -o "$W/$V/bin/correction$N"
"$W/$V/bin/correction$N" > "$W/$V/correction$N.txt"
cmp "$W/reference/correction$N.txt" "$W/$V/correction$N.txt"
```

Compile the new renderer and run it for each release. The original files serve as byte fixtures. The strict decoder is the archived Project11 performance.rs, built with the matching midly dependency as described in the initial report. Its two-argument mode checks the original score.

```console
rustc +1.95.0 --edition 2024 -O -Dwarnings "$P/project08-discrete-maths-migration/artifacts/acceptance/cc-four-returns.rs" -o "$W/cc-four-returns"
"$W/cc-four-returns" "$W/$V/correction7.txt" "$W/$V/original.mid"
cmp "$Q/artifacts/four-returns/walk.txt" "$W/$V/correction7.txt"
cmp "$Q/artifacts/four-returns/Four-returns.mid" "$W/$V/original.mid"
"$W/performance" "$W/$V/correction7.txt" "$W/$V/original.mid"
```

The renderer's source location above is the intended planning handoff location. Before copying, compile it from its scratch location. These checks overlap with the initial report and do not establish listening quality or registry identity. Duncan retains acceptance authority.

For the strict decoder, after building the examples in the initial report, use
the matching midly library from the scratch target. The archived source imports
its sibling audio.rs and pair.rs automatically.

```console
R="$P/project11-musical-transport/arc06-ask-for-the-bass/artifacts"
J=$(find "$W/target/release/deps" -name 'libmidly-*.rlib')
rustc +1.95.0 --edition 2024 -O -Dwarnings \
  -L "dependency=$W/target/release/deps" --extern "midly=$J" \
  "$R/performance.rs" -o "$W/performance"
```

If the target contains multiple midly builds, use the one referenced by the
current example build. A fresh target as described above avoids that ambiguity.
