#!/usr/bin/env python3
"""Compile and run the five complete public OTH README Rust consumers."""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys


def fenced_after(text: str, marker: str, start: int = 0) -> tuple[str, int, int]:
    marker_at = text.index(marker, start)
    begin = text.index("```rust\n", marker_at) + len("```rust\n")
    end = text.index("\n```", begin)
    return text[begin:end], text.count("\n", 0, begin) + 1, text.count("\n", 0, end) + 1


def main() -> int:
    if len(sys.argv) != 4:
        raise SystemExit("usage: readme_consumers.py SOURCE_ROOT ARTIFACT_DIR TARGET_DIR")
    source = Path(sys.argv[1]).resolve()
    output = Path(sys.argv[2]).resolve()
    target = Path(sys.argv[3]).resolve()
    (output / "src").mkdir(parents=True, exist_ok=True)
    (output / "bin").mkdir(parents=True, exist_ok=True)
    readme = (source / "README.md").read_text()
    specs = [
        ("fence01", "### Quintal Voice-Leading Geometry"),
        ("fence02", "### Quartal Perspective (Dual View)"),
        ("fence03", "Pitch-class sets, ordered stacks, and voiced MIDI chords"),
        ("fence04", "### Open Tone Harmony Mode Analysis"),
        ("fence05", "### Melody Harmonization"),
    ]
    snippets = []
    for name, marker in specs:
        snippet, first, last = fenced_after(readme, marker)
        body = snippet if re.search(r"\bfn\s+main\s*\(", snippet) else f"fn main() {{\n{snippet}\n}}\n"
        snippets.append({"name": name, "source_lines": [first, last], "sha256": hashlib.sha256(snippet.encode()).hexdigest()})
        (output / "src" / f"{name}.rs").write_text(body)

    fingerprints = sorted((target / "debug" / ".fingerprint").glob("music-comp-mt-*/lib-music_comp_mt.json"), key=lambda path: path.stat().st_mtime, reverse=True)
    library = None
    for fingerprint in fingerprints:
        metadata = json.loads(fingerprint.read_text())
        if set(json.loads(metadata["features"])) == {"default", "midi", "serde"}:
            candidate = target / "debug" / "deps" / f"libmusic_comp_mt-{fingerprint.parent.name.removeprefix('music-comp-mt-')}.rlib"
            if candidate.exists():
                library = candidate
                break
    if library is None:
        raise SystemExit("no current all-feature music-comp-mt rlib found; run the required all-feature package test first")

    log = output / "readme-consumers-rustc.log"
    with log.open("w") as stream:
        stream.write(json.dumps({"source": str(source), "readme_sha256": hashlib.sha256((source / "README.md").read_bytes()).hexdigest(), "library_rlib": str(library), "library_features": ["default", "midi", "serde"], "consumers": snippets}, indent=2) + "\n")
        for item in snippets:
            binary = output / "bin" / item["name"]
            compile_command = ["rustc", "--edition=2021", "--crate-name", item["name"], str(output / "src" / f"{item['name']}.rs"), "--extern", f"music_comp_mt={library}", "-L", f"dependency={target / 'debug' / 'deps'}", "-o", str(binary)]
            compiled = subprocess.run(compile_command, cwd=source, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            stream.write(f"\nCOMPILE: {' '.join(compile_command)}\nCOMPILE EXIT: {compiled.returncode}\n{compiled.stdout}")
            if compiled.returncode:
                stream.flush()
                print(f"{item['name']} compile failed; see {log}", file=sys.stderr)
                return compiled.returncode
            run_command = [str(binary)]
            result = subprocess.run(run_command, cwd=source, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            stream.write(f"RUN: {' '.join(run_command)}\nRUN EXIT: {result.returncode}\n{result.stdout}")
            stream.flush()
            print(f"{item['name']} lines {item['source_lines']}: compile 0, run {result.returncode}")
            if result.returncode:
                print(result.stdout, file=sys.stderr)
                return result.returncode
    print(f"all five README Rust consumers passed; log: {log}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
