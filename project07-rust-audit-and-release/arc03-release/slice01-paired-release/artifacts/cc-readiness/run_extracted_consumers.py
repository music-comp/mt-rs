#!/usr/bin/env python3
"""Run copied public consumers against each newly extracted library archive."""

from __future__ import annotations

import datetime
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import tomllib

HOME = pathlib.Path(__file__).parent
SOURCE = pathlib.Path("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x")
ROOT_CONSUMER = pathlib.Path(
    "/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/planning/project07-rust-audit-and-release/"
    "arc02-remediation/artifacts/root-final-composition/consumer"
)
TEMP = pathlib.Path(
    os.environ.get(
        "MT_RELEASE07_CONSUMER_ROOT",
        "/private/tmp/mt-rs-release07-cc-target/consumers",
    )
)
OUTPUT = pathlib.Path(
    os.environ.get(
        "MT_RELEASE07_CONSUMER_OUTPUT",
        str(HOME / "extracted-consumers.json"),
    )
)
README = (SOURCE / "README.md").read_text()
README_FIRST = next(
    match.group(1)
    for match in re.finditer(r"```rust\s*\n(.*?)```", README, flags=re.DOTALL)
)
SOURCE_PATHS = json.loads((HOME / "source-before.json").read_text())["source_files"]


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def source_snapshot() -> list[dict]:
    return [
        {
            "path": item["path"],
            "bytes": (SOURCE / item["path"]).stat().st_size,
            "sha256": sha((SOURCE / item["path"]).read_bytes()),
        }
        for item in SOURCE_PATHS
    ]


def input_files(cwd: pathlib.Path) -> list[pathlib.Path]:
    return sorted(
        p
        for p in cwd.rglob("*")
        if p.is_file() and "target" not in p.parts
    )


def capture_inputs(cwd: pathlib.Path, attempt: pathlib.Path) -> list[dict]:
    copied = []
    inputs_dir = attempt / "inputs"
    for path in input_files(cwd):
        rel = path.relative_to(cwd)
        body = path.read_bytes()
        dest = inputs_dir / rel
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, dest)
        copied.append({"path": str(rel), "bytes": len(body), "sha256": sha(body)})
    return copied


def run(toolchain: str, consumer: str, name: str, argv_tail: list[str], cwd: pathlib.Path, target: pathlib.Path, strict: bool) -> dict:
    attempt = HOME / "consumer-attempts" / f"{toolchain}-{consumer}-{name}"
    attempt.mkdir(parents=True, exist_ok=False)
    tc_arg = f"+{toolchain}"
    argv = ["cargo", tc_arg, *argv_tail, "--manifest-path", str(cwd / "Cargo.toml")]
    if name != "lock":
        argv.append("--locked")
    env = os.environ.copy()
    cargo_env = {
        "CARGO_TARGET_DIR": str(target),
        "CARGO_NET_OFFLINE": "false",
        "CARGO_TERM_COLOR": "never",
    }
    cargo_env["RUSTFLAGS"] = "-D warnings" if strict else ""
    env.update(cargo_env)
    receipt = {
        "toolchain": toolchain,
        "consumer": consumer,
        "label": name,
        "argv": argv,
        "cwd": str(cwd),
        "manifest": str(cwd / "Cargo.toml"),
        "target": str(target),
        "env": cargo_env,
        "ambient_env_or_credentials": "inherited but not displayed or read; cargo run only resolves/builds this consumer",
        "inputs_before": capture_inputs(cwd, attempt),
        "source_before": source_snapshot(),
        "target_before": [str(p.relative_to(target)) for p in target.rglob("*")] if target.exists() else [],
        "source_head": json.loads((HOME / "source-before.json").read_text())["head"],
        "started_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
    }
    (attempt / "command.json").write_text(json.dumps(receipt, indent=2) + "\n")
    p = subprocess.run(argv, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    (attempt / "stdout").write_bytes(p.stdout)
    (attempt / "stderr").write_bytes(p.stderr)
    receipt.update(
        {
            "exit": p.returncode,
            "finished_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
            "stdout_bytes": len(p.stdout),
            "stderr_bytes": len(p.stderr),
            "stdout_sha256": sha(p.stdout),
            "stderr_sha256": sha(p.stderr),
            "inputs_after": [
                {"path": str(path.relative_to(cwd)), "bytes": path.stat().st_size, "sha256": sha(path.read_bytes())}
                for path in input_files(cwd)
            ],
            "source_after": source_snapshot(),
            "target_after": [str(p.relative_to(target)) for p in target.rglob("*")] if target.exists() else [],
        }
    )
    (attempt / "command.json").write_text(json.dumps(receipt, indent=2) + "\n")
    if receipt["source_before"] != SOURCE_PATHS or receipt["source_before"] != receipt["source_after"]:
        raise RuntimeError(f"Source changed during external consumer command: {attempt}")
    if p.returncode:
        raise RuntimeError(f"{toolchain} {consumer} {name} failed with status {p.returncode}: {attempt}")
    return receipt


def make_consumer(toolchain: str, name: str, extracted: pathlib.Path, features: list[str] | None) -> tuple[pathlib.Path, pathlib.Path]:
    base = TEMP / toolchain / name
    cwd = base / "consumer"
    src = cwd / "src"
    src.mkdir(parents=True, exist_ok=False)
    target = base / "target"
    dep = f'music-comp-mt = {{ path = "{extracted}", default-features = false'
    if features:
        dep += ', features = [' + ", ".join(json.dumps(feature) for feature in features) + ']'
    dep += ' }'
    deps = dep
    if features:
        deps += '\nserde = "1"\nserde_json = "1.0.157"'
    manifest = (
        '[package]\nname = "mt-release-consumer"\nversion = "0.0.0"\nedition = "2021"\n'
        'publish = false\n\n[workspace]\n\n[dependencies]\n'
        + deps
        + "\n"
    )
    if features:
        manifest += (
            '\n[[bin]]\nname = "cross-owner"\npath = "src/bin/cross-owner.rs"\n'
            '\n[[bin]]\nname = "model-boundaries"\npath = "src/bin/model-boundaries.rs"\n'
        )
    (cwd / "Cargo.toml").write_text(manifest)
    return cwd, target


def main() -> None:
    copied_root = {
        "cross-owner": (ROOT_CONSUMER / "main.rs").read_text(),
        "model-boundaries": (ROOT_CONSUMER / "boundaries.rs").read_text(),
    }
    extra = '''
    // Independent OTH traversal and scientific-octave boundary checks.
    let quartal_set = PcChord::new([0, 3, 5, 10])?;
    assert_eq!(quartal_set.pcs(), [0, 3, 5, 10]);
    let c_f_bb_eb = quartal_set.quartal_stack().ok_or("missing C-F-Bb-Eb stack")?;
    assert_eq!(c_f_bb_eb.pitch_classes_in_stack_order(), [0, 5, 10, 3]);
    assert_eq!(c_f_bb_eb.intervals_upward_mod12(), [5, 5, 5]);
    assert_eq!(quartal_root(&quartal_set, 4)?.pitches(), [60, 65, 70, 75]);
    assert_eq!(quintal_root(&set, 4)?.pitches()[0], 60);
    assert_eq!(quintal_root(&set, -1)?.pitches(), [0, 7, 14, 21]);
    assert!(quintal_root(&set, 21).is_err());
    let b_sharp = note(B, 1, 4);
    assert_eq!(b_sharp.absolute_semitones(), 72);
    assert_eq!(b_sharp.midi_pitch()?, 72);
    let representative = [0, 2, 7, 9];
    assert_eq!(set.pcs(), representative);
    assert_eq!(class.prime_form(), [0, 2, 5, 7]);
    assert_ne!(class.prime_form(), representative);
'''
    cross = copied_root["cross-owner"].replace(
        '    println!("Cross-owner spelling, sound, MIDI, figures, counterpoint, OTH, set class, wire and functional assertions passed");',
        extra + '\n    println!("Cross-owner spelling, sound, MIDI, figures, counterpoint, OTH, set class, wire and functional assertions passed");',
    )
    assert cross != copied_root["cross-owner"]
    results = []
    for toolchain in ("1.100.1", "1.91.0"):
        label = "stable" if toolchain == "1.100.1" else "msrv"
        target_root = pathlib.Path(f"/private/tmp/mt-rs-release07-cc-target/{label}")
        lib = target_root / "extracted" / "music-comp-mt-0.7.0"
        assert lib.is_dir(), lib
        # Coupled current-consumer assertions include the accepted Root cross-owner
        # and 12-model-family bodies, with independent scientific/MIDI/prime checks.
        cross_cwd, cross_target = make_consumer(toolchain, "cross", lib, ["midi", "serde"])
        (cross_cwd / "src/bin").mkdir(parents=True)
        (cross_cwd / "src/bin/cross-owner.rs").write_text(cross)
        (cross_cwd / "src/bin/model-boundaries.rs").write_text(copied_root["model-boundaries"])
        # Keep the first complete Rust README program as a separate, default-feature
        # binary so it never depends on a surrounding unused fn main or feature union.
        readme_cwd, readme_target = make_consumer(toolchain, "readme-first", lib, None)
        (readme_cwd / "src" / "main.rs").write_text(README_FIRST)

        runs = []
        for cwd, target, bins, strict in (
            (cross_cwd, cross_target, ["cross-owner", "model-boundaries"], True),
            (readme_cwd, readme_target, ["mt-release-consumer"], False),
        ):
            run_label = cwd.parent.name + "-" + TEMP.name
            lock_receipt = run(toolchain, run_label, "lock", ["generate-lockfile"], cwd, target, strict)
            runs.append(lock_receipt)
            for binary in bins:
                receipt = run(
                    toolchain,
                    run_label,
                    binary,
                    ["run", "--bin", binary],
                    cwd,
                    target,
                    strict,
                )
                runs.append(receipt)

        locks = {}
        for name, cwd, target in (
            ("cross", cross_cwd, cross_target),
            ("readme-first", readme_cwd, readme_target),
        ):
            lock = tomllib.loads((cwd / "Cargo.lock").read_text())
            locks[name] = {
                "cwd": str(cwd),
                "target": str(target),
                "manifest_sha256": sha((cwd / "Cargo.toml").read_bytes()),
                "lock_sha256": sha((cwd / "Cargo.lock").read_bytes()),
                "lock_packages": [
                    {"name": p["name"], "version": p["version"], "source": p.get("source"), "checksum": p.get("checksum")}
                    for p in sorted(lock["package"], key=lambda x: (x["name"], x["version"]))
                ],
            }
        results.append(
            {
                "toolchain": toolchain,
                "archive_label": label,
                "runner": {
                    "path": str(pathlib.Path(__file__).resolve()),
                    "sha256": sha(pathlib.Path(__file__).read_bytes()),
                },
                "extracted_library": str(lib),
                "consumer_source_inputs": {
                    "root_cross_owner_sha256": sha(copied_root["cross-owner"].encode()),
                    "root_model_boundaries_sha256": sha(copied_root["model-boundaries"].encode()),
                    "current_readme_first_rust_program_sha256": sha(README_FIRST.encode()),
                    "current_readme_first_rust_program_bytes": len(README_FIRST.encode()),
                },
                "main_extension": "C-F-Bb-Eb quartal factory, C4=60, scientific -1 MIDI floor and overflow, C4 versus B#4 checked MIDI, actual prime versus sorted representative",
                "runs": runs,
                "consumers": locks,
            }
        )
        print(
            json.dumps(
                {
                    "toolchain": toolchain,
                    "extracted_library": str(lib),
                    "runs": [
                        {"label": run["label"], "exit": run["exit"], "stdout_sha256": run["stdout_sha256"], "stderr_sha256": run["stderr_sha256"]}
                        for run in runs
                    ],
                    "consumer_lock_hashes": {name: item["lock_sha256"] for name, item in locks.items()},
                },
                indent=2,
            )
        )
    OUTPUT.write_text(json.dumps(results, indent=2) + "\n")


if __name__ == "__main__":
    main()
