# Root preparation for the later normal-order repair

2026-12-09. Provisional engineering recommendation for A13 / planned delivery 08; **not an issued assignment, accepted policy or source repair**. Current Slice04 and the three planned core deliveries retain their boundaries. All production observations below use the exact preserved immutable `89a727e` set-class modules; no changing source checkout or shared target was used.

## Resolve a complete convention before implementation

The decisive RUST-016 example is unambiguous under both common packing approaches: `[1,4,8,9]` must rotate to `[8,9,1,4]`. Larger collections can expose genuine differences between conventions. Do not infer a universally unique prime convention from that one witness.

Root recommends **minimal outer span, then left-to-right zero-based lexicographic packing**, preserving the current prime-form contract and Forte lookup behavior. For each possible starting PC `s`, independently form sorted offsets `d = sort((pc-s) mod 12)` and the cyclic PC sequence `s+d mod 12`. Minimize `(d.last(), d, s)`. The last `s` tie applies only when the complete interval pattern is identical, as in a transpositionally symmetric set. Return actual PCs in cyclic ascending order, not the zeroed offsets. Empty input stays empty.

This is a proposed deliberate compatibility choice, not an instruction to expose a second normal-form API or silently change prime-form conventions. It is commonly described as Forte-style left-to-right packing; source documentation should state the actual comparison rather than rely on that name alone. The existing public `prime_form` definition already selects lexicographically smallest zero-based normals across T/I. A right-to-left normal comparator combined with the old left-to-right prime comparator would need separate justification; do not introduce an undocumented hybrid.

Primary reference support:

- Barbara Murphy, University of Tennessee, *Non-Serial Atonality*, page 2, normal-order steps 2–3: select the largest circular gap and resolve equal candidates by comparing their bottom intervals successively. This supports the proposed left-to-right rule. [Course handout](https://music.utk.edu/wp-content/uploads/2023/05/NonserialAtonality.pdf), retrieved 2026-12-09.
- *Open Music Theory*, final paragraph of *Normal Order*, compares the first-to-penultimate span. That supports the four-note diagnosis, but does not make every deeper left/right convention identical. [Normal Order](https://openmusictheory.github.io/normalOrder.html), retrieved 2026-12-09.
- Xenharmlib's maintainer documentation explicitly recognizes both Forte and Rahn normal/prime variants. Use it to recognize the choice, not as a copied implementation. [Posttonal Basics](https://xenharmlib.readthedocs.io/en/latest/posttonal.html#normal-form), retrieved 2026-12-09.

No external implementation code was copied. Existing historical planning defines most-compact normal rotation and a lexicographic prime operation; see reconstructed Project04, Arc04, Slice02. Its promises of larger Forte tables are historical plans, not evidence that such tables ship.

## Actual complete finite-domain preparation

`all-sets.rs` calls the unchanged preserved production module for every mask `0..4096`, recording normal order, prime form, interval vector and the existing optional Forte label. Both actual debug and optimized runs exit successfully and have byte-identical complete output. `all-sets-observation.json` records sources, commands, tool version, hashes and limits; compiled binaries stay outside planning.

`derive_expectations.py` independently constructs the proposed mathematical expectations from each mask. It enumerates possible starts via modular offsets rather than importing or invoking production normal/prime code. It computes prime expectations over the complete T/I group and interval vectors from unordered pairs. Production output is used only as the observed side of the comparison.

The full 4,096-set comparison finds **639 normal-order differences, zero prime-form differences and zero interval-vector differences**. There are 224 distinct T/I prime outputs over cardinalities 0 through 12; counts are `[1,1,6,12,29,38,50,38,29,12,6,1,1]`. These are derived finite-domain facts, not a claim of a complete shipped Forte table. The current lookup has 12 trichord and 29 tetrachord entries; other cardinalities retain `None`.

The independent projection is `proposed-4096-oracle.json`, 376,425 bytes, SHA256 `e299d9ee2725337bcc557ebed19c9745a7e2d9109a5608f99186c71df3eac26b`. It includes every mask's proposed normal/prime/vector expectation, including empty, singleton, periodic and full chromatic sets. This is planning evidence; whether/how to project a portable product fixture is for the later reviewed packet. Do not add this planning path as a product include or runtime dependency.

Useful literals: `[0,5,7]` rotates to `[5,7,0]`; the four-note witness rotates to `[8,9,1,4]`. The proposed rule gives `[5,6,8,0,1]` for `[0,1,5,6,8]` and prime `[0,1,3,7,8]`, making its deeper convention observable. No claim is made that another declared convention's different representative is intrinsically wrong.

## Why prime preservation is plausible beyond the observed table

For every minimum-span rotation, a transposition sends its starting PC to zero. In that image the old absolute-label tie picks this zero-start rotation. Thus the old 24-image prime search encounters every candidate zero-based minimum-span rotation and minimizes over them. Selecting the lexicographically least such rotation inside each normal call leaves that overall minimum unchanged. The complete finite comparison above also checks the conclusion for the actual declared 12-PC domain.

This preserves lookup results because the lookup body and its prime input remain unchanged. It does not newly prove every catalog label against a textbook, add pentachord/hexachord tables or certify any external library's convention.

## Before the later packet is issued

CDC must independently review this recommendation and reference interpretation, resolve the complete policy, and revalidate the actual accepted post-core source. Preserve the full T/I/raw-constructor/validated-wire repair from delivery05. Recheck current callers, prime/Forte/interval-vector controls, all 14 OTH orbit representatives and the actual CLI export route. No future input count or SHA is inferred from immutable89. The later implementation needs discriminating pre-fix failures, exact portable expectations, meaningful default/feature/profile/public checks, normal native gates and independent acceptance. None of those product repair gates is claimed by this preparation.
