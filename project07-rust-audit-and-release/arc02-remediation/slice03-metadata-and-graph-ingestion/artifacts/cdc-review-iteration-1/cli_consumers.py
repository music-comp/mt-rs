#!/usr/bin/env python3
"""Exercise the assigned public OTH CLI processes and preserve their outputs."""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys


def main() -> int:
    if len(sys.argv) != 4:
        raise SystemExit("usage: cli_consumers.py SOURCE_ROOT TARGET_DIR ORACLE_JSON")
    source, target = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    oracle = json.loads(Path(sys.argv[3]).read_text())
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target)
    env["CARGO_TERM_COLOR"] = "never"
    cases = [
        ("modes", ["oth", "modes"], 52),
        ("modes-q686", ["oth", "modes", "--orbit", "Q686"], 2),
        ("parents-q777", ["oth", "parent-scales", "--orbit", "Q777"], 13),
        ("parents-q686", ["oth", "parent-scales", "--orbit", "Q686"], 16),
        ("parents-all", ["oth", "parent-scales"], 14),
        ("export", ["oth", "export"], 0),
    ]
    log = Path(__file__).resolve().parent / "cli-consumers.log"
    results: dict[str, subprocess.CompletedProcess[str]] = {}
    with log.open("w") as stream:
        for label, args, expected_count in cases:
            command = ["cargo", "run", "--offline", "--locked", "-p", "music-comp-mt-cli", "--", *args]
            result = subprocess.run(command, cwd=source, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            results[label] = result
            stream.write(f"\nCASE: {label}\nCOMMAND: {' '.join(command)}\nEXIT: {result.returncode}\nSTDERR:\n{result.stderr}\nSTDOUT:\n{result.stdout}\n")
            stream.flush()
            if result.returncode:
                print(f"{label}: exit {result.returncode}; see {log}", file=sys.stderr)
                return result.returncode
            if label == "modes":
                assert "52 distinct modes" in result.stdout
            elif label == "modes-q686":
                assert "2 distinct modes" in result.stdout
            elif label.startswith("parents-q"):
                observed = sum(line.startswith("  ") for line in result.stdout.splitlines())
                assert observed == expected_count, (label, observed)
            elif label == "parents-all":
                counts = [int(line.split(" — ", 1)[1].split(" parent scales", 1)[0]) for line in result.stdout.splitlines() if " parent scales" in line]
                assert counts == [13,2,16,8,16,10,9,4,8,11,9,3,14,9], counts
            print(f"{label}: exit 0; output {len(result.stdout)} bytes")

        value = json.loads(results["export"].stdout)
        assert set(value) == {"meta", "clusters"}
        assert value["meta"] == {
            "total_modes": 52,
            "total_orbits": 14,
            "generated_by": "mt-cli oth export",
            "version": "0.6.0",
        }
        facts = {fact["orbit"]: fact for fact in oracle["orbit_facts"]}
        scale_order = {kind: index for index, kind in enumerate(oracle["scale_type_order"])}
        cluster_ids = {
            "NoSemitoneNoTritone": "no_semitone_no_tritone",
            "ContainsSemitone": "contains_semitone",
            "EvenStepsOnly": "even_steps_only",
            "ContainsTritoneStep": "contains_tritone_step",
        }
        spellings = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
        templates = oracle["search_templates"]
        records = {}
        for cluster in value["clusters"]:
            assert set(cluster) == {"id", "label", "description", "provisional_note", "orbits"}
            for record in cluster["orbits"]:
                name = record["quintal_label"]
                assert name not in records, f"duplicate export orbit {name}"
                records[name] = (cluster["id"], record)
        assert set(records) == set(facts)

        for name, fact in facts.items():
            cluster_id, record = records[name]
            expected_cluster = cluster_ids[fact["step_cluster"]]
            assert cluster_id == expected_cluster
            assert set(record) == {
                "quintal_label", "forte", "prime_form", "step_size_multiset", "step_cluster",
                "parent_scales", "modes",
            }
            assert record["step_size_multiset"] == fact["step_size_multiset"]
            assert record["step_cluster"] == expected_cluster

            # RUST-011 owns the existing export field named `prime_form`; capture it
            # but do not treat that label as an accepted prime-form assertion here.
            mode_oracle = fact["modes"]
            actual_modes = record["modes"]
            assert len(actual_modes) == len(mode_oracle)
            for actual, expected in zip(actual_modes, mode_oracle):
                assert set(actual) == {
                    "rotation", "steps", "pcs_from_c", "spelled_from_c", "opening_interval"
                }
                assert actual["rotation"] == expected["rotation"]
                assert actual["steps"] == expected["steps"]
                assert actual["pcs_from_c"] == expected["pcs_from_c"]
                assert actual["opening_interval"] == expected["steps"][0]
                assert actual["spelled_from_c"] == [spellings[pc] for pc in expected["pcs_from_c"]]

            target_pcs = set(fact["representative_pcs"])
            expected_parents = []
            for template in templates:
                for root in range(12):
                    pcs = sorted({(root + offset) % 12 for offset in template["offsets"]})
                    if target_pcs <= set(pcs):
                        expected_parents.append({
                            "scale_type": template["scale_type"],
                            "root": root,
                            "pcs": pcs,
                            "coverage_ratio": [4, len(pcs)],
                        })
            expected_parents.sort(key=lambda row: (
                len(row["pcs"]), scale_order[row["scale_type"]], row["root"]
            ))
            actual_parents = record["parent_scales"]
            assert actual_parents == expected_parents, name

        assert len(records) == 14
        assert sum(len(record["modes"]) for _, record in records.values()) == 52
        stream.write("\nORACLE CHECK: all 14 orbit records, all 52 ordered modes, and every ordered parent DTO matched independent retained facts/templates. The known RUST-011 prime_form label field was deliberately recorded but not blessed.\n")
        stream.flush()
    print(f"all six CLI processes passed; full output: {log}")
    print("export verified against all 14 oracle orbit facts, 52 modes and every ordered parent record")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
