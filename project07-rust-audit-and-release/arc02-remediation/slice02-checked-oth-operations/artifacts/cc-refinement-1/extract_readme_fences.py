from pathlib import Path

readme = Path(
    "/Users/oubiwann/lab/music-comp/mt-rs/.worktrees/release-0.7.x/README.md"
).read_text()

def fence_after(anchor: str) -> str:
    start = readme.index(anchor)
    opening = readme.index("```rust\n", start)
    body_start = opening + len("```rust\n")
    closing = readme.index("\n```", body_start)
    return readme[body_start:closing]


fences = [
    ("readme_quintal", "### Quintal Voice-Leading Geometry"),
    ("readme_quartal", "### Quartal Perspective (Dual View)"),
    (
        "readme_storage",
        "Pitch-class sets, ordered stacks, and voiced MIDI chords have separate APIs.",
    ),
    ("readme_modes", "### Open Tone Harmony Mode Analysis"),
    ("readme_harmonize", "### Melody Harmonization"),
]

bin_dir = Path(__file__).parent / "readme-consumer" / "src" / "bin"
bin_dir.mkdir(parents=True, exist_ok=True)
for name, anchor in fences:
    body = fence_after(anchor)
    (bin_dir / f"{name}.rs").write_text(
        "fn main() -> Result<(), Box<dyn std::error::Error>> {\n"
        + body
        + "\nOk(())\n}\n"
    )
