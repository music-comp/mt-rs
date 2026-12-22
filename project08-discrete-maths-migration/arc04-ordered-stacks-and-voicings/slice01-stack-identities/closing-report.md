# Stack identity, duals and alterations · Local acceptance

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sophie accepted S01–S05 after CDC's independent decision. Provider `e715c3c16e17875d72904c168fbb3c36b88381e6`, mt-rs `4a79cdc1b7cda7a97a198e966ab09c0647f7c965`. Each assignment shared across two plans has a single delivery and one joint decision. The records below preserve CC's proposed status at handoff. Temporary file and log names in the contributor records refer to private scratch. The committed source and tests are the delivered change.

## Manager verification

Sophie ran from the two Git archives. Locked metadata located the direct provider at the intended export. The actual composite action shell block ran against a detached local clone of its declared revision. Both Cargo versions selected that clone and the action refused to overwrite its previous configuration. Hosted CI remains a separate gate.

Formatting, make lint, make docs and make coverage-check passed with 8,370 of 8,651 lines covered (96.75%). Stable 1.95.0 and exact 1.91.0 passed locked workspace tests with all features plus separate default, midi, serde and midi,serde library runs per toolchain with warnings denied.

Source and extracted libraries matched the 0.7.3 reference byte for byte across 162,663 transcript rows. These overlap in musical coverage. They comprise 25,714 public observations, 20,736 ordered dyad inputs, 9,569 coordinates, 35,280 spelling results, 6,161 voicings, 25,610 finite and harmony records 495 adjacency rows, 28,224 pivot comparisons and 10,874 stack records. Eight CLI calls, all 14 orbits, 9,600 directed transports and Four Returns agreed, including the 49-row walk and 52 attacks in the identical MIDI. The added stack comparison includes 648 recipes, 2,016 names, 495 quartets, 256 byte inputs, 5,472 orderings and 1,987 physical examples. Each transcript and the three musical outputs were compared directly.

The unpatched registry check still fails on the unpublished music-comp-discrete-maths 0.1.0. The isolated three-package stage passed. The three packaged lock edges match the actual archive hashes. CLI and external client metadata select the extractions. Each Rust file was compared with the source and extraction.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | 0a99b13523eb7e51eff52aee791e789037f39da7e8943606c72b66ccbe4e96ae |
| music-comp-mt-0.7.3 | aff2eb2bd9e45f839698597cfe1ec9a08122492c2fc6a9d5e9297f68c5fdda88 |
| music-comp-mt-cli-0.7.3 | 7585d2c1467a2db8cbac6e3bc2ce53018bd181f4a37247026b710852dbbfe226 |

### Selection and notation

The provider enumerates index permutations on the sorted basis. Mapping them through a strictly increasing array preserves lexical order, so the first admissible permutation has the same priority as in the former 24-row table. An independent enumeration by root and raw recipe checks both families and compares the minimum in each bucket. There are 204 singletons plus 24 doubletons per family. On 13 sets the independently selected quartal start differs from the reversed quintal choice.

The parser subtracts consecutive member displacements and adds back the nominal gap. The formatter sums the deviations from that gap. Both begin with zero deviation at the root. An interior member can therefore return to zero displacement even when both adjacent gaps change. The public probe checks all 2,016 displays and all 5,472 possible orders of the admitted sets. The legacy interval form and all three Jazz policies are part of the display comparison.

For the issued ledger, S01 covers the pin, validation and wire behaviour. S02 is the recipe domain. S03 is the quartet selection and raw reversal evidence. S04 covers display, parsing and order recognition. S05 combines the full delivery checks with the independent verdict. This numbering governs where CC grouped the same evidence differently.


The [stack client](artifacts/stack-check.rs) is a standalone comparison against the reference. Build music-comp-mt --locked --all-features with the pin configured as in the development guide. From this slice directory, set d to the absolute debug target directory and run the following with a fresh output directory for each revision. The reference needs no patch. Compare the resulting files with cmp.

```sh
rustc -D warnings --edition 2021 -L "dependency=$d/deps" --extern "music_comp_mt=$d/libmusic_comp_mt.rlib" artifacts/stack-check.rs -o "$d/stack-check"
"$d/stack-check" > "$d/stack.txt"
shasum -a 256 "$d/stack.txt"
```

Expected SHA-256 is `efde3f7664364e7fc32303df5d986265b1cc364bc827d3e33f3a625f011d7212`.

## Contributor evidence

### CC intake · Arc04 stack identities

GPT-6 Luna High. Read both issued prompts, slice plans and ledgers, both
Arc04 plans and ledgers, project proof sections, Arc03 closes and planning
AGENTS. Read collaboration-framework, Rust, testing and work-verification
guidance, manifests, CI, NOTICE, README, Makefile and CLAUDE. Read the
specified quintal, quartal and OTH sources, tests, reexports and use sites.
Recorded per-file log --follow, blame and historical show in private
scratch. Source files and exact identities were checked before edits.

Provider e715c3c16e17875d72904c168fbb3c36b88381e6 and adopter
43427eb8720aacc491efc015d650556912f4954f were clean at intake.
Only private Git archive exports were edited. Cargo home links only the
registry cache. No shared checkout, index or remote was changed.

Readback to Sophie covered ordered stack validation and selection, raw
complement versus reversal, notation integration and differences, exact
errors, independent quartal selection and retained musical policy.
Physical voicing and fibre operations remain deferred.

### CC proposed close · Arc04 stack identities

mt.patch (`mt.patch` in scratch) applies to 43427eb. Provider e715c3c is read-only.
Final patch applied to a fresh archive and all nine changed paths compared
byte-for-byte. Sophie owns application and integrated validation. CDC
independently verifies the actual commit.

| Row | Proposed disposition | Evidence |
|---|---|---|
| S01 | Done | Stack root/range/duplicate/step precedence retained. Canonical walk after raw validation; directed distances, slice reversal, lazy lexicographic permutations. Independent selection retains the sorted first valid candidate. |
| S02 | Done | Independent recipe oracle covers 324 inputs per family, 252 valid each, 228 sets, 204 single and 24 double generators per family. Checks all 495 quartets and 13 independent-selection differences. |
| S03 | Done | 2,016 name/bass round trips, raw complement for all 256 bytes, duplicate and invalid-input precedence, distinct raw reversal. Existing OTH, quartal and quintal tests pass. |
| S04 | Done for focused gates | Formatting, denied Clippy, locked metadata and all-feature library tests pass. Affected locked integration suites and new tests pass. Provider action and guide pin updated together. Full external 5,472-order and paired release proof remain with Sophie. |
| S05 | Pending independent review | All changed sites accounted for below. Full pair and independent acceptance remain with Sophie and CDC. |

#### Operations and provenance

- Stack construction uses walk after validating root and each raw interval.
  The raw ordered tuple remains unsorted. Directed distances and lazy
  permutations replace local arithmetic and the production permutation table.
- Quartal construction validates root, count and raw steps first, maps
  duplicate errors to QuartalError::DuplicatePitchClasses and preserves
  the independent selection policy. Orbit projection uses the same stack.
- Quartal interval conversion reverses and complements normalized bytes.
  Quintal raw reversal preserves bytes. The two public tuple types remain.
- OTH notation integrates deviations and parses differences with zero as
  the initial displacement. Spelling, bass and parser policy remain local.
- Historical fork 20c9f2a is by Ozan Kaşıkçı. Later stack, duality and
  notation witnesses are Duncan McGreggor's work. Per-file history and
  blame are retained in *.history and *.blame, with fork.txt.

#### Commands and results

In gate-mt, a private manifest patch links the exact provider archive.
With private CARGO_HOME, CARGO_TARGET_DIR and CARGO_NET_OFFLINE=true:

```sh
cargo fmt --all -- --check
cargo clippy --locked -p music-comp-mt --all-targets --all-features -- -D warnings
cargo metadata --locked --format-version 1 --no-deps
cargo test --locked -p music-comp-mt --all-features --lib
cargo test --locked -p music-comp-mt --all-features --test ordered_stack_identity
for area in quintal quartal oth; do
  cargo test --locked -p music-comp-mt --all-features --test tests -- "$area"
done
git apply --check "$S/mt.patch"
```

All exited 0. See gates.log and final-test.log. The new three tests
include every name/bass combination. Existing integration tests cover
all ordered OTH readings, spelling, Jazz, lineage and Serde. The
initial repeated constant smoke assertion was removed in favour of
actual stack/bass round trips. The patch prefix normalization was
corrected before fresh-archive application. No public signatures,
manifest, lock, version or physical voicing code changed.
