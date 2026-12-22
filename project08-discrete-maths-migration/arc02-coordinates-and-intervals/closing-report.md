# Project08 · Arc02 · Coordinates and intervals

[Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent verdict](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Coordinate probe](slice03-harmonizer-and-composition/artifacts/coordinates.rs) · [Spelling probe](slice03-harmonizer-and-composition/artifacts/spelling.rs) · [Staff and placement probe](slice03-harmonizer-and-composition/artifacts/voices.rs)

Sophie assembled the paired local result on 22 December 2026. The provider is discrete-maths `26ec9b1324bb46d7b75e04ee8e090bcf60278e9c` on release/0.1.x. The adopter is mt-rs `b9322363edf24d8aa60a36efba6343bbc5d9c7cb` on release/0.8.x. The other ledger lives in discrete-maths Project01 at `/Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/planning/project01-extract-general-maths/arc02-coordinates-and-intervals/ledger.md`. Both projects refer to one sequence of source changes.

## Increment history

- Provider slice01-signed-translation · `3c874e9` — Signed translation and carry, accepted before this continuation. The original predecessor was 03df7dc.
- [slice01-written-register](slice01-written-register/closing-report.md) · `8b7b964` — Use the signed rule for written pitch and exact octave recovery, preserving the dyad behaviour of 0.7.3 (2439924) through the previous pair at eac868e.
- Provider slice03-modular-distance · `2c821bc → 26ec9b1` — Add canonical distance. CDC caught premature caller wording. Sophie corrected two documentation lines and repeated package and native checks.
- [slice02-intervals-and-spelling](slice02-intervals-and-spelling/closing-report.md) · `b55770c` — Adopt both provider operations and share cumulative offsets. Review found that seven-letter staff coordinates have the same structure as twelve-class coordinates. The new figured-bass and counterpoint clients keep their original error and staff rules.
- [slice03-harmonizer-and-composition](slice03-harmonizer-and-composition/closing-report.md) · `b932236` — Check absolute placement and both OTH families through the final harmonizer.

The independent interval check and scratch preparation for the harmonizer overlapped. They used immutable exports and separate output roots. No package version, public mt-rs signature or persisted format changed. The original provider and adopter branches and the eight unrelated Project07 scratch outputs were protected. No worktree was reset.

## Assembled result

Sophie accepts the two local Arc02 deliveries together. The five provider slices and three migration slices share three adopter changes. Every new operation has a caller. Project01 P02 and Project08 P02 are complete. The independent decisions cover seven provider criteria and five adopter criteria. No open Arc02 finding carries into the next arc.

The distinction that mattered most was between position and register. The very same translation that lets B♯3 cross the C boundary can locate a pulse in a previous bar. In the harmonizer a matching class can nevertheless have **no physical placement**. It still returns `Ok(None)` when a lower voice would leave MIDI range. Invalid input and mismatched targets keep their distinct errors, including the failing position. The signed movement and tie-breaking rules stayed in mt-rs.

- Both Rust 1.95.0 and 1.91.0 passed the seven provider checks and the five locked adopter configurations. Each all-feature workspace run passed 1,096 tests including doctests. Formatting, lint and documentation passed. The adopter coverage run covered 8,144 of 8,413 lines (96.80%, threshold 90%).
- The previous pair at eac868e, register migration at 8b7b964, spelling migration at b55770c and final b932236 preserve the reference outputs. For the final pair, five probe files contain 97,460 rows in all. Some populations overlap, so a musical object can occur in several rows. The source and extracted builds agree with 2439924 on all five files and the eight CLI calls.
- The dyads E–B and C–G still read as `E[5]|C[5]` or `Cmaj7/E`. D–A remains a shared dyad of the two pure quintal parents D⟨5⟩ and C⟨5⟩. The orbit check covered 14 orbits. Both source and packaged clients passed 2,016 symbol checks, 5,472 order checks (1,824 admitted), and 9,600 directed transport checks on 1,200 edges. Both generated the same 49-row walk and identical *Four Returns* MIDI. The strict reader checked 13 attacks in each of four voices.
- A fresh comparison against Git archives matched the 12 provider files and 192 adopter files used for the final source checks. The staged packages and extracted copies matched the same 162 Rust files across provider (5), library (153) and CLI (4). The three package lock edges matched the hashed archives. Sophie also compared every byte of all three archives with CDC’s separate staging run. Each pair was identical. The final slice records the individual digests. For comparison, the standalone package has its own manifest context and checksum.
- The shared chord and scale offsets prevent divergent spelling and sound calculations. The chord path constructs two small temporary vectors. No performance measurement was made. This is a known allocation cost, with no change to the observed musical results.

## Where the arithmetic now lives

A bassoonist reading B♯3 is looking at a B in octave 3. The natural coordinate is 11. Adding one gives carry 1 and position 0, so the sound is 60. C4 has carry 0 and position 0 and the same sound. Solving backwards requires removing the original spelling offset before dividing. Subtract 12 from 60 for B♯ or 0 for C. The respective quotients 4 and 5 become written octaves 3 and 4 after the MIDI octave bias. Neither spelling is discarded.

Three provider operations serve this arc. Count each pair of a mathematical operation and an adopting musical function once, including delegating public entry points. Group all arms of one match together and count a shared helper at the musical sites it replaces. The same function can use two distinct laws.

| Operation | Musical sites, grouped by source module | What moved |
|---|---|---|
| CY-TRANSLATE · 18 | note/pitch.rs as_u8, transpose_up/down and four from_interval variants (7), note/mod.rs note_from_spelling_and_absolute (1), note/key_signature.rs resolve_key (1), interval/mod.rs second_note_from and second_note_down_from (2), chord and scale spelled_tones (2), figured bass realize and key_letter_defaults (2), counterpoint interval_family (1), harmonizer candidates_for_top and shift_to_top (2) | Signed translation from a canonical start gives the number of crossed periods and the resulting position. At period seven this is a staff calculation. At twelve it is a sound calculation. Absolute coordinates are projected only where a class is required. |
| CY-DISTANCE · 5 | NoteLetter::distance_to, Interval::between and invert, Chord::identify and spelled_tones | A forward difference in 0..period. Equal endpoints give zero. The established CY-GAP still gives a whole turn for two identical ordered endpoints. The complement of a class is its distance to zero. |
| SQ-PREFIX · 5 | Chord::spelled_tones and spelled_targets, Scale::spelled_tones and spelled_targets, figured-bass key_letter_defaults | Reuse Arc01 exclusive starts. A final zero step requests the terminal offset for complete chord and scale patterns. Share offsets between spelling and sounding targets. Reverse the step sequence for descent and apply the sign in the caller. The original Scale::absolute_intervals still reports stored ascending starts without a terminal octave. |

There are 28 adoption sites by that convention, across 24 distinct musical functions. Three sites in Chord::spelled_tones count for three laws. Scale::spelled_tones and key_letter_defaults each use two. Two operations are new provider contracts in Arc02. Both have inherited witnesses, including pitch movement and inversion. The third is an additional adoption of the inherited prefix rule, counted as an extraction in Arc01 only.

| Other disposition | Actual boundary and reason |
|---|---|
| STD-RESIDUE · delegate | Plain nonnegative byte-to-table indexing in NoteLetter::from_index, Pitch::from_u8, Pitch::from_u8_with_scale_context, Interval::simple and the input to invert is already a single Rust remainder. In chord/mod.rs the same applies to the inversion indices in set_kind, set_inversion and with_inversion, and the nonnegative letter table indices in spelled_tones_at_offsets. Only the last method handles the suspended-letter exceptions. Nine sites overall. The two pitch-table reductions and with_inversion were present at 20c9f2a. The inherited complement itself is credited under CY-DISTANCE. No wrapper around an integer operator is needed. The inherited pitch and inversion-index witnesses are 0520454 and 946afb6. |
| STD-ORDER · delegate | Slice rotation, reverse iteration and sorting keep their standard implementations. Chord rotation follows the selected bass, and descending scale traversal consumes the stored recipe backwards. The eight musical order sites are Chord::pitch_classes_in_chord_order, spelled_targets and identify, Scale::new, traversal_offsets and identify, Interval::to_notes_reverse and figured_bass::resolve_figures. The first two chord sites both serve the old Chord::notes rotation, counted as one historical source. Scale::new and Interval::to_notes_reverse give two more historical sources. Reverse scanning of text in parse_midi_pitch is parsing policy. The scale rotation lineage includes Tim van Cann's 8e35eb6. |
| MT-REGISTER · retain | Note::absolute_semitones and parse_midi_pitch share a widened affine calculation. Written u8 octaves and parsed i16 octaves have different valid domains. The original pitch and signed target survive an impossible spelling. MIDI remains checked at 0 through 127 inclusive. |
| MT-INTERVAL · retain | Keep raw 12 → 12, compound simplification, the unison spelling shortcut, interval qualities, preferred accidentals, modal offsets, suspended letter tables and staff-number rules. For a nonzero raw count other than 12, inversion uses the reverse distance of the residue. For instance 24 → 0 and 255 → 9. |
| MT-PLACEMENT · retain | The harmonizer validates all input pitches first, applies its signed offset, identifies a matching top class and physically translates all four pitches by one delta. Boundary failures remain distinct from invalid input. A pitch shifted below zero is never wrapped into another octave to manufacture a result. |

Two standard-operation groups are delegated, both represented in inherited code. Three musical policy groups are retained, two with inherited witnesses (register and interval). These are distinct from provider operation counts. Zero unresolved Arc02 operations. The later arc owners below cover their original domains. The actual role and proof for each reviewed increment appear in its slice records.

### How to trace the calls

In the table above, a site means the function that previously performed the calculation. The following paths start at the respective crate's source directory. They describe how to reach the replacement from the old site.

| Key | Provider and adopter route | Historical witness and falsifiable check |
|---|---|---|
| CY-TRANSLATE | `cyclic.rs::translate_with_carry` widens before adding, then uses Euclidean quotient and remainder. In `note/mod.rs`, `translate_semitones` preserves both outputs and `transpose_pitch_class` takes the position. The reverse solver requires a zero residual. `harmonize/candidates.rs::midi_pitch_class` starts at zero. `figured_bass/mod.rs` and `counterpoint/mod.rs` request period seven directly. | At 20c9f2a, count eight direct predecessors. They are `Pitch::into_u8`, four `from_interval*` methods, the relative-major shifts in `KeySignature::get_preferred_spelling` now in `resolve_key`, and the two `Interval::second_note*` methods. Test B♯3, C♭4, a signed multi-turn displacement and a physical placement below zero. |
| CY-DISTANCE | `cyclic.rs::forward_distance` uses the validated positive `forward_gap` then maps a full turn to zero. `note/pitch.rs::NoteLetter::distance_to` calls it at period seven. The other four sites use `note/mod.rs::pitch_class_distance` at twelve. `chord/mod.rs::spelled_tones_at_offsets` compares a natural letter with the target and retains the spelling choice. | One direct predecessor, `Interval::invert` at 20c9f2a. Cross-check all 49 letter pairs, 144 pitch-class pairs and 256 raw intervals. |
| SQ-PREFIX | `sequence.rs::exclusive_prefix_sums` supplies `note/mod.rs::inclusive_interval_offsets`. Follow `chord/mod.rs::tone_offsets` and `scale/mod.rs::traversal_offsets` into each `spelled_tones_at_offsets`. In both paths `spelled_targets` reuses the same vector for absolute sound. Figured bass uses `Scale::absolute_intervals` directly. | The inherited `Scale::absolute_intervals` is already credited in Arc01. The five additional sites are later functions. Check descending order, the terminal octave, chord inversions and key defaults. |

That gives nine direct inherited sites among the 28. This conservative subtotal counts a recognisable calculation in the old function or its direct renamed successor. It excludes later convenience methods, newly separated spelling helpers and indirect use through an old module. The broader family history follows. No source-format, error-enum or serialisation migration was needed. The old and current inventories can be checked with `git ls-tree -r --name-only` on the commits below, then `git show REV:PATH` and `git blame REV -- PATH` on the listed symbols.

## Ownership and historical coverage

Source paths below are relative to crates/mt/src unless prefixed by the old src root. Historical reference 20c9f2ad846eb3126106c44b4f8b80bb6873fed3 is the fork witness. Compare bodies there, across the move at cc84e27 and on the final consumer. Use git blame at the indicated path and commit to recover individual contributors. The corrected release behaviour is the oracle. For example, an accidental of −128 can cross many octaves. Adding 12 once before a signed remainder does not normalise that input.

| Historical modules at 20c9f2a | Surviving owner and disposition |
|---|---|
| src/note.rs and src/note/note.rs | note/mod.rs consolidates exports, Note, Notes and rendering. Ozan Kaşıkçı's 5cd5caf MIDI conversion normalised away the written crossing and clamped high input. Retain Duncan McGreggor's checked signed sound at 1923fcf and parser from 78024a7. |
| src/note/pitch.rs and src/note/key_signature.rs | note/pitch.rs and note/key_signature.rs. Henry Sloan's b7b277b pitch-class history, Ozan's 0520454, ceff723 and 253755c spelling, directed movement and offsets. Preserve Duncan's corrections at 8f457fd and 1923fcf. |
| src/note/errors.rs and src/note/pitch_symbol.rs | Same filenames under note. Typed payloads, formatting and fixed spelling mappings stay local. |
| src/interval.rs, src/interval/interval.rs, src/interval/errors.rs | interval/mod.rs and errors.rs. Henry Sloan's a474afa inversion and 65c0dfe / c3c821a physical direction history. Keep Duncan's signed corrections. Raw 255 inverts to 9. The inherited signed remainder could become negative before narrowing. |
| src/chord.rs and src/chord/chord.rs | chord/mod.rs. Preserve Henry Sloan's inversion index reduction at 946afb6 and the prior Arc01 ordered gap trace. Duncan's 263d1bc identification and 1923fcf sound calculations use the current pair. |
| src/chord/errors.rs, number.rs and quality.rs | Same filenames under chord. Errors and chord vocabulary stay here. Matching templates as sets belongs to Arc03. |
| src/scale.rs and src/scale/scale.rs | scale/mod.rs. Tim van Cann's 8e35eb6 scale rotation and prefixes are accounted for in Arc01. Signed traversal and sounding targets retain the correction at 1923fcf. |
| src/scale/errors.rs, mode.rs and scale_type.rs | Same filenames under scale. Typed failures, regex recognition, supported modes and type selection are musical policy. |

This maps all 19 historical files in the four families to 15 current production files. The remaining seven production files inspected for this scope have no equivalent file in those four historical families. Duncan's figured_bass/mod.rs (2debcad) and counterpoint/mod.rs (c0c8784) add seven-position clients. The five harmonize files include candidates.rs and canonicalize.rs (7c89f63 lineage), mod.rs for public validation and orchestration, functional.rs for pathway classification and viterbi.rs for ranked search. Preserve pathway and optimiser work for Arcs04 and 06. Tests within modules and test-only files supply independent witnesses.

### Remaining owners

The musical interpretation of scale degree and chord templates remains local. Arc03 owns the remaining finite-set comparisons, chord and scale template search, harmonic offsets in harmony/diatonic.rs and analysis/secondary.rs, group actions in neo_riemannian and set_class, and OTH parent rules. Arc04 owns cyclic lifting, including chord inversion order, OTH spacing, duality and transport. Arc05 owns graph operations. Arc06 owns assignment, harmonizer search, support files and a fresh whole-tree comparison including historical MIDI, playback, WASM and CLI paths. No retired product is restored by this arc.

## Reproduce the paired checks

Both projects use the same evidence. See the mt-rs Project08 Arc01 close (planning 622eb6b), the [staging recipe](https://github.com/music-comp/discrete-maths/tree/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/project01-extract-general-maths/arc01-cyclic-structure/slice04-scale-and-composition/artifacts) and the dyad probe in that arc’s Slice02 artifacts. For this replay use the two source commits named above. The published provider planning material is pinned at 40ee737. The newer migration records and source are local.

1. From clean Git archives, use the adopter development guide with a private Cargo home containing just the selected provider patch. Confirm `cargo metadata --format-version=1 --locked` and `cargo tree --locked -p music-comp-mt --edges normal`. The normal edge and manifest must point to the selected provider. Archive exports do not carry Git metadata, so verify revisions at export. The source pair keeps the versioned requirement and development lock.
2. Run `cargo fmt --all -- --check`, `make lint`, `make docs`, `make coverage-check` and the locked matrix below. Run the instrumented checks under a separate owned target. The default MSRV installation lacked cargo-fmt. For provider checks an isolated Rustup home contained exact Rust 1.91.0 with Clippy and rustfmt. Repeat the seven provider CI commands on stable and 1.91.0. Verify the packaged notices, examples and external clients against the actual extracted libraries.
3. For the public comparison use the Bash block below. Set MT and DM to absolute local repository paths containing the stated commits. Set PROBES to the absolute path of `project08-discrete-maths-migration/arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts` in the mt-rs planning worktree. Start in a neutral directory with no inherited Cargo override. Use the same Rust toolchain for both sides. Debug output can change across compiler versions.
4. Run the original [predecessor replay](https://github.com/music-comp/discrete-maths/blob/40ee73751cd2a7cee7807ea8dbde3c8a703d4a91/artifacts/reproduce.sh) on a clean f56c915 checkout. A scratch clone initially failed on hard-link permissions. A local clone with --no-hardlinks worked. On the candidate compile the same check-harmony.rs and four-returns/transport.rs with the rustc flags in the public comparison, run check-orbits.py with its sibling files, compare walk.txt, render.py output and strict reader inputs with the original. Use the prior parity.rs and compare-dyads.rs in the same manner.
5. Repeat the prior three-archive helper on this pair, changing only the literal 0.7.2 package names to 0.7.3 in scratch. Hash .crate bytes and inspect packaged Cargo.lock before consumer builds rewrite patched edges. Check both extracted identities via CLI and client metadata. Run the probes on the extracted default-feature mt rlib selected by its Cargo fingerprint and compare CLI outputs. Separately run `make package-check` online without a patch. That last route still lacks the registry provider.

```sh
(
  set -eu
  export RUSTFLAGS="-D warnings" CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
  for tool in stable 1.91.0; do
    cargo "+$tool" test --workspace --all-features --locked
    cargo "+$tool" test -p music-comp-mt --locked
    for f in midi serde midi,serde; do
      cargo "+$tool" test -p music-comp-mt --no-default-features --features "$f" --locked
    done
  done
)
```

### Public comparison

```bash
(
  set -euo pipefail
  : "${MT:?mt-rs clone}" "${DM:?discrete-maths clone}" "${PROBES:?mt-rs Slice03 artifacts directory}"
  scratch=$(mktemp -d)
  echo "$scratch"
  mkdir -p "$scratch"/{dm,reference,paired,cargo}
  git -C "$DM" archive 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c | tar -xf - -C "$scratch/dm"
  git -C "$MT" archive b9322363edf24d8aa60a36efba6343bbc5d9c7cb | tar -xf - -C "$scratch/paired"
  git -C "$MT" archive 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef | tar -xf - -C "$scratch/reference"
  if test -d "${CARGO_HOME:-$HOME/.cargo}/registry"; then
    ln -s "${CARGO_HOME:-$HOME/.cargo}/registry" "$scratch/cargo/registry"
  fi
  export CARGO_HOME="$scratch/cargo"
  cd "$scratch"
  for side in reference paired; do
    if test "$side" = paired; then
      printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s/dm" }\n' "$scratch" > "$CARGO_HOME/config.toml"
    fi
    export CARGO_TARGET_DIR="$scratch/$side-target"
    (cd "$side" && cargo build --locked -p music-comp-mt && cargo build --locked -p music-comp-mt-cli)
    d="$CARGO_TARGET_DIR/debug"
    for probe in coordinates spelling voices; do
      rustc --edition 2021 -D warnings -L "dependency=$d/deps" \
        --extern "music_comp_mt=$d/libmusic_comp_mt.rlib" "$PROBES/$probe.rs" -o "$side-$probe"
      "./$side-$probe" > "$side-$probe.txt"
    done
    "$d/mt" oth identify --dyads E B C G > "$side-sextet.txt"
  done
  for probe in coordinates spelling voices sextet; do
    cmp "reference-$probe.txt" "paired-$probe.txt"
    shasum -a 256 "paired-$probe.txt"
  done
)
```

### Staging from the same commits

Use Bash on macOS with Python 3.12 or later, Cargo, Git, Make and read access to the registry. The scratch directory printed by the helper contains the verification log, three archives, their checksums and the extracted consumers. Require a successful exit and inspect the manifest paths. A failure before archive creation gives no packaging result.

```sh
(
  set -euo pipefail
  scratch=$(mktemp -d)
  helper=project01-extract-general-maths/arc01-cyclic-structure/slice04-scale-and-composition/artifacts/stage-packages.sh
  git -C "$DM" show "40ee73751cd2a7cee7807ea8dbde3c8a703d4a91:$helper" \
    | sed 's/0\.7\.2/0.7.3/g' > "$scratch/stage073.sh"
  bash "$scratch/stage073.sh" \
    "$DM" 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c \
    "$MT" b9322363edf24d8aa60a36efba6343bbc5d9c7cb
)
```

### Reproduced results

| Observation | Matched population | SHA-256 |
|---|---|---|
| Public coordinates | 9,569 rows plus assertions over every written note | dac5e498eacad6586d345a664869fd08e79a1a5bc497907c569f66c8791f756c |
| Staff and voices | 6,125 staff comparisons plus 36 ranked cases | fcc59f8569cf2a1a3e4907b994e6bb5866eb0d9a85f0f85fbe2055031fb228d0 |
| Written scales and chords | 4,116 scale and 31,164 chord results | 40effe47306080e202614429eeef91222bbfb576b96861f1c119574157c55211 |
| Existing public comparison | 25,714 rows | 04a5b833b05554352c40ec57eb9a33598360c77fd40cac8adbdfbdecf835126b |
| Ordered dyad comparison | 20,736 inputs | df6ec3d38cadf7b1706478d4600b1e9fc334d8093afaf6234da4ae5a6c9ad6cd |
| Four Returns | 49 rows, four voices, 52 attacks | 31f20d3ab1f8525f29563d17e6a9db0058760fc38a83de847cec54cec93697a0 |

Sophie reran the Bash public comparison from new exports. All three hashes matched the table. The E–B and C–G example matched the 0.7.3 CLI output exactly (SHA-256 7bbad37aea4b243d697407db61c10ab14a1340214fe2610a9a3ed5430f2e947e).

The full comparison includes raw interval counts, pitch movement, 1,225 spelling pairs, 14 modes with 35 tonic spellings, both scale directions, figured-bass boundaries, all 1,728 ordered chromatic triples and 256 single-note byte inputs under all three duality settings. Focused tests and the independent reviewer supply separate oracles. These comparisons do not exhaust every melody or voicing.

## Scope after Arc02

Signed movement may cross a period in either direction. Canonical directed distance is zero for equal endpoints. Ordered positive gaps preserve a full turn. Arc03 should use these conventions for transformations and interval-class calculations while keeping naming, ties and representation explicit. Sophie owns that plan and first handoff when authorised.

Local checks and staged archives establish the development pair. Normal registry-only packaging still fails because music-comp-discrete-maths 0.1.0 is absent from crates.io. Duncan and Sophie retain release decisions, registry availability, the registry lock and checksums, clean installation, mt-rs 0.8.x CI trigger coverage and actual hosted results. The earlier hosted provider run covered 03df7dc. Both projects stay active. Neither a remote change nor work on Arc03 was authorised here.
