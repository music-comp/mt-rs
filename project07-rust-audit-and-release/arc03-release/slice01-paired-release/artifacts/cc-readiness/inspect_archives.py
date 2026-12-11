#!/usr/bin/env python3
"""Inspect only the two actual Cargo package archives from each assigned target."""

import hashlib
import json
import pathlib
import tarfile
import tomllib

HOME = pathlib.Path(__file__).parent
SOURCE = pathlib.Path("/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x")
BEFORE = json.loads((HOME / "source-before.json").read_text())
SOURCE_FILES = {item["path"]: item for item in BEFORE["source_files"]}


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def inspect(toolchain: str, label: str, target: pathlib.Path) -> dict:
    package_dir = target / "package"
    archives = {}
    members_by_package = {}
    for package, crate_path in (
        ("music-comp-mt", "crates/mt"),
        ("music-comp-mt-cli", "crates/mt-cli"),
    ):
        archive = package_dir / f"{package}-0.7.0.crate"
        archive_bytes = archive.read_bytes()
        archive_sha = sha(archive_bytes)
        expected_source_paths = {
            name for name in SOURCE_FILES if name.startswith(crate_path + "/")
        }
        root_name = f"{package}-0.7.0"
        expected_names = {f"{root_name}/{name[len(crate_path) + 1:]}" for name in expected_source_paths}
        expected_names.add(f"{root_name}/README.md")
        package_members = []
        with tarfile.open(archive, "r:gz") as tar:
            members = tar.getmembers()
            names = {member.name for member in members}
            assert len(names) == len(members), (label, package, "duplicate member")
            assert all(
                pathlib.PurePosixPath(member.name).parts[0] == root_name
                and not pathlib.PurePosixPath(member.name).is_absolute()
                and ".." not in pathlib.PurePosixPath(member.name).parts
                for member in members
            ), (label, package, "unsafe member path")
            assert all(member.isfile() for member in members), (label, package, "non-file member")
            assert expected_names <= names, (label, package, sorted(expected_names - names))

            for member in members:
                body = tar.extractfile(member).read()
                rel = pathlib.PurePosixPath(member.name).relative_to(root_name)
                rel_text = str(rel)
                if rel_text == "Cargo.toml.orig":
                    source_path = f"{crate_path}/Cargo.toml"
                elif rel_text == "README.md":
                    source_path = "README.md"
                elif rel_text in {"Cargo.toml", "Cargo.lock", ".cargo_vcs_info.json"}:
                    source_path = None
                else:
                    source_path = f"{crate_path}/{rel_text}"

                if source_path:
                    source_file = SOURCE / source_path
                    assert source_path in SOURCE_FILES, (label, package, member.name, "not tracked")
                    assert source_file.is_file(), (label, package, member.name, "missing source")
                    assert body == source_file.read_bytes(), (label, package, member.name, "bytes differ")
                    basis = source_path
                else:
                    basis = "Cargo-generated normalized manifest/lock/VCS metadata; parsed separately"

                package_members.append(
                    {
                        "member": member.name,
                        "bytes": len(body),
                        "sha256": sha(body),
                        "mode": oct(member.mode),
                        "type": "regular-file",
                        "source_comparison": basis,
                    }
                )

            dest = target / "extracted" / root_name
            dest.parent.mkdir(parents=True, exist_ok=True)
            if not dest.exists():
                tar.extractall(dest.parent, filter="data")

        extracted = target / "extracted" / root_name
        orig = tomllib.loads((extracted / "Cargo.toml.orig").read_text())
        normalized = tomllib.loads((extracted / "Cargo.toml").read_text())
        generated_lock = tomllib.loads((extracted / "Cargo.lock").read_text())
        vcs = json.loads((extracted / ".cargo_vcs_info.json").read_text())
        assert orig == tomllib.loads((SOURCE / crate_path / "Cargo.toml").read_text())
        assert orig["package"]["version"] == normalized["package"]["version"] == "0.7.0"
        assert normalized["package"]["rust-version"] == "1.91.0"
        assert normalized["package"]["license"] == "MIT"
        assert normalized["package"]["readme"] == "README.md"
        assert (extracted / "LICENSE").read_bytes() == (SOURCE / crate_path / "LICENSE").read_bytes()
        assert vcs["git"]["sha1"] == "b5fc62a80ecf242abe8596e52b31655f44e3589a"
        assert vcs["git"].get("dirty", False) is False
        assert vcs["path_in_vcs"] == crate_path
        assert normalized["package"].get("default-features", False) is False

        dependency = None
        library_lock_entry = None
        if package == "music-comp-mt":
            assert normalized["features"] == {"default": [], "midi": [], "serde": ["dep:serde"]}
        else:
            dependency = normalized["dependencies"]["music-comp-mt"]
            assert dependency["version"] == "0.7.0"
            assert dependency["features"] == ["serde"]
            assert "path" not in dependency
            library_lock_entry = [
                item for item in generated_lock["package"] if item["name"] == "music-comp-mt"
            ]
            assert len(library_lock_entry) == 1
            library_lock_entry = library_lock_entry[0]
            assert library_lock_entry["version"] == "0.7.0"
            assert library_lock_entry["source"].startswith("registry+")

        archives[package] = {
            "path": str(archive),
            "bytes": len(archive_bytes),
            "sha256": archive_sha,
            "member_count": len(package_members),
            "members": package_members,
            "original_manifest": orig,
            "normalized_manifest": normalized,
            "generated_lock": generated_lock,
            "vcs": vcs,
            "cli_library_dependency": dependency,
            "cli_library_lock_entry": library_lock_entry,
            "extracted_path": str(extracted),
        }
        members_by_package[package] = package_members

    archives["music-comp-mt-cli"]["matching_library_archive_sha256"] = archives[
        "music-comp-mt"
    ]["sha256"]
    archives["music-comp-mt-cli"]["cli_library_lock_checksum_matches"] = (
        archives["music-comp-mt-cli"]["cli_library_lock_entry"]["checksum"]
        == archives["music-comp-mt"]["sha256"]
    )
    assert archives["music-comp-mt-cli"]["cli_library_lock_checksum_matches"]
    result = {
        "toolchain": toolchain,
        "label": label,
        "target": str(target),
        "source_head": BEFORE["head"],
        "source_lock_sha256": BEFORE["lock_sha256"],
        "packages": archives,
    }
    (HOME / f"archives-{label}.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


if __name__ == "__main__":
    for tc, label, target in (
        ("1.100.1", "stable", pathlib.Path("/private/tmp/mt-rs-release07-cc-target/stable")),
        ("1.91.0", "msrv", pathlib.Path("/private/tmp/mt-rs-release07-cc-target/msrv")),
    ):
        result = inspect(tc, label, target)
        print(
            json.dumps(
                {
                    "toolchain": tc,
                    "label": label,
                    "packages": {
                        name: {
                            "archive_sha256": details["sha256"],
                            "bytes": details["bytes"],
                            "members": details["member_count"],
                        }
                        for name, details in result["packages"].items()
                    },
                    "cli_lock_checksum_matches_library_archive": result["packages"][
                        "music-comp-mt-cli"
                    ]["cli_library_lock_checksum_matches"],
                },
                indent=2,
            )
        )
