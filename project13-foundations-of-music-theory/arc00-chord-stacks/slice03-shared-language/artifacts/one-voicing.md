# Which notes follow C?

[Slice03](../slice-plan.md) · [Rust experiment](study/src/main.rs) · [Output](results.txt) · [Earlier comparison](../../slice01-shared-construction/artifacts/findings.md)

Give four players **C4, E4, G4, B4** in that order. They can play the same notes from three different instructions. Before looking at the answers, raise the first player's starting note to C♯4. Ask each player to keep the interval they were given. Anyone with an independent starting note keeps it. Who moves?

## One way to write the instructions

The numbers identify players throughout. `1=C4` gives player 1 a starting note. `1 —M3→ 2` asks player 2 to play a major third above player 1. A small m means minor and P5 means perfect fifth. The vertical bar separates independent instructions. These marks are proposed teaching shorthand. They have no parser yet.

| Reading | Instructions |
|---|---|
| A | 1=C4 —M3→ 2 —m3→ 3 —M3→ 4 |
| B | 1=C4 —P5→ 3 ǀ 2=E4 —P5→ 4 |
| C | 1=C4 —M3→ 2 ǀ 3=G4 —M3→ 4 |

Read across the players to hear the result. Read along the arrows to recover the construction. B has interleaved fifths. Concatenating the two dyads would put G before E. The existing OTH `DyadPair` assigns consecutive voice positions, so the experiment uses two independent stacks and supplies the player positions explicitly.

## Predictions checked in Rust

| Reading | Result in player order | Players who move |
|---|---|---|
| A | C♯4 E♯4 G♯4 B♯4 | 1, 2, 3, 4 |
| B | C♯4 E4 G♯4 B4 | 1, 3 |
| C | C♯4 E♯4 G4 B4 | 1, 2 |

A and C both use thirds exclusively. Even with the same four players, precise register, spelling, cardinality and interval family, those two descriptions make different predictions. The missing information is **which player takes a note from which other player**. B can be heard as C♯ minor seventh after the change. No chord vocabulary was needed to predict it.

Try the converse. If all four players moved, could we infer A? Give players 2, 3 and 4 a major third, perfect fifth and major seventh respectively above player 1. That instruction also moves everyone. A single successful prediction still leaves competing explanations. This fourth case is a suggested extension, outside the three checked cases.

## What this asks of the library

- Preserve separate occurrences and their identities. Two players can double a pitch while playing different roles. Voice order and generating order answer different questions.
- Express directed, spelled intervals with explicit endpoints. Allow multiple starting notes and several relationships to the same note. A stack is a chain. The independent dyads here form two chains. Figures can refer directly to one bass. Preserve a system’s own rules for interpreting such figures.
- Distinguish supplied instructions, observations, and proposed readings. Keep an unexplained sonority usable. Attach names, system membership claims and evidence separately. Let two readings share a realisation without replacing each other.
- State the comparison and what it forgets. Compare voices, spelling, pitch classes, construction or the response to an edit. Here the independent starts are fixed by stipulation. Other practices could choose a different edit rule.

**Design consequence.** One authority for each recipe is compatible with several recipes for one sound. Derive named stacks from the shared steps. Preserve the connections when combining them. The next design test is to replace the manual player assignments in this client with reusable musical data while keeping all three outcomes. No universal theory, unique root, compulsory system tag or closed list of families is assumed.

This experiment uses seven written letters and twelve pitch classes. It leaves other pitch domains, conflicting constraints and cyclic dependencies open. The procedural example makes no perceptual or historical claim. All general mathematics stays in [discrete-maths](../../../mathematics.md), including any future operations on relations. The client uses mt-rs for every pitch calculation.

## Replay

With source `7a8753fec6e5c88d6d17d97bd35faebd2ab672c8` and the planning worktree, run this from the source root.

```text
cargo run --locked --manifest-path .worktrees/planning/project13-foundations-of-music-theory/arc00-chord-stacks/slice03-shared-language/artifacts/study/Cargo.toml
```

The client uses the checked-out source. It tests equality of the original registered notes, checks the three predicted spellings and octaves, and repeats the opening instructions. The [locked dependencies](study/Cargo.lock) resolve music-comp-discrete-maths 0.2.0.
