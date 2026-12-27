# M1 CDC retrospective

Author: Sol, assigned CDC, OpenAI GPT-6.1 Sol High. Date: 27 December 2026. Scope: M1 slice at `e4bae9d9682772cbe9a1b92d96c12d298082ca54` adopting reviewed D1 `a5914c38efcb53fa9af9e041984ba71f25ebdd3f`. Fresh paired composition remains pending. This record does not add acceptance evidence beyond `m-verification.md` and its transcripts.

The slice delivered the intended raw frequency model while preserving partial number, physical Hz and exact octave ratio as distinct data. Independent source/package, compiler, feature and numerical checks passed. Production stayed within five assigned files; no tuning, CLI, serialization, release or planning work was added.

The D1 handoff made M1's implementation boundary concrete. Source inspection could verify two specific provider calls, while the independent client used direct physical-frequency and integer witnesses. This reduced ambiguity about which layer owned the arithmetic. It does not establish a general comparative claim about process effectiveness.

An initial development recipe combined portability with shell variables, command substitution and generated configuration. That contradicted the active Rust-only automation rule. CDC identified it before the final pin; Luna replaced it with direct standard-tool commands and declarative TOML, including explicit branch selection. A fresh Rust-driven replay of the final recipe reproduced the selected provider digest and resolved relative paths correctly. The remaining tradeoff is that the reader must create a small declarative config file explicitly. For future Rust-only assignments, the coordinator can show that direct-tools-plus-TOML shape when requesting a portable recipe, rather than leaving orchestration language implicit.

Feature verification needed more than a green all-feature workspace. The CLI enables optional library behaviour, so isolated packaged clients checked the actual resolved feature sets [], [midi], [serde] and [midi,serde] and ran the same public oracle in debug/release. Those checks passed on both compilers. Retain that isolation when later increments introduce tuning, MIDI and serialization policy; the next evidence should show each feature can still stand alone.

The D1 recommendation to assert effective compiler versions was adopted successfully: both replays explicitly printed and checked 1.101.0 and 1.91.0. Archive digests were again kept separate from identical unpacked content. The next handoff must continue to identify exact bytes rather than relying on the unchanged 0.1.0/0.8.0 version strings.

No new recurring failure pattern or framework change is established by this slice. Source review, one pre-pin correction and five useful verification transcripts support a bounded conclusion. Wider release readiness, coverage and fresh pair composition belong to their recorded owners; M2 remains unauthorised here.
