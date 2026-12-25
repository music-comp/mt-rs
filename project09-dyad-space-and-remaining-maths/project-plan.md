---
project: project09-dyad-space-and-remaining-maths
version: '1.8'
status: active
depends-on: ["project08-discrete-maths-migration at Arc07 source baseline"]
blocks: []
related: ["music-comp/discrete-maths/project02-remaining-maths", "discrete-maths Project03 (tentative)"]
---

# Project09 · Make DyadSpace a first-class OTH representation

[Project ledger](ledger.md) · [Arc01](arc01-dyad-compatibility/arc-plan.md) · [Arc02](arc02-held-dyad-paths/arc-plan.md) · [Arc03](arc03-dyadic-reading-frames/arc-plan.md) · [Arc04](arc04-finite-actions/arc-plan.md) · [Arc05](arc05-traversals-and-register/arc-plan.md) · [Design](https://github.com/music-comp/discrete-maths/blob/cb67fe8fc57803264ae0d397b6a5ede022ad9792/project02-remaining-maths/artifacts/dyad-space.md) · [Inventory](https://github.com/music-comp/discrete-maths/blob/cb67fe8fc57803264ae0d397b6a5ede022ad9792/project02-remaining-maths/artifacts/remaining-maths.md) · [Musical evidence](https://github.com/music-comp/discrete-maths/blob/cb67fe8fc57803264ae0d397b6a5ede022ad9792/project02-remaining-maths/artifacts/dyadic-reading-frames.md)

Duncan's woodwind sextet asks a useful question. How can C–G and E–B belong together when their union lies outside the OTH catalogue? Seven dyads connect them. Only D–A completes two pure fifth stacks. Make that answer available directly and use it to keep the mathematics and the musical interpretation independently testable.

## Outcome and boundaries

Give composers direct access to compatibility, movement with a fixed dyad and temporal readings. Keep stack generation, the four-note harmonic unit and independent dyads equally accessible. Adopt the general mathematics from discrete-maths throughout mt-rs. Extract **every remaining reusable mathematical operation**, including inherited work. For each original and current source area record the operation, provenance, caller, destination, test and disposition. Preserve credit, licence and recoverable history for transferred code. A direct standard-library call counts as reuse. A musical exception needs a specific rule and a test. No second home-grown graph engine. Prefer petgraph calls and compositions, documenting any missing operation and minimal glue.

Read [the previous backlog](../project08-discrete-maths-migration/backlog.md) alongside this inventory. The Arc07 results supply working code. Previous project acceptance, historical deleted MIDI timing scope (DM-05 and MT-05) and registry delivery remain with their owners. Reconcile active rhythm calculations here. Surface any historical scope decision to Duncan before reviving retired behaviour. New general theories of fibres, gauge, holonomy, broader group actions and tutorials remain tentative Project03. Preserve existing inversion and transport demonstrations. Keep listening hypotheses distinct from computed facts.

## Shared delivery order

Each row describes a usable pair. This project owns the mt-rs column. The sibling plan is in ~/lab/music-comp/discrete-maths/.worktrees/planning/project02-remaining-maths/project-plan.md. Coordinate by arc number, adopt each reviewed provider revision promptly and test both ends before advancing. The numbers indicate delivery order, not artificial dependencies.

| Arc | discrete-maths release/0.1.x | mt-rs release/0.8.x | Inputs |
|---|---|---|---|
| 01 · Compatibility and common neighbours | Graph::common_neighbors on the existing petgraph CSR, with deterministic order and a documented public example. | Public oth::PcDyad and DyadSpace with enumeration, neighbours, chord and common_neighbours. Move Dyad::parents and DyadPair::lineages onto one labelled graph. Document the sextet query. | Arc07 release snapshots and the catalogue. First usable increment. |
| 02 · A held pair and the moving voices | Induced subgraphs with stable parent indices, constrained shortest paths and individual separating vertices. Compose petgraph traversal, filtering and connectivity operations. Reuse existing paths. Derive line-graph incidence where needed. | DyadSpace::holding, all shortest partner routes and separators_between. Reconstruct the one-semitone relation without losing endpoint or pitch-class identity. Show C–G held in a playable example. | 01 and existing BaseSpace. Preserve unreachable vs invalid vs identical endpoints. |
| 03 · Reading frames and harmony across time | Indexed, strided grouping and finite windows, explicit boundary handling and cyclic orbits. Reuse standard iterators where sufficient. | DyadSequence, implied_chords, reading_frames and analysis by selected events, including stride two. Preserve unsuccessful comparisons, repeats, indices, leftovers, all possible parents and evidence for missing connectors. Separate simultaneous evidence from inferred groupings. | 01 and supplied order. No dependency on held-pair paths. Musical duration and instrument evidence must be supplied. |
| 04 · Finite actions and transformations | Centred residues with explicit even ties, finite orbit partition and invariant checks, partial transformation chains. Reuse cyclic and finite primitives. | Adopt in accidental selection, T/I classification, orbit size and degree checks, Neo-Riemannian chains and other finite catalogues. Keep 14 names, spelling, domain restrictions and quality rules musical. | Existing cyclic and finite modules. Preserve current signed range, order, failed step and error precedence. |
| 05 · Constrained traversals and register | Directed admissible paths visiting each vertex once, coordinate projection, bounded uniform translations, repeated lifts and representatives. Use petgraph for supported graph operations. | Replace general permutation search, projection and register calculations in stack selection, fibre inversion and harmonisation. Preserve lexical first legal stack, voice order, MIDI bounds, duality and voicing. | Existing traversal, cyclic operations and the adopted finite primitives where needed. No general transport theory required. |
| 06 · Constrained choice and remaining callers | Finite candidate indexing and filtering with multiplicity and stable order. Deliver remaining reusable kernels found across current and inherited sources. Use existing provider or standard primitives before adding wrappers. | Migrate candidate generation, harmony, set, interval, rhythmic and remaining callers as applicable. Remove redundant implementations, document every retained rule, complete public examples and exercise the combined library and CLI. | Existing optimisation and preceding public contracts. Reconcile original and final inventories together. Route newly found operations to the earliest relevant arc. |

[Arc01 closed locally](arc01-dyad-compatibility/closing-report.md) after independent composition review. Preserve the distinction between lexical graph order and ranked musical answers. For the next handoff verify complete delivery of the required sections before CC edits. [Arc02 closed locally](arc02-held-dyad-paths/closing-report.md) with both a genuine separator and a longer bypass. A formal route does not establish a sustained performance. [Arc03 closed locally](arc03-dyadic-reading-frames/closing-report.md) with finite and cyclic grouping, selected event comparisons and two timbre assignments. The exercise leaves perception open. [Arc04 closed locally](arc04-finite-actions/closing-report.md) with checked degree invariants, explicit half-turns and partial transformations. The I₉ study separates pitch-set symmetry from the played order. Arc06 awaits detailed planning and separate authority. Arc03 compares selected attacks in supplied order. Explicit tick spans and part labels preserve evidence for overlap and grouping. Rests do not invent events or erase earlier ones. A sequence of pitch classes alone cannot establish what was sustained or heard. Use [the exercise](https://github.com/music-comp/discrete-maths/blob/cb67fe8fc57803264ae0d397b6a5ede022ad9792/project02-remaining-maths/artifacts/how-long.md) to test candidate groupings.

## Delivery and acceptance

An increment includes tests, public documentation, integration and review on its destination release line. Document the public maths with runnable README examples as each feature lands. Pin the exact provider in the adopter action and development guides when it changes. Use private Cargo state and the [scoped patch](https://github.com/music-comp/mt-rs/blob/e0481968d9b093d381e169a0305c89e002a05259/docs/discrete-maths-development.md) while the provider is unpublished. Keep dependencies one way, Rust 1.91 and stable, existing editions, locks and feature behaviour. Verify packages in isolation, including extracted consumers. Track unpatched registry behaviour separately. No automatic version change or publication.

At project close, reconcile all ledger rows and child findings with a fresh combined demonstration against both final revisions. Check documentation, CLI parity, package provenance, the original musical fixtures and coverage. Explicitly compare scope delivered with the original scope. Failures reopen the responsible work. Independent review and Duncan's explicit project acceptance remain required.

## Authority and worktrees

After Arc04 and publication of its four branches, Duncan selected paired Arc05 only, local Autonomous Mode with expedited handoffs, 25 December 2026. OpenAI Codex, current coordinating chat as programme and arc lead, GPT-6.1 Sol High as CDC for slice design feedback, independent review and retrospectives, GPT-6 Luna High as CC for implementation and self-checks. No substitutions. Root owns the canonical worktrees, indexes, commits, first handoffs and integration. CC works on isolated candidates. Sol reviews actual candidate bytes and independently reproduces results. Keep cdc-verification.md and cdc-retrospective.md separate at slice and arc. Root assembles the close, retaining independent composition review. Escalate consequential design or scope changes and the five-iteration limit. Preserve issued prompts and dated amendments. No later arc, new remote push, cross-branch merge, tag, registry or external messaging authority.

Plans live in mt-rs/.worktrees/planning/project09-dyad-space-and-remaining-maths on planning. Durable slice evidence goes in the slice's artifacts/ directory. The earlier Project02 research collection remains at project level by Duncan's direction. The initial provider is 2f32bf25ec4bca03190626ffd6351d9b56ad703f and adopter e0481968d9b093d381e169a0305c89e002a05259. Keep unrelated mt-rs Project07 untracked outputs intact.

## Version History

- 2026-12-25 · v1.0 · Initial paired roadmap following the dyad findings and Duncan's choice to extract all reusable mathematics and adopt DyadSpace.
- 2026-12-25 · v1.1 · Arc01 established the paired compatibility API and preserved prior outputs. Record local acceptance and the preflight correction. The six-arc scope is unchanged.
- 2026-12-25 · v1.2 · Open local Arc02 after baseline CI. Test motion while one formal pair remains fixed.
- 2026-12-25 · v1.3 · Close local Arc02 after independent composition. Retain temporal inference for Arc03.
- 2026-12-25 · v1.4 · Open local Arc03 after published baseline CI. Separate generated positions from observed attacks.
- 2026-12-25 · v1.5 · Close local Arc03 after independent review. Retain general actions for Arc04.
- 2026-12-25 · v1.6 · Open local Arc04 after matched CI. Check orbit statistics against the actual graph and keep ordered transformations distinct.
- 2026-12-25 · v1.7 · Close local Arc04 after independent review. Keep geometry and constrained choice for Arcs 05 and 06.
- 2026-12-25 · v1.8 · Open local Arc05 after matched CI. Preserve directed path order, exact lift bounds and voice identity.
