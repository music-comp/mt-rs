# Project08 · Arc03 · Finite sets and transformations · Local close

[Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent verdict](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Public replay](slice01-set-actions/artifacts/replay.sh) · [Harmony](slice01-set-actions/artifacts/finite-music.rs) · [Adjacency](slice01-set-actions/artifacts/exchange.rs) · [Pivot chords](slice02-identification-and-harmony/artifacts/pivots.rs) · [Group laws](slice02-identification-and-harmony/artifacts/actions.rs)

Sophie accepted this arc locally on 22 December 2026 after CDC verified the combined result. Only P03 advances in the parent ledger.

## What moved

The same four notes raise three different questions. Which points occur on the circle? Which templates contain them? Which tone was heard first? A T/I orbit can discard duplicate images. A parent search must preserve distinct names for those images. Chord recognition must also preserve repeated pitches and the order of candidate roots. Collapsing identical template images would lose valid roots. Collapsing repeated input notes would lose the distinction between occurrences.

The provider now owns cyclic sets, translation and inversion, normal and prime forms, interval counts, orbits, first rotation indices, translated containment, rooted steps, combinations and single exchanges. mt-rs keeps the vocabulary, interpretations, spelling and validation. The migration covers the public pitch-class sets and both OTH families, recognition, diatonic and pivot chords, secondary dominants and P/L/R actions. Dependency declarations, lockfiles, package versions, MIDI rules and wire formats stayed unchanged. The CI source pin and its development guide moved together.

## Delivery and authority

| Stage | discrete-maths on release/0.1.x | mt-rs on release/0.8.x |
|---|---|---|
| Input | `26ec9b1324bb46d7b75e04ee8e090bcf60278e9c` | `abd53eab409beec4a2286da0177a7af9ea616a05` |
| Finite operations | `b6241fabca5f9e50694f16feadda222c49e129ab` | unchanged |
| Set actions | unchanged | `ed3680f98481c2a90a59cbca8fb7ab6e282b1e25` |
| Identification and harmony | unchanged | `43427eb8720aacc491efc015d650556912f4954f` |

- [slice01-set-actions](slice01-set-actions/closing-report.md) · [Ledger](slice01-set-actions/ledger.md) · [Review](slice01-set-actions/cdc-verification.md)
- [slice02-identification-and-harmony](slice02-identification-and-harmony/closing-report.md) · [Ledger](slice02-identification-and-harmony/ledger.md) · [Review](slice02-identification-and-harmony/cdc-verification.md)

The counterpart is project01-extract-general-maths/arc03-finite-sets-and-transformations on the other planning branch. The provider-only slice preceded the two joint changes. Sophie initiated each assignment, reviewed and applied the patches and checked the commits. CC (GPT-6 Luna High) worked in isolated exports. CDC (GPT-6.1 Sol High) independently evaluated the leaves and composition. The additional first-slice prompt covered combinations and exchange before delivery. Preparatory work overlapped review. Each integrated change followed the preceding acceptance. The original and supplemental assignments remain in the slice directories.

## Combined result

Sophie ran from the two Git archives. Locked metadata located the direct provider at the intended export. The actual composite action shell block ran against a detached local clone of its declared revision. Both Cargo versions selected that clone and the action refused to overwrite its previous configuration. Hosted CI remains a separate gate.

Formatting, make lint, make docs and make coverage-check passed with 8,323 of 8,606 lines covered (96.71%). Stable 1.95.0 and exact 1.91.0 passed locked workspace tests with all features plus separate default, midi, serde and midi,serde library runs per toolchain with warnings denied.

Source and extracted libraries matched the 0.7.3 reference byte for byte across 123,565 transcript rows. These overlap in musical coverage. They comprise 25,714 public observations, 20,736 ordered dyad inputs, 9,569 coordinates, 35,280 spelling results, 6,161 voicings, 25,610 finite and harmony records and 495 adjacency rows. Eight CLI calls, all 14 orbits, 9,600 directed transports and Four Returns agreed, including the 49-row walk and 52 attacks in the identical MIDI. The exchange probe uses bit masks and XOR independently of production. All 245,025 ordered pairs gave 1,200 directed links on 228 admitted vertices.

The unpatched registry check still fails on the unpublished music-comp-discrete-maths 0.1.0. The isolated three-package stage passed. The three packaged lock edges match the actual archive hashes. CLI and external client metadata select the extractions. Each Rust file was compared with the source and extraction.

| Staged archive | SHA-256 |
|---|---|
| music-comp-discrete-maths-0.1.0 | f114d04612e7aa2c770e94f343b29b1cdfc4ccc41380e0dcb1aae40c534d155d |
| music-comp-mt-0.7.3 | 762b9d598bf72f067455c1395ee835bb389a1ed5db80f1cb2ce649c86d01e320 |
| music-comp-mt-cli-0.7.3 | 36619a7eead420d4378e4a41e58d6e80a9578b8fd57e4ca0135f13e16aabdfad |

The reference was unmodified mt-rs 0.7.3 at `2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef`. A separate pivot check compares all 28,224 ordered pairs of the 168 tonic and mode contexts, including empty results, against a bit-mask join. It also matches the unmodified version byte for byte. Combined with the seven preceding transcripts this gives 151,789 rows. Some observations exercise the same musical cases. Coverage is a separate measurement.

| New comparison | Rows or calls | SHA-256 |
|---|---:|---|
| Finite sets, identification and harmony | 25,610 | b711044e2bc2b504fd821f4fd4a603509bf2510713e821ba3b66767850e00c57 |
| Adjacency over all four-sets | 495 | 8aad1cdd0904d369f3aa9e7ab0e5e079f00793a27237ee29cde30015f2492e62 |
| Ordered pivot contexts | 28,224 | 9d8c6985e28fe3bdc72d9b95a8ba263478995c1be5f0227e195a20d2b591f89e |
| CLI including E–B and C–G | 8 calls | 5be38241ed7a6de37d2a0c2cc66e1aff0ba6cb925988178d9398c4872ae68875 |

One correction to the proof matters for future comparisons. The 228 legal sets have 600 undirected edges or 1,200 directed moves. The earlier draft doubled an already directed count. The transport replay expands the 1,200 moves into 9,600 ordered transports. Separate CLI and library transcripts cover dyads. Comparing those unlike files during scratch verification gave a format mismatch. The correct earlier library output matched, including 1,824 stack readings, 696 dyad readings and 18,216 rejections.

## Which orbits survive the musical rule?

Sophie checked all 4,096 subsets under all 24 × 24 ordered pairs of affine actions in both the source and staged builds. For signs s and t and offsets k and j, applying sx + k followed by tx + j gives (ts)x + (j + tk) modulo twelve. Every one of the 2,359,296 comparisons passed in each build. The orbit size times the stabiliser size was always 24, including for the empty set.

| Distinct images | Stabiliser size | Four-note orbits | Legal OTH orbits | Legal sets |
|---:|---:|---:|---:|---:|
| 3 | 8 | 1 | 0 | 0 |
| 6 | 4 | 2 | 2 | 12 |
| 12 | 2 | 12 | 6 | 72 |
| 24 | 1 | 14 | 6 | 144 |
| Total | | 29 | 14 | 228 |

Every image in each orbit had the same classification, including the unnamed cases. In particular, OTH admits whole orbits. The input vocabulary selects which of them belong. This check is independent of the count from direct legal-generator enumeration.

## Eight orders, four Jazz symbols

The CLI accepts C G D A and C G A D as different stacks over the same bass. Both reduce to D7sus4/C. The Jazz conversion cannot reconstruct which open stack, traversal or inversion was played.

| Input order | OTH | Inversion | Jazz |
|---|---|---:|---|
| C G D A | C⟨5⟩ | 0 | D7sus4/C |
| C G A D | A⟨4⟩/C | 3 | D7sus4/C |
| D A G C | C⟨5⟩/D | 1 | D7sus4 |
| D A C G | A⟨4⟩/D | 2 | D7sus4 |
| G C A D | C⟨5⟩/G | 2 | D7sus4/G |
| G C D A | A⟨4⟩/G | 1 | D7sus4/G |
| A D C G | C⟨5⟩/A | 3 | D7sus4/A |
| A D G C | A⟨4⟩ | 0 | D7sus4/A |

Sophie compared exit status, stdout and stderr for each of the 24 permutations on unmodified 0.7.3, the final source and the staged CLI. All three agreed. Exactly eight had a stack perspective, with one reading per family and inversion. The other sixteen did not yield a stack reading. Octave-free input establishes order only. The original set and the bass alone leave two possibilities in each row pair.

The registered C3 G3 D4 A4 example gives C Lydian in G major. As a separate same-root comparison, C3 F3 Bb3 Eb4 gives C Locrian in D♭ major, F7sus4/C and an open dual of E♭⟨5⟩. That is a different four-set from the A⟨4⟩ open dual of C⟨5⟩. The ordered E B C G example remains E[5] together with C[5], rendered Cmaj7/E. D–A is the shared dyad of the two pure candidate parents D⟨5⟩ and C⟨5⟩. This is a structural observation. It makes no claim about the perceived resolution.

To inspect the same orders, set MT_BIN to the executable under test and use the following.

```bash
python3 - "$MT_BIN" <<'PYTHON'
from itertools import permutations
import subprocess, sys
for notes in permutations("CGDA"):
    response = subprocess.run([sys.argv[1], "oth", "identify", *notes],
                              capture_output=True, text=True)
    print(notes, response.returncode, response.stdout, response.stderr)
PYTHON
"$MT_BIN" oth identify C3 F3 Bb3 Eb4
"$MT_BIN" oth identify --dyads E B C G
```

## Ownership and historical coverage

A site is an operation in a named production function, counted once even where the function repeats it for several intervals. For F07 count the two prior representative builders once each and list all downstream uses. Earlier cyclic laws reappear only where this arc migrated another use. F01–F17 span 32 extracted or newly adopted sites, D01–D05 cover 12 standard-library sites, and R01–R10 cover 22 musical or validation sites. In total, 32 operation keys and 66 sites with zero unresolved within this arc. The direct inherited subset has one delegated key at two sites (D03) and two retained keys at two sites (R04 and R05). Zero directly inherited extractions in this increment. Subsequent searches in inherited modules are counted according to their actual introduction.

Paths are relative to crates/mt/src. Historical pins refer to mt-rs. Compare git log --follow, pickaxe searches on the named functions, blame at the old and current paths and git show on both sides of the cc84e27 directory move. The 40 Rust files under src at 20c9f2ad846eb3126106c44b4f8b80bb6873fed3 have no set_class, quintal, quartal, harmony, analysis, neo_riemannian or oth module. Duncan McGreggor introduced the two identify methods at 263d1bc and 1982c1f and the subsequent set, harmony and OTH work. Authorship of earlier vocabulary and rotation rules is retained below. The provider's NOTICE credits the musical sources and preserves both MIT notices.

| Key | Former or current site and callers | Historical witness | Law or domain | Decision | Destination | Sites | Evidence or reason |
|---|---|---|---|---|---|---|---|
| D01 | set_class/mod.rs new, contains | 8ebcf25 | unique residues and lookup | delegate | BTreeSet collect and contains, primitive remainder | 2 | Native storage keeps established derives. Raw byte and malformed wire controls. |
| D02 | scale/mod.rs Scale::identify, quintal/modes.rs parent_scales and OrbitModes::deserialize | 1982c1f, 2271858, 89a727e | stable ordering and canonical wire ordering | delegate | Rust slice sort methods | 3 | Size then tonic then mode for scales. Size then type then tonic with stable template order for queries. Nested records have their own order. |
| D03 | scale/mod.rs interval recipe, chord/mod.rs pitch and spelling order, quintal/modes.rs rotate_steps | 8e35eb6, c22939f, 7b1e8ca | rotate a given slice | delegate | slice::rotate_left | 3 | A known shift needs no period search. Tim van Cann's scale rotations and Henry Sloan's chord rotation are inherited. F08 handles discovery of distinct shifts. |
| D04 | oth/dyad.rs DyadPair::lineages | 2439924 | keyed join | delegate | BTreeMap::get and existing sort | 1 | Ordered dyad lineage transcript. Shared neighbour policy stays local. |
| D05 | quintal/modes.rs step_size_multiset, OrbitModes::deserialize and ParentScale::new | 7b1e8ca, 89a727e | native sorting and duplicate detection | delegate | slice::sort, BTreeSet::insert and slice::windows | 3 | Repeated step sizes are allowed. Repeated parent identities and repeated pitch classes are errors. |
| F01 | set_class/mod.rs PitchClassSet::transpose, quintal/group.rs transpose, quintal/modes.rs transposed_pattern and parent_scales | 8ebcf25, 90dce44, 89a727e, 2271858 | translation on finite residues | extract | CyclicSet::translated | 4 | All sets and quartets, signed extremes. Keep validated chord array. |
| F02 | set_class/mod.rs PitchClassSet::invert, quintal/group.rs invert and invert_transpose | 8ebcf25, 90dce44 | affine reflection | extract | CyclicSet::reflected | 3 | Zero and shifted axes. All 98,304 set actions. |
| F03 | set_class/mod.rs normal_form | 38f2d98 | minimum span then offsets then start | extract | CyclicSet::normal_order | 1 | 4,096 masks including ties and wrap. |
| F04 | set_class/mod.rs prime_form including old zeroing | 8ebcf25, 38f2d98 | least zeroed T/I pattern | extract | CyclicSet::prime_form | 1 | 224 classes, brute-force action oracle. |
| F05 | set_class/mod.rs interval_vector | 8ebcf25 | unordered folded distances | extract | CyclicSet::interval_class_counts | 1 | Count tritones once. Six zero-filled byte slots stay local. |
| F06 | quintal/group.rs orbit | 90dce44 | sorted distinct T/I images | extract | CyclicSet::orbit | 1 | Symmetric and unnamed images allowed. Checked over 495 sets. |
| F07 | quintal/orbit.rs classify_orbit and quintal/modes.rs former local constructor | 90dce44, 7b1e8ca, aa7ccd9 | prefixes with modular projection | extract | sequence::exclusive_prefix_sums and cyclic::translate_with_carry via orbit_representative | 2 | Two former definitions, one adapter. Also serves orbit_step_sequence, forte_number, OrbitModes deserialisation, verify_fiber_mode_connection and all_parent_scales. All 14 labels. |
| F08 | quintal/modes.rs orbit_modes | aa7ccd9 | first index of each cyclic word | extract | finite::distinct_rotation_indices | 1 | Raw rotations preserved even with T6 symmetry. |
| F09 | quintal/base_space.rs enumerate_all | ae7796a | ordered fixed-size subsets | extract | finite::combinations | 1 | 495 candidates filtered to 228 legal sets. |
| F10 | quintal/base_space.rs is_adjacent | ae7796a | one deletion and one insertion | extract | finite::single_exchange | 1 | Merge sorted sets without allocation. XOR control on every pair. |
| F11 | quintal/base_space.rs is_adjacent, harmony/diatonic.rs build_diatonic_chords, oth/dyad.rs Dyad::from_pitch_order, oth/identify.rs spell and inversion, oth/jazz.rs suffix | ae7796a, 7839cd3, 2439924, df9fab8, ed64cf7 | directed circular difference | extract | cyclic::forward_distance directly or via note::pitch_class_distance | 6 | 1 and 11 selected by OTH, including 11 to 0. |
| F12 | chord/mod.rs Chord::identify | 263d1bc | successive sorted distances from one distinguished occurrence | extract | finite::rooted_steps | 1 | All 20,736 ordered four-pitch inputs. Equal pitches produce zero gaps. Keep positional root choice. |
| F13 | scale/mod.rs Scale::identify via harmony/compatibility.rs compatible_scales and quintal/modes.rs parent_scales | 1982c1f, cef872b, 2271858 | all translations containing target | extract | CyclicSet::translated_containing | 2 | 4,096 subsets and 495 parent queries. Do not deduplicate symmetric roots. |
| F14 | quintal/modes.rs OrbitModes::deserialize | 89a727e | period-aware set inclusion | extract | CyclicSet::is_subset | 1 | Keep validation and wire order separate. Malformed parent entries rejected. |
| F15 | analysis/secondary.rs secondary_dominant, neo_riemannian/mod.rs transform, oth/dyad.rs Dyad::pitches, oth/identify.rs natural_scale | a2f3b2f, 801c736, 2439924, df9fab8 | single-point translation | extract | cyclic::translate_with_carry via note::transpose_pitch_class | 4 | 168 contexts, 72 PLR cases, dyad and pure-stack spellings. Keep quality-specific steps. |
| F16 | harmony/common_tones.rs common_tones | 61c0b53 | canonical right-hand membership | extract | CyclicSet::contains | 1 | Scan the first argument with duplicates intact. Reversed spellings are observable. |
| F17 | harmony/pivot.rs pivot_chords | b82bf48 | equality of canonical finite sets | extract | CyclicSet equality | 1 | Normalise the second key once per chord, keep the ordered Cartesian comparison and first-key spelling. |
| R01 | set_class/mod.rs forte_number via set_class/forte.rs lookup | 8ebcf25 | Forte name table | retain | mt-rs | 1 | Prime is F04. Lookup cannot infer a catalogue name from the group action alone. |
| R02 | quintal/orbit.rs classify_orbit, quintal/modes.rs orbit_modes | 90dce44, 7b1e8ca, aa7ccd9 | declared orbit and mode identities | retain | mt-rs | 2 | First declared representative and raw rotation label preserve aliases. Quartal wrappers reuse the same actions. |
| R03 | quintal/base_space.rs enumerate_all, is_adjacent | ae7796a | legality and neighbour policy | retain | mt-rs | 2 | 267 quartets excluded. Both endpoints must qualify. Graph traversal is Arc05. |
| R04 | chord/mod.rs Chord::from_interval | 4eb377a | step vocabulary | retain | mt-rs | 1 | Inherited Reece McMillin recognition table, now extended. Equal step input is interpreted by quality and number. F12 supplies the steps. |
| R05 | scale/scale_type.rs ScaleType::from_mode | 34bb75c, 18dc5e2, daa33bb, c714b92 | mode-to-recipe selection | retain | mt-rs | 1 | Ozan Kaşıkçı’s mapping with XBagon’s signature change and later additions. Ascending C recipes checked against every subset. |
| R06 | chord/mod.rs Chord::identify, scale/mod.rs Scale::identify, quintal/modes.rs parent_scales | 263d1bc, 1982c1f, 2271858 | caller-specific choice of candidate and ordering | retain | mt-rs | 3 | First bass occurrence, empty scale query, both Octatonic templates, Chromatic validation. See F12–F14 and D02. |
| R07 | neo_riemannian/mod.rs transform and transform_chain | 801c736 | P/L/R quality and error rules | retain | mt-rs | 2 | P fixes the root. L and R depend on quality. Unsupported quality and chain precedence retained. |
| R08 | analysis/roman.rs roman_numeral, analysis/secondary.rs secondary_dominant, harmony/diatonic.rs build_diatonic_chords | 4e7fe4d, a2f3b2f, 7839cd3 | harmonic degree and quality labels | retain | mt-rs | 3 | Third stacking and quality tables use F11 and F15. 2,016 tonic, mode and pitch cases. |
| R09 | oth/dyad.rs Dyad::from_pitch_order, oth/identify.rs spell, inversion and natural_scale, oth/jazz.rs suffix | 2439924, df9fab8, ed64cf7 | spelling, dual direction, suspension and natural parent policy | retain | mt-rs | 5 | Spelled tritones, accidental fallback, bass and rank ties, natural scales for the pure families only. F11 and F15 supply the distances and shifts. |
| R10 | quintal/modes.rs verify_multiset_uniqueness and verify_fiber_mode_connection | 5ee9232 | verify the declared orbit catalogue | retain | mt-rs | 2 | The first offending pair and its exact musical error matter. Sorting uses D05. Physical lifting belongs to Arc04. |

Former src/chord.rs and src/chord/chord.rs now live in chord/mod.rs. Former src/scale.rs and src/scale/scale.rs now live in scale/mod.rs. The errors, number, quality, mode and scale_type leaves map to their namesakes in those two modules. These carry error or musical vocabulary, including R05. The former WASM front ends were removed at c89d49a. The [previous inventory](../arc02-coordinates-and-intervals/closing-report.md#ownership-and-historical-coverage) traces the note and interval dependencies. Chord::from_string keeps ordered positive gaps from Arc01. It cannot substitute for F12, which admits zero gaps and reorders other tones. Serde validates before reduction. Unit, integration and independent examples deliberately retain alternative calculations for falsification.

The source sweep included reexports, aliases, tests and examples. The quartal views route to the same group operations. Pitch-class display, error definitions, generated names, closure of the musical mode library, roman degree lookup and chord recipes supply policy or data. The CLI and examples consume the same public APIs. Remaining physical pitch projections, reversal, stack steps, fibre transport and bass ordering belong to Arc04. Graph storage, distances, centrality and passage enumeration belong to Arc05. Ranking, cost paths, harmonisation, CLI and the complete two-tree audit belong to Arc06. These are distinct project assignments. The broader project ledger remains open.

## Reproduce the checks

Use Bash, the two local Git clones, the mt-rs planning worktree, stable 1.95.0 and exact 1.91.0. Set DM, MT and PLAN to the absolute paths of the discrete-maths clone, mt-rs clone and mt-rs planning worktree. The script builds separate 0.7.3 and candidate exports and accepts an optional successful staging directory. It also checks the workflow pin. Supply registry read access for the original stage helper. The only change to that helper is the 0.7.3 version literal in scratch.

```bash
set -euo pipefail
: "${DM:?}" "${MT:?}" "${PLAN:?}"
provider=b6241fabca5f9e50694f16feadda222c49e129ab
candidate=43427eb8720aacc491efc015d650556912f4954f
probes="$PLAN/project08-discrete-maths-migration/arc03-finite-sets-and-transformations/slice01-set-actions/artifacts"
helper=project01-extract-general-maths/arc01-cyclic-structure/slice04-scale-and-composition/artifacts/stage-packages.sh
work=$(mktemp -d)
git -C "$DM" show "40ee73751cd2a7cee7807ea8dbde3c8a703d4a91:$helper" \
  | sed 's/0\.7\.2/0.7.3/g' > "$work/stage.sh"
bash "$work/stage.sh" "$DM" "$provider" "$MT" "$candidate" | tee "$work/stage.log"
stage=$(awk 'NR==1 {print $3}' "$work/stage.log")
bash "$probes/replay.sh" "$DM" "$MT" "$candidate" "$stage"
```

For native checks export both commits into new directories. Use the same disposable Cargo home as the replay and its patch only inside the mt-rs export, with fresh target directories for coverage, the matrix and the client. Confirm the direct relationship in cargo metadata --locked --format-version 1 and cargo tree --locked -p music-comp-mt --edges normal. From that mt-rs export run the following.

```bash
set -euo pipefail
cargo fmt --all -- --check
make lint
make docs
CARGO_TARGET_DIR="$(mktemp -d)" make coverage-check
export RUSTFLAGS="-D warnings"
for tc in stable 1.91.0; do
  cargo +"$tc" test --workspace --all-features --locked
  cargo +"$tc" test -p music-comp-mt --locked
  for f in midi serde midi,serde; do
    cargo +"$tc" test -p music-comp-mt --no-default-features --features "$f" --locked
  done
done
```

Run make package-check separately outside any patched configuration. The ordinary registry result must be revisited before release. A path-patched build cannot verify registry availability or a registry checksum.

The [Arc02 comparison](../arc02-coordinates-and-intervals/closing-report.md) gives the other five probe sources, prior digests and the music replay procedure. Substitute the pins above for the candidate pair. The independent 0.7.2 walkthrough at f56c915 remains historical. Run the same check-harmony and Four Returns transport programs against the candidate and the extracted default library, compare the walk and rendered MIDI, then run the locked MIDI reader. The comparison scripts deliberately preserve old algorithms outside product code.

## Remaining boundaries

For a future coordinated push, send the provider branch to GitHub first because the mt-rs workflow checks out its exact commit. No hosted result is claimed for either new revision. A crates.io release still needs a published provider, registry-backed lock and checksum, unpatched checks and clean installation. Scope ends here. Both projects remain active, and Arc04 has no assignment. Sophie owns its plan and first handoff when authorised.
