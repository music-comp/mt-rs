# Project11 · Musical transport

29 December 2026 · [Plan](project-plan.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md) · [Reproduce the evidence](artifacts/acceptance/README.md)

**Accepted and closed on 29 December 2026.** Duncan formally accepted all six arcs and all 18 project criteria on the merged local candidate. Release management remains on hold.

## The question a composer can now ask

Can we get from C3 G3 D4 A4 to D3 A3 G4 C5 while moving just one player by one semitone at a time? The answer depends on what we ask the music to preserve.

| Goal | Shortest route from the opening |
|---|---:|
| Return to the same pitch-class set | 0 |
| Advance one rank in the chosen quintal family | 12 |
| Sound the exact scalar successor D3 A3 G4 C5 | 12 |
| Match the rank of the octave transposition, ignoring register | 0 |
| Raise all four sounding voices exactly one octave | 48 |

The scalar successor needs 2 + 2 + 5 + 3 semitones of motion. A route attaining that bound is shortest. The [independent public client](artifacts/acceptance/journey.rs) found one from the two dyads without reading a route. It checked every physical move, used the discovered circuit to predict the finite return, and passed that prediction into a second search. Playing the circuit four times brings the bass through **C–D–G–A–C** and every player up twelve semitones.

[The Borrowed Step](arc06-ask-for-the-bass/artifacts/README.md) asks the ear a related question. Can a single simultaneous change in the middle of a retraced path bring the players to the same destination as going right around the circuit? The second and third phrases have exactly the same final four pitches. The score and MIDI establish that equality. How those arrivals feel is a listening question.

## Six arcs on one pair

| Child decision | Reproduced result |
|---|---|
| [01 · Hear a symmetry](arc01-hear-a-symmetry/closing-report.md) | Of seven links between C–G and E–B, D–A alone yields two pure fifth stacks. I₉ reverses C⟨5⟩. All 51,984 ordered catalogue pairs and both pitch and slot actions checked. |
| [02 · Move by degrees](arc02-move-by-degrees/closing-report.md) | All 4,095 nonempty collections tested. Anchored moves preserve voice order and distinguish the scalar step from chromatic motion. |
| [03 · Choose the players](arc03-choose-the-players/closing-report.md) | 456 fibres, 1,824 states, 7,296 relative moves. The 13 differences between an independently rooted quartal choice and the selected dual are preserved. |
| [04 · Take two routes](arc04-take-two-routes/closing-report.md) | 9,600 directed representative cases per rule. Destination comparison carries B to F. Changed representatives account for the historical difference in raw carry counts. |
| [05 · Come home differently](arc05-come-home-differently/closing-report.md) | 373 fundamental walks on each of two trees. Common-tone holonomy acts as a simultaneous cyclic shift of order four. Fixed-index holonomy is trivial. |
| [06 · Ask for the bass](arc06-ask-for-the-bass/closing-report.md) | The minimum lengths above, alternatives and error cases agree. All 49 reference stops and the new 40-stop performance replay exactly. |

The [assignments](artifacts/acceptance/assignment.md) distinguish the independent client, the archived oracle replay, the fresh matrix and the package and performance checks. All 30 arc and 51 slice rows reconcile. No outstanding source finding, provider change or further implementation arc was identified. The initial replay omitted an Arc04 argument and a reviewer supplied register bounds to a finite query. Corrected runs and the retained rejection case are described in the verification records.

## Integration and handoff

The clean `release/0.9.x` fast-forwarded locally from `99dfc2d3` to `67ef6005`, the exact UAT tree. Eight previous Project10 commits through `6f99e5e0` came with that history. Only the pinned UAT commit was merged. Neither the harmonics worktree nor main changed. The [tested provider](artifacts/acceptance/README.md#package-identity) is the current local and GitHub `release/0.2.x` commit `7d250769`. No newer harmonics work is needed for this decision.

The branch name identifies the integration line. The two mt manifests still read 0.8.0. Local testing uses the unpublished provider through an external Cargo override. No hosted consumer CI or registry verification is claimed.

Retain these checks for a separately authorised release transition.

- The current CI push filter omits `release/0.9.x`. Review that trigger and provider availability together. The old harmonics-specific override targets another revision.
- After registry availability, verify the 0.2.0 checksum, lockfile and inverse tree from a clean checkout without overrides. Rerun the stock coverage job with the 90% threshold and exercise hosted platforms.
- At version selection revisit the [tag-specific README example link](arc01-hear-a-symmetry/closing-report.md#release-checks-to-retain) and check the example from the crate page. Preserve provider, consumer library and CLI order.

## Decision

After reviewing the [independent verification](cdc-verification.md) and technical recommendation recorded at planning commit `d36cb533`, Duncan formally accepted Project11 on 29 December 2026. This completes MT11-18 for mt-rs `67ef6005` and discrete-maths `7d250769`. All 18 project criteria, 30 arc criteria and 51 slice criteria are complete. The verification and retrospective preserve the review as it stood before Duncan’s decision.

Duncan authorised pushing the mt-rs `planning` branch to GitHub. Release management remains on hold.
