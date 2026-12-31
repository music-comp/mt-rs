---
project: project13-foundations-of-music-theory
version: '1.9'
status: active
depends-on: ["music-comp-mt 0.9.0 baseline", "music-comp-discrete-maths 0.2.0 baseline", "discrete-maths Project06 for musical time"]
related: ["project12-harmony-and-coverage", "project08-discrete-maths-migration", "project11-musical-transport"]
---

# Project13 · Foundations of Music Theory

[Acceptance ledger](ledger.md) · [Teaching study](teaching-study.md) · [Mathematics and dependencies](mathematics.md) · [Arc01](arc01-one-key-two-names/arc-plan.md)

**31 December 2026 · Arc02 independently checked.** Duncan chose [Foundations first](../project12-harmony-and-coverage/decisions.md#a-teaching-sequence) and accepted [Arc00](arc00-chord-stacks/closing-report.md) and [Arc01](arc01-one-key-two-names/closing-report.md) following independent checks. The [Arc02 report](arc02-turn-an-interval-upside-down/closing-report.md) records the technical pass at `af185874`. Its acceptance and release integration remain open.

## A shared language for harmony

Start with representations and symbols that let a musician express and compare constructions across systems, including constructions for which no theory or conventional name is available. Preserve what was played, how it was built and which relationships an analyst proposes. A single sounding result may have several constructions. Carry this distinction through the library and the textbook.

In [Which notes follow C?](arc00-chord-stacks/slice03-shared-language/artifacts/one-voicing.md) three sets of instructions give the same four players exactly the same notes. One edit reveals three different predictions. Use this as a practical test of what the shared representation must remember.

The [library implementation and downstream study](arc00-chord-stacks/slice04-voice-recipes/artifacts/findings.md) add a fourth construction. It matches the chain of thirds on both observations. Retaining the instructions still distinguishes them. Use PitchContent for common evidence, ToRecipe for supplied constructions and borrowed recipes for inspection.

The [harmonic space study](arc00-chord-stacks/slice05-harmonic-spaces/artifacts/findings.md) asks which chords are next to C major. Then it keeps the permitted move fixed and compares D minor seventh in two catalogues. Teach the choice of members and the choice of connections separately.

## The note that stayed

Hold F4. Below it play B3, then C♭4. On a piano in twelve-tone equal temperament the lower key stays put. Why would a composer change the name of a note while a player keeps a finger on the same key?

Start by asking what survived the change. Let the reader predict the written intervals, turn them upside down and check the result in Rust. Later, move the whole passage to another key and change the rhythm underneath the held note. The [two-bar study](teaching-study.md) gives each operation a reason to exist. In the jazz project we can finally ask why the seventh of one chord became the third of another.

## Outcome

A musician using the public Rust library can take named notes in separate parts, distinguish writing from sound, measure and move intervals with an explicit spelling policy, work in a supplied scale and key, and place the result in musical time. They can explain each change, spot information a conversion discards and recover the original wherever the contract promises reversibility.

Each arc delivers one useful capability in the library and a reproducible lesson for a future computational music theory textbook. Retain correct 0.9.0 behaviour where it already serves the reader. A verified example and a clearer contract can be sufficient. Repair defects where they originate. Avoid parallel APIs that differ only in terminology.

**All general mathematics lives in discrete-maths.** Where the necessary operation is absent, the provider must supply and verify it first. No temporary mt-rs implementation is permitted anywhere, including tests and instructional material. The [ownership register](mathematics.md) governs every arc and handoff.

## Roadmap

**Prerequisite · [Arc00 · Chord stacks](arc00-chord-stacks/arc-plan.md).** Before the teaching sequence, supply the library that the reader can experiment with. The [first result](arc00-chord-stacks/slice01-shared-construction/artifacts/findings.md) connects a D minor seventh to a quintal spelling and the G dominant seventh to the opening B/C♭ question. Use voice recipes throughout the series, with stacks for successive intervals. Preserve the evidence for each reading, including the original parts.

The source destinations below are relative to `crates/mt/src/`. Each increment includes the relevant public interface, tests, rustdoc, a runnable study in `crates/mt/examples/` and its entry in `docs/examples.md`. Extend an existing study where it teaches the same lesson.

| Arc | What the reader can do | Home and required input |
|---|---|---|
| [01 · One key, two names](arc01-one-key-two-names/arc-plan.md) | Compare spelling, pitch class, register and MIDI. Predict which distinctions survive conversion. **First usable increment.** | `note/`, existing parsing and cyclic operations. No timetable or new chord syntax required. |
| [02 · Turn an interval upside down](arc02-turn-an-interval-upside-down/arc-plan.md) | Distinguish written inversion from chromatic complement. Measure direction and compounds with registered endpoints. Check B–F and C♭–F, then C–D♯ and C–E♭. | `interval/`, Arc01 spelling and sound. Keep chromatic inversion available. The written operation preserves spelling and distinguishes the octave from the unison. |
| 03 · Move a line | Transpose by a named interval, by semitones or by degree in a supplied collection. Inspect spelling, octave carry and any loss. Reverse valid moves. | `note/`, `interval/`, `scale/registered.rs`. Arc02 written intervals and existing `RegisteredScale`. Arc04 adds named collections. |
| 04 · Find the degrees | Build and traverse a scale, locate a degree and distinguish an exact catalogue match from containment. Explain the terminal tonic and alternatives for descending melodic minor. | `scale/`, `set_class/`, Arc03 movement. Reconcile constructible, named and identifiable scales, starting with octatonic. |
| 05 · Read a key signature | Given a tonic and mode, explain written degrees and alterations. Contrast C major with A minor and A major with A minor. Preserve an intentional chromatic spelling. | `note/key_signature.rs`, `scale/`, Arc04. Keep the supplied key distinct from its signature and from inferred tonality. |
| 06 · Count the bar | Express durations, rests, ties, dots and tuplets. Compare six eighths grouped 3+3 and 2+2+2 and locate a boundary exactly. | Proposed musical time surface. Requires the exact score and grouping results of [discrete-maths Project06](https://github.com/music-comp/discrete-maths/blob/e43a4f3cd72fd36abd2e0343357dcfadb3b6e0a1/project06-rhythm/project-plan.md) Arcs01 and 03. No pitch dependency. |
| 07 · Follow the parts | Retain attacks, held notes, rests and part identities. Change one part under a sustained note, compare a reattack and map a short degree pattern into a line. | Proposed event and pattern surface. Arcs03–06. Use provider alignment where needed. Timing projections are separate dependencies. |
| 08 · The note that stayed | Play or inspect both versions of the study, transpose them, explain what was preserved and run the same example as an external user. Record the coverage assessment and remaining questions. | Composed library and packaged example using Arcs01–07. Compare the [Project12 inventory](../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/coverage.md) with the delivered contracts. |

The declared order is the reader’s route. Mathematical prerequisites are specific to each operation. If time support is pending, the pitch studies and untimed examples remain useful. Record any delay against the affected rows. Do not silently drop time, simulate it locally or claim the combined study is complete.

## Where this leads

After Foundations, the agreed sequence is **chord representation and recognition → functional harmony → jazz reharmonisation → four-part writing → transformations across chord families → key evidence and modulation**. Keep the original parts and spelling available to each successor. Here the notes, key and events are given. Determining a root, inferring harmonic spans, ranking a substitution, evaluating SATB rules or detecting a modulation belongs to later work.

Use the [Tonal 6.20.2 inventory](../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal-functions.md) at each arc intake and [compare outcomes](../project12-harmony-and-coverage/arc01-compare-release-paths/slice01-assess-0.9.0/artifacts/tonal.md#how-to-keep-score) at review. Record catalogue, behaviour and remaining gaps separately. Retain cross-project cases when handing off to a successor. ABC, general chart navigation, external file adapters, playback and an entire textbook production system are outside this first proposal. [Project01](../project01-music-theory-foundations/project-plan.md) remains the historical account of the original library.

## Delivery and acceptance

- Start from [0.9.0](https://github.com/music-comp/mt-rs/tree/f52038140b11a9008de622356bb6ddf3116bdc36). Recheck branch, instructions, provider and package state when opening each arc. Duncan selected `release/0.10.x`. The local worktree `.worktrees/release-0.10.x` started at `main` (`f5203814`) and fast-forwarded first to `feature/chord-stacks` (`80f6dccb`, including the `0b50f666` guide fixes) and then to `feature/one-key-two-names` (`a1f49957`). The package version remains 0.9.0.
- Duncan owns priorities, changes to scope and acceptance. Sofie maintains planning and coordination. As in Arc00 and Arc01, Duncan selected GPT-6.1 Sol High for CDC and GPT-6 Luna High for CC. CDC prepares Arc02 and independently reviews CC’s work. CC implements in an isolated copy. Root integrates on `feature/written-intervals` from `a1f49957` and owns local commits. Arc02 acceptance and integration into the release branch, publication and pushes remain separate decisions.
- Detail subsequent arcs when their inputs are known. Use sibling plans and ledgers, preserve slice prompts and iterations, put durable evidence under the owning slice’s `artifacts/`, and record independent checks in `cdc-verification.md`. Reconcile findings up the ledgers and date amendments. Independent project review and Duncan’s decision precede closure.
- Done means the [ledger](ledger.md) passes on one integrated revision, including relevant feature combinations, compatibility checks, packaged examples, external replay and the mathematics boundary. A release or a completed textbook is a separate milestone.

## Version History

- **1.0 · 31 December 2026** · Opened planning from Duncan’s programme decision, with the textbook study and mandatory discrete-maths ownership.
- **1.1 · 31 December 2026** · Start the published Tonal comparison during each arc and reconcile it at Arc08.
- **1.2 · 31 December 2026** · Put the shared chord construction prerequisite first, preserving the lesson numbers.
- **1.3–1.4 · 31 December 2026** · Added the shared language study and developer access through voice recipes.
- **1.5 · 31 December 2026** · Added harmonic spaces and a diatonic common-practice study to Arc00.
- **1.6 · 31 December 2026** · Opened Arc01 and commissioned independent Arc00 review.
- **1.7 · 31 December 2026** · Recorded the Arc00 review, both Arc01 increments, the package replay and the double-flat input caveat for Arc03.
- **1.8 · 31 December 2026** · Recorded Duncan’s acceptance of Arc00 and Arc01, both fast-forwards into the new release worktree and the Arc02 commission.
- **1.9 · 31 December 2026** · Recorded registered interval measurement, written inversion and recipe replay after independent review.
