# Arc03 close · From physical harmonics to a stack of fifths

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Starting with C3 at the standard reference, take partials 1, 3, 9 and 27. Move each successively down one more octave. The resulting ratios are 1, 3/2, 9/4 and 27/8. The frequency grows by 3/2 at every step. That is a pure fifth, about 1.955 cents wider than seven equal semitones. By A4 the difference reaches +5.865003 cents. Ordinary MIDI note 69 alone loses the difference.

The [musical walkthrough](slice01-comparison/artifacts/README.md) includes the [packaged output](slice01-comparison/artifacts/pure_fifths.txt) and the [independent derivation](slice01-comparison/artifacts/fifths-oracle.rs). The exact reduction 27/16 gives A3. It cannot tell us which octave the composer wanted.

## Composition decisions

**A1 · MA09**. [Slice01](slice01-comparison/closing-report.md) and [Sol’s verification](slice01-comparison/cdc-verification.md) record all five slice rows at planning `03cebfb1fc8d02c3b8274edbbdf6ada3c16cfb89`. A caller can compare one ordered series using any validated repeating ratio table with matching labels. The result keeps the original Partial and separately gives the degree, signed period, index, label, selected Hz and signed cents. The fresh [external model client](artifacts/m-probe.rs) checks typed failures, ties, explicit equal spacing and physical identity. At 76 Hz the nearest level is 75 Hz in the preceding period. At 180 Hz it is 200 Hz in the next.

**A2 · MA10**. The packaged examples and the fresh client reproduce the musical result above. The choice of register belongs to the musical example. D3 only supplies the grid mathematics.

**A3 · MA01–08 and MA11**. The [independent replay](artifacts/README.md) carries forward the ordered series, signed deviations, named and raw roots, alternate reference pitch, independent MIDI projection, all three renderers, CLI errors and established commands. The CLI still supports 12-EDO and JSON v1. The caller-labelled grid is a Rust API. No new named temperament is implied. The stable and minimum compiler matrices and coverage are in the [slice record](slice01-comparison/closing-report.md).

**A4 · MA12**. Each staged installation used the extracted mt-rs library and the selected provider below. The tested development recipe creates only disposable overrides. The provider can now record DA10 against this M3 close. The MA13 review and Duncan’s Project10 acceptance remain separate.

## Revisions and archive identities

| Candidate | Commit | Tree |
|---|---|---|
| D3 · `feature/acoustics` | `7b48ba9fde71018741b0deab995296160a6f10f1` | `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82` |
| M3 · `feature/harmonics` | `6f99e5e01ee041ab087848878579f2e09ae17cd0` | `db471c38cff9c280f919f2366dcbd54899899601` |

| Local package | SHA-256 · stable 1.101.0 | SHA-256 · 1.91.0 |
|---|---|---|
| music-comp-discrete-maths 0.1.0 | `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff` | `a1cc293215f3363eedc996f7e943a5ddfe74a4a2ec6f4763afa3f605c3d91a69` |
| music-comp-mt 0.8.0 | `85fc38d07798124eef1001b73510a3ddb939fadea293fbb3f22c4d173273aaa1` | `769e6806fc986535f6b2214076b3f81acb79278fddae46e2e11e0027eac7e898` |
| music-comp-mt-cli 0.8.0 | `b1bed21ad3b912058b1d105a1cd990d899b6309b987b50f1047e3f12e95ac033` | `f5cc28f42b0e898f5af4a16e577d4bb6f7c016a18a9fcf0853d887998a98fe1d` |

The two compiler builds selected the same stable D3 extraction. The isolated Cargo home had cached dependencies and no personal configuration. The temporary override and regenerated lockfile stayed outside the committed sources. The mt-rs package runner used `--allow-dirty --no-verify` with the disposable lockfile, then rebuilt and exercised the extracted packages through external clients and an installed CLI. The extracted trees matched across compilers. Archive digests identify these particular builds.

## Hosted baseline and delivery boundary

GitHub received fast-forwards for both planning branches (`3e88179` and `ee53c50`) and both prior feature increments. Planning has no CI workflow. Concurrent Project05 work advanced discrete-maths planning through `67705ac` and included the D3 slice record `b30049b`. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52345737703) passed at `a9aa431`. After the M2 close at `04e9fb7`, `64e2b31` scoped a test import to Unix for Windows portability and `bded0bb` moved the feature workflow to macOS 15. The approved capacity exception allowed local work after all other jobs and both local Mac architectures passed. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52349391252) then passed every hosted job on `bded0bb`, including Mac.

Arc03 is locally verified. On the next authorised feature push, make D3 reachable first because the consumer's CI override pins that commit. The published 0.1.0 provider lacks the new APIs. Release still requires registry resolution and the normal release checks. Neither release line changed here.
