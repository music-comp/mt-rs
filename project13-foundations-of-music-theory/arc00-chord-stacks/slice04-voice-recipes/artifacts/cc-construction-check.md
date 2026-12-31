# CC evidence check · Arc00

Isolated clone `cc00` at `80f6dccbbdc43b445b83660a1fa51fca8f7210b9` and planning at `5f020a0e2ef3ba149acda7f66870cd828bb7fcd9`. Read both AGENTS.md files, Slice02 audit and Slice04 findings. No source changes.

## Findings

* Named chords now take their written steps from `crates/mt/src/chord/named.rs:16–52`. `chord/mod.rs:99–118,139–190` routes mutation, construction and scale naming through the recipe. `:236–267` uses the same vocabulary for ordered and rooted recognition. `:432–441` deliberately rotates and places the legacy rendering separately. Wire restoration checks the derived interval cache at `:451–481`.
* `harmony/diatonic.rs:47–73` retains the scale-selected thirds and names them after construction. `figured_bass/mod.rs:134–147,163–274` resolves figures into voices from the common bass and renders those recipes. Shorthand and key defaults remain figure-specific (`:278–355`).
* `oth/dyad.rs:41–74,109–132,191–204` retains directed steps and independent pair starts. `oth/mod.rs:132–141` exports the symbol's stack recipe. `quintal/stack.rs:171–182`, `quintal/constructors.rs:29–34` and `oth/voicing_space.rs:478–481` use shared fixed-slot evaluation. Signed physical placement remains with the provider. Distinct-class validation is separate from four-player evaluation.
* `chord/recipe.rs:104–120,195–221,258–284` validates references and evaluates player order. `chord/traits.rs:30–40,82,112–245,251–295` distinguishes content from supplied construction. Content-only observations do not invent a traversal. Named and diatonic types borrow the stored recipe (`:91–111`). No additional general mathematics implementation found in these routes. The provider is 0.2.0.

## CC checks

`cargo test --locked --offline -p music-comp-mt --all-features --test chord_traits --test voice_recipes --test chord_stacks --test identification_harmony --test ordered_stack_identity --test voicing_space` passed all 28 tests.

`cargo run --offline --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice02-construction-audit/artifacts/probe/Cargo.toml` completed. Reported 35/35 distinct named recipes recovered both ways, 1,176 diatonic results, and 456 selected OTH voicings. Minor ninth and major ninth recover. Suspended fourth with a ninth request labels its realised triad I. Four semitone-four voices retain three classes and reject a distinct-class projection.

No new construction bypass found in the inspected routes. The Slice02 probe rerun now shows `D7sus4/C` parsed as D suspended fourth seventh, inversion 3. Separately, `cargo run -q --offline --locked -p music-comp-mt-cli -- chord 'D7sus4/C'` printed C, D, G, A. The original Slice02 audit had observed D–F♯–A in root position. The compact dispatch at `chord/mod.rs:369–380` and strict parser at `:298–332` explain the changed result. The probe is not independent proof of all jazz inputs, all register extremes, or acceptance of the Arc. CDC review remains open.
