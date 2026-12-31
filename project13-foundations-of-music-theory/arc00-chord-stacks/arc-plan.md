# Arc00 · Chord stacks

[Project13](../project-plan.md) · [Ledger](ledger.md) · [First slice](slice01-shared-construction/slice-plan.md)

**31 December 2026.** Duncan wants to construct chords of any cardinality with a supplied generator and use that same abstraction throughout mt-rs. Get a usable library into the research process first. The zero preserves the numbers of the eight teaching arcs. The branch is local and unversioned beyond the 0.9.0 baseline.

## Independent review

Duncan commissioned a fresh CDC at GPT-6.1 Sol High to assess all seven [ledger rows](ledger.md) against `80f6dccbbdc43b445b83660a1fa51fca8f7210b9`. A separate CC at GPT-6 Luna High checks construction coverage. Compare against the pre-Arc00 source `0b50f666`, the published 0.9.0 package and the evidence at planning revision `5f020a0e`. Keep the review independent of Arc01 changes. Record limitations, needed repairs and any remaining integration decision.

## First useful result

Give the same D minor seventh to a composer and an analyst. The composer entered three thirds. The analyst finds a legal stack of fifths on the same four pitch classes. Both must be able to recover their own spelling and order without changing the other result. Repeat with C major seventh, which has no such OTH stack, yet can be assembled from two independent fifth dyads.

## Design choices

- Express a stack by a spelled start and ordered directed steps. Retain individual moves, repetitions and compound distances. Let callers supply the sequence directly or choose each step from the previous spelling. Replay saves the selected moves. A stateful generator itself is outside the saved data.
- Derive the construction from the written displacements. Attach the system separately. Count distinct pitch classes for cardinality. Keep inversion, sounding bass, harmonic root hypotheses, voicing, roles and lineage separate from the generating start.
- Keep the named Chord interface and OTH validation rules as specialised clients. Preserve the independent dyads in a DyadPair. Inventing an interval between the two dyads as a generator would assert a false relationship.
- General mathematics belongs in [discrete-maths](../mathematics.md). Preserve the existing pitch and letter domains for this increment. Any extension to other divisions or spelling systems needs a concrete musical example and provider review.

## One voicing, several constructions

[Slice03](slice03-shared-language/slice-plan.md) adds the requirement to describe unfamiliar constructions before naming or classifying them. A stack represents a chain of directed intervals. Combinations must also preserve independent starting notes and which voices each interval connects. Use [the four-player experiment](slice03-shared-language/artifacts/one-voicing.md) to evaluate designs. The present client supplies those connections manually.

## Construction audit

[Slice02](slice02-construction-audit/slice-plan.md) traced the path from musical input to sounding notes. The [audit](slice02-construction-audit/artifacts/audit.md) reopened A00-02 when named chords still acquired their written steps after selection from a semitone table.

## Shared voice recipes and developer access

[Slice04](slice04-voice-recipes/slice-plan.md) implements Duncan’s request to use the deeper representation across all audited generators. The [route review and fourth reading](slice04-voice-recipes/artifacts/findings.md) record the separate content and construction traits, the borrowing contract, the changed parser and recognition behaviour, and the external client. Preserve the observations when a construction is unknown.

## Harmonic spaces

[Slice05](slice05-harmonic-spaces/slice-plan.md) separates the choice of members from the relation between them. Use the [two comparisons](slice05-harmonic-spaces/artifacts/findings.md) to change one choice at a time. Preserve specialist pairings, projections and voicing operations.

## Research questions after the first slice

Which constructions share the same content? Which also preserve spelled pitches, attainable basses, voice identity or held dyads? Enumerate *all* admissible traversals before interpreting a preferred traversal as unique. Define what adjacency means before generalising a space. The [formal OTH dyad graph](../../project09-dyad-space-and-remaining-maths/project-plan.md) encodes a specific pairing rule. A graph of shared tones or a graph of one-semitone motion can answer different questions on the same vertices.

Keep the [first study](slice01-shared-construction/artifacts/findings.md) reproducible. Duncan accepted the [reviewed result](closing-report.md) on 31 December 2026 for integration into `release/0.10.x`.
