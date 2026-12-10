# Field-manual maintenance follow-up: standalone consumer identity

Unissued editorial follow-up, 2026-12-10 UTC. Retain the earlier frozen guide12 draft/manifests; do not silently replace their bytes. Final14 should incorporate the practical rule below after actual accepted13 workflows are known. No product docs, Source changes, native result, new public API, permanent harness or14 acceptance is created here.

Slice10 exposed a real working-directory failure: two README consumer `cargo generate-lockfile --offline` calls inherited MAIN instead of the intended standalone consumer. MAIN's ignored lock changed; Source's different lock remained unchanged, so checking Source did not establish preservation of MAIN. Root restored the exact preserved MAIN bytes and retained the incident and both lock versions. Another failed default consumer run was overwritten by a successful log; its raw failure cannot be reconstructed. Final maintenance guidance should teach the preventative execution pattern rather than narrate this internal incident.

For any temporary external consumer used to exercise README/manual examples:

- Identify the actual source checkout/branch separately from the standalone consumer. Use its absolute library path as the dependency; a planning worktree or tool-default cwd is not the source checkout.
- Give the consumer an explicit empty `[workspace]` before resolving its own lock. This isolates it from an ancestor repository workspace when scratch files happen to be nested below one.
- Set the command tool's actual working directory to the consumer and pass an absolute `--manifest-path /absolute/consumer/Cargo.toml` for lock generation and subsequent Cargo calls. Source-native commands run from the actual source checkout. Record argv and cwd; a target directory does not choose the manifest/workspace.
- Keep dependency feature intent explicit: `default-features = false` with no activated features proves default-library use; a dependency that explicitly enables `midi`/`serde` remains enabled even if the consumer command adds `--no-default-features`.
- Use an independently owned target and lock. Offline resolution is appropriate only with the required dependencies cached; follow accepted13 bootstrap/dependency policy rather than silently installing/updating tools or source locks in common gates.
- Preserve the exact executed consumer manifest/lock/default source and every claimed bin/test source, along with the exact README/example bodies. A source hash alone is identity evidence, not an execution or correct-feature proof.
- Give each failed and successful attempt its own retained stdout/stderr/exit record; do not overwrite a failed run on retry. Never manufacture a missing historical log by running a similar failure later.

Cargo/rustdoc checks on the library do not automatically execute the repository README or all manual programs. Route those point-of-use checks through the actual accepted maintainer workflow or a bounded isolated consumer with exact assertions/directives/feature needs. Do not add a generic verification framework merely to implement this advice. Final14/Arc03 must use actual current source/package/README identities and preserve the published-doc route and final archive gates.
