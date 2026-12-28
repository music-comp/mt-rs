# mt-rs planning

**[Project11 · Musical transport](project11-musical-transport/project-plan.md)** · [Acceptance ledger](project11-musical-transport/ledger.md) · [The Borrowed Step](project11-musical-transport/project-plan.md#the-borrowed-step)

Start with two dyads. Find their connecting chord, compare the players’ routes and ask which inversion comes home. [Arc01 closed locally](project11-musical-transport/arc01-hear-a-symmetry/closing-report.md) against the staged discrete-maths 0.2.0 API. [Hear Two Hands of Nine](project11-musical-transport/arc01-hear-a-symmetry/artifacts/README.md).

**[Project10 · Acoustics and the harmonic series](project10-harmonics/project-plan.md)** · [Accepted 28 December 2026](project10-harmonics/closing-report.md) · [Ledger](project10-harmonics/ledger.md) · [Composer’s check](project10-harmonics/arc02-harmonics-command/slice02-harmonics-command/artifacts/composer-check.txt)

**[Project09 · DyadSpace and the remaining mathematics](project09-dyad-space-and-remaining-maths/project-plan.md)** · [Arc01 · Dyad compatibility, pushed](project09-dyad-space-and-remaining-maths/arc01-dyad-compatibility/closing-report.md) · [Arc02 · Held dyad paths, pushed](project09-dyad-space-and-remaining-maths/arc02-held-dyad-paths/closing-report.md) · [Arc03 · Dyadic reading frames, pushed](project09-dyad-space-and-remaining-maths/arc03-dyadic-reading-frames/closing-report.md) · [Arc04 · Finite actions, pushed](project09-dyad-space-and-remaining-maths/arc04-finite-actions/closing-report.md) · [Arc05 · Traversals and register, pushed](project09-dyad-space-and-remaining-maths/arc05-traversals-and-register/closing-report.md) · [Arc06 · Constrained choice, pushed](project09-dyad-space-and-remaining-maths/arc06-constrained-choice-and-inventory/closing-report.md) · [Project accepted · 26 December 2026](project09-dyad-space-and-remaining-maths/closing-report.md) · [Ledger](project09-dyad-space-and-remaining-maths/ledger.md)

**[Paired fixes completed locally](project08-discrete-maths-migration/arc07-full-fixes-pass/closing-report.md)** · [Open checks and release decisions](project08-discrete-maths-migration/backlog.md)

The six extraction arcs and the full fixes pass are complete locally. [Project08 · Arc06 · Assignment and optimal paths](project08-discrete-maths-migration/arc06-assignment-and-optimal-paths/closing-report.md) · [Nine-chord MIDI example](project08-discrete-maths-migration/arc06-assignment-and-optimal-paths/slice01-optimisation-adoption/artifacts/return.mid). Project acceptance and registry delivery remain open.

Projects01–06 reconstruct the six historical minor-release lines. Project07 closed the 0.7.0 audit, remediation and release. [Project08](project08-discrete-maths-migration/project-plan.md) owns the incremental discrete-maths migration on `release/0.8.x`. Read `AGENTS.md` before editing.

`migration-manifest.json` records each original path, exact-byte destination, SHA-256, size, mtime and available Git history; six removed MIDI plans are explicitly Git-recovered with unknown filesystem mtime. Original path references are deliberately unchanged inside preserved documents. Superseded copies are preserved as archival evidence, never promoted over higher-precedence design.

`migrate-planning.py` is the reconstruction script retained to make splitting and provenance review reproducible. It requires the original source paths (before cleanup) and the original `/tmp/mt-planning-inventory.json`; its source manifest now contains the durable inventory fields for review after cleanup. Do not rerun it blindly after plans have been reviewed or updated.

## Migration preservation review — 2026-12-08

The root coordination context independently compared all 71 source records with their archived destinations: 65 current files and six Git-recovered MIDI plans, zero byte or SHA-256 mismatches. The current-file archive mtimes match all recorded mtime_ns values. Every tracked file under docs/ and oth4/ is represented. All six branch tips were independently checked against their project identities; release-line identity rows are reproduced, while historical implementation/composition acceptance remains unknown. Canonical project boundaries, external MCP scope and superseded-source precedence were inspected. The CDC corrected fenced-section extraction and removed synthetic template-heading ledger rows before this review. This verifies the current migration, not historical code behavior.
