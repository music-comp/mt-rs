# Does every generated chord start as a stack?

[Slice02](../slice-plan.md) · [Ledger](../ledger.md) · [Probe](probe/src/main.rs) · [Output](results.txt) · [Earlier study](../../slice01-shared-construction/artifacts/findings.md)

**31 December 2026 · No.** At `7a8753fec6e5c88d6d17d97bd35faebd2ab672c8` the library can *describe* a named chord as a stack and uses it to render the tones. The name still selects a separate semitone recipe first. The successful compatibility checks in Slice01 measured output, leaving the direction of dependency untested.

A useful completion test is whether changing one written step in **one** recipe definition reaches every applicable projection, constructor, setter and validator. A fixed array of shared steps can serve a small, copyable OTH type. Allocating a public `Stack` at every call site would prove little. System-specific rules still decide which recipes are admissible.

## Route inventory

Scanned the tracked Rust source trees of both workspace members (90 files) for construction, assignments, interval tables, spelling, traversal, placement, serialisation and consumers. Followed the production paths below. Paths are relative to `crates/mt/src` unless qualified. The [project plan](../../../project-plan.md), [Arc00](../../arc-plan.md), repository terminology, README and public contracts define scope. Tests and examples supply evidence, not additional production constructors. This is a construction audit, excluding generated output, benchmarks, non-workspace tools, exhaustive parser fuzzing and general code quality. No source edits.

| Entry or effect | Where the notes or recipe come from | Disposition |
|---|---|---|
| Direct unrestricted and fixed-size stacks | `chord/stack.rs:191–350` chooses or records steps, counts distinct classes when required, projects, spells and places. Serde validates at 373–386. | Shared. Preserve arbitrary signed moves and revisits. |
| Named chords | `chord/mod.rs:39–46,83–141,259–313,390–449` stores intervals, adds staff distances in `stack()`, rotates after projection and places sounding notes through the shared helper. Default, mutation and wire validation use the old table. | Partial. CH-01, CH-02. |
| Named inputs and transformations | `chord/mod.rs:151–257,335–387` routes ordered input and identification through `from_interval`, symbolic input through `with_inversion`. `neo_riemannian/mod.rs:38–86` chooses the transformed root and quality and calls `Chord::new`. | Inherit named construction. No extra builder needed for P, L or R. |
| Harmony | `harmony/diatonic.rs:33–112` selects degrees, classifies, then rebuilds. `harmony/pivot.rs:25–44`, `analysis/roman.rs:25–52` and `analysis/secondary.rs:35–61` consume results. Common tones and compatibility query existing content. | Partial. CH-04. |
| Explicit fourths or fifths | `quintal/stack.rs:20–33,151–184,240–278` checks OTH steps and uses `Stack::walk_classes`. `quartal/constructors.rs:35–56`, pure fourths, `quintal/orbit.rs:166–170` and `oth/mod.rs:269–315` feed that path. | Shared step evaluation. Family and four-class checks belong to OTH. |
| Symbols and dyads | `oth/mod.rs:97–130,162–165`, `oth/identify.rs:113–150,179–190`, `oth/dyad.rs:18–58,84–111`. Symbols store ordered classes and root/bass. Dyad parsing and inference store root, family and size. Both export recipes and share rendering. | Partial. CH-05. Preserve the difference between inferred and supplied intervals. |
| Registered OTH construction | `quintal/constructors.rs:8–49,79–85`, `quartal/constructors.rs:83–99,158–170`, `oth/mod.rs:212–237`, `oth/voicing_space.rs:173–192,426–438,470–475`. `harmonize/candidates.rs:68–96` consumes the root builders. Both verification modules also use the representative builder. | Separate initial placement. CH-05. |
| Selection from observations | `quintal/types.rs:46–155,197–306`, `quintal/stack.rs:109–138,208–216,281–328`, `quintal/base_space.rs:12–19`, `oth/chord_action.rs:119–156`. Validate supplied order, reverse, transform or search a set for a possible traversal. | Keep distinct. A chosen witness cannot certify original intent. Mode gaps describe cyclic pitch order (`quintal/modes.rs:120–163`). |
| Composite, figured and physical input | `oth/dyad.rs:138–188`, `oth/dyad_space.rs:58–83,174–179`, `oth/reading_frames.rs:44–57`, `figured_bass/mod.rs:93–139`, `scale/registered.rs:177–190`, `quintal/fiber.rs:143–215`, `quartal/voicing.rs:43–110`. | Keep independent dyads, common-bass intervals, raw voices, transport and inversion semantics. Do not invent intervening steps. Dyad sequences, graph paths and voice-leading comparisons consume those objects. |
| CLI and jazz text | `crates/mt-cli/src/cli.rs:35–58,292–311,362–389` and `cli/identify.rs:110–164` delegate. `oth/jazz.rs:23–87` names existing content. | No separate pitch generator. CH-03. |

## Findings

One Rust report, three high and two medium findings. High refers to observable loss or misleading musical output. Medium denotes concrete split ownership or inconsistent data with bounded evidence of correct generated output. No release blocker inferred from this audit. Each finding includes a check for the proposed remedy.

### CH-01 · High · The named catalogue has two directions that disagree

At `chord/mod.rs:108–117,181–211,259–313` three decisions are split between written distances, forward semitone patterns and reverse recognition. On C, eight qualities times six numbers produce **35 distinct semitone sequences** across 48 requests, including aliases and fallbacks. Only **24** return the same recipe through both `from_interval` and ordered pitch text. Equality here permits different names for one recipe. All 48 survive `set_kind` and ordinary Chord serde round trips.

The missing eleven are the minor ninth, the shared diminished and half-diminished major seventh recipe, and the ninth, eleventh and thirteenth in each of augmented, diminished and half-diminished qualities. The CLI plays C–E♭–G–B♭–D. Ordered input rejects that exact minor ninth on this branch and on published 0.9.0. A narrower recognition vocabulary could be deliberate. The discrepancy still matters for library-generated examples.

A second consequence is visible in `chord/mod.rs:305–310` and `analysis/roman.rs:42–51`. Suspended fourth with Ninth keeps the request, plays C–F–G and reports I9 in C major. The legacy fallback is explicit. Preserve compatibility deliberately and distinguish requested extensions from realised intervals.

**Check** one written recipe catalogue with aliases, reverse lookup and explicit fallback policy. Derive legacy intervals, mutation and wire validation from it. Require every generated recipe to read back or have an explicit exception. Compare exact spelling, legacy fallback, inversion, error precedence and wire data with Slice01. Adding eleven reverse match arms alone leaves two tables to maintain.

### CH-02 · High · Unordered recognition loses extensions

`chord/mod.rs:217–256` feeds sorted distances within one octave from the provider’s `finite::rooted_steps` into the ordered matcher. A ninth can now precede the third. **16 of 35** recipes recover the original root and stack on the exact generated pitches. Eight recipes accepted in order disappear here, all extensions. C–E–G–B–D parses successfully in order yet `identify` returns no candidates. The count measures original-recipe recovery, not whether any plausible alias exists.

**Check** compare candidate recipes projected into the same rooted pitch-class representation as the observation. Keep bass, multiplicities and ambiguous roots explicit. Use the existing provider and preserve the old ordering contract where applicable. Test inversions, aliases and doublings. The reference in `crates/mt/tests/identification_harmony.rs:8–51` reuses the same matcher and tests small inputs, so agreement alone cannot settle this.

### CH-03 · High · Jazz output can silently turn into a different chord

`oth/jazz.rs:23–49` emits `D7sus4/C` for `C<5>`. Passing that text to the CLI chord command yields D–F♯–A in root position. The original contains C, G, D and A. The fallback in `chord/mod.rs:315–386` and word-based grammar in `chord/quality.rs:6–34` and `chord/number.rs:6–17` permit this. Jazz output is a display contract, with no promise that the permissive parser can reverse it.

**Check** separately define a strict symbol input path or report unsupported text. For supported labels compare pitch content and sounding bass. A jazz name need not recover generating order. Keep the CLI’s hand-maintained list of 22 descriptions separate from any count of constructible recipes. Parser expansion is independent of the foundation migration.

### CH-04 · Medium · Diatonic generation classifies before rebuilding

`harmony/diatonic.rs:44–112` chooses alternate degrees, assigns a quality with major defaults and reconstructs tones by name. All **1,176** results across 12 canonical tonic spellings, seven church modes, seven degrees and two chord sizes agree in registered sound with `RegisteredScale::shift`. This comparison shares the scale vocabulary and says nothing about alternate spellings. No wrong generated pitch was demonstrated here. The fallback would obscure an unrecognised pattern if the domain grew. The editable report at lines 6–18 also accepts contradictory serde metadata, demonstrated by a minor outer quality around a major chord.

**Check** retain the scale-selected thirds as the construction, use catalogue lookup to name the result and make unsupported cases explicit. Use provider scale shifts for degree wrapping. Verify the same matrix plus extreme keys and decide whether the report is passive or validated. A generated chord should not need a second reconstruction to tell us what sounded.

### CH-05 · Medium · OTH shares steps but still has separate construction paths

The typed routes in the inventory share walking and rendering. Dyad parsing writes fields directly while explicit conversion checks the common steps. Two registered builders independently consume raw gaps through provider integration (`quintal/constructors.rs:8–14`, `oth/voicing_space.rs:470–475`). The provider already owns the maths. **456** comparisons agree at octave 3 across the 228 selected quintal roots and their paired quartal duals, symbol voicing, stack notes and registered origins. This excludes alternate traversals, inversions and range extremes.

**Check** route explicit dyad syntax and both registered builders through common directed steps and one registered projection. Keep signed octaves, MIDI bounds, fixed arrays, family legality, inversion cycles and distinct error contracts. Preserve these two controls from the client.

- C–E supplied to the OTH pitch reader admits C–F♭ as a diminished fourth. An explicit third correctly fails strict OTH conversion.
- Three four-semitone fourths above MIDI 60 yield 60, 64, 68, 72. Four voices have three pitch classes. Voiced input permits this and the distinct-class constructor rejects it. Requiring `Stack::tetrad` for every four-voice output would break valid music.

## Proposed sequence

1. Make the written recipe authoritative for named construction, defaults, kind changes and serde. Derive the legacy view and its aliases. Review CH-01 compatibility decisions.
2. Feed scale-generated thirds and OTH generator inputs through the common steps. Retain the original construction alongside each specialist projection where needed. Check CH-04 and CH-05, including range failures and alternate stacks.
3. Reuse the catalogue in both recognition directions, keeping ordered and unordered evidence distinct. Address CH-02 and track CH-03 separately with the parser work. Do not count an unrelated grammar expansion as a prerequisite for shared construction.

All general operations remain in [discrete-maths](../../../mathematics.md). The probe consumes existing APIs backed by 0.2.0. If any general operation is missing, implement and verify it upstream first. No temporary local implementation. This sequence is proposed, with no implementation or release decision.

## Replay

From the source checkout with this planning worktree, run the following. The probe compares the local path dependency with the published crate only for the specific minor ninth rejection. Its output records observations, including discrepancies. A successful exit alone does not mean all routes agree.

```text
cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice02-construction-audit/artifacts/probe/Cargo.toml
cargo test --locked --offline -p music-comp-mt --all-features --test chord_stacks --test identification_harmony --test ordered_stack_identity --test voicing_space
cargo run -q --offline --locked -p music-comp-mt-cli -- chord C Minor Ninth
cargo run -q --offline --locked -p music-comp-mt-cli -- oth name 'C<5>'
cargo run -q --offline --locked -p music-comp-mt-cli -- chord 'D7sus4/C'
cargo run -q --offline --locked -p music-comp-mt-cli -- chord C Suspended4 Ninth
```

Author ran these with cached dependencies and a separate target directory for the probe. All 18 selected tests passed. The probe passed formatting and Clippy with warnings denied. See [observations](results.txt) and [locked client](probe/Cargo.toml). No independent acceptance.
