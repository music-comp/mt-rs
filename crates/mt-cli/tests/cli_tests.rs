use music_comp_mt::chord::Chord;
use music_comp_mt::scale::Scale;
use std::process::Command;

fn mt() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mt"))
}

#[test]
fn test_scale_c_major() {
    let output = mt().args(["scale", "C", "major"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("C"));
    assert!(stdout.contains("E"));
    assert!(stdout.contains("G"));
    assert!(stdout.contains("1: C"));
}

#[test]
fn test_chord_c_major() {
    let output = mt().args(["chord", "C", "Major"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("C"));
    assert!(stdout.contains("E"));
    assert!(stdout.contains("G"));
    assert!(stdout.contains("1: C"));
}

#[test]
fn test_scale_list() {
    let output = mt().args(["scale", "list"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("Ionian") || stdout.contains("Major"));
}

#[test]
fn test_chord_list() {
    let output = mt().args(["chord", "list"]).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success());
    assert!(stdout.contains("Major Triad"));
    for (quality, middle) in [("Suspended2", "D"), ("Suspended4", "F")] {
        assert!(stdout.lines().any(|line| line == format!(" - {quality}")));
        let current = mt().args(["chord", "C", quality]).output().unwrap();
        let legacy = mt()
            .args(["chord", "C", quality, "Triad"])
            .output()
            .unwrap();
        assert!(current.status.success() && legacy.status.success());
        assert_eq!(current.stdout, legacy.stdout);
        assert!(String::from_utf8_lossy(&current.stdout).contains(&format!("2: {middle}")));
    }
}

#[test]
fn test_scale_descending() {
    let output = mt()
        .args(["scale", "--descending", "C", "major"])
        .output()
        .unwrap();
    assert!(output.status.success());
}

#[test]
fn test_no_args_shows_help() {
    let output = mt().output().unwrap();
    assert!(!output.status.success()); // clap exits non-zero with no subcommand
}

#[test]
fn core_sound_contract_cli_reports_physical_scale_failure() {
    let tonic = format!("C{}", "b".repeat(128));
    assert!(Scale::from_regex(&format!("{tonic} Ionian")).is_ok());
    assert!(Chord::from_regex(&format!("{tonic} Major")).is_ok());

    for args in [
        ["scale", tonic.as_str(), "Ionian"],
        ["chord", tonic.as_str(), "Major"],
    ] {
        let output = mt().args(args).output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);

        assert_eq!(output.status.code(), Some(1), "args: {args:?}");
        assert!(output.stdout.is_empty(), "args: {args:?}");
        assert!(
            stderr.contains("error:"),
            "args: {args:?}; stderr: {stderr}"
        );
        assert!(
            stderr.contains("cannot represent absolute semitone"),
            "expected a production error for {args:?}, got stderr: {stderr}"
        );
    }
}

#[test]
fn parser_contract_cli_recognizes_unicode_minor_major_seventh() {
    let output = mt()
        .args(["chord", " C♯", "minor", "major", "seventh "])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, b"");
    assert_eq!(
        output.stdout,
        "Notes:\n  1: C#\n  2: E\n  3: G#\n  4: B#\n".as_bytes()
    );
}

#[test]
fn parser_contract_cli_preserves_major_seventh_and_slash_boundaries() {
    let major_seventh = mt()
        .args(["chord", "C", "Major", "Seventh"])
        .output()
        .unwrap();
    assert_eq!(major_seventh.status.code(), Some(0));
    assert_eq!(major_seventh.stderr, b"");
    assert_eq!(
        major_seventh.stdout,
        "Notes:\n  1: C\n  2: E\n  3: G\n  4: B\n".as_bytes()
    );

    let slash_tone = mt()
        .args(["chord", "C", "major/G", "seventh"])
        .output()
        .unwrap();
    assert_eq!(slash_tone.status.code(), Some(0));
    assert_eq!(slash_tone.stderr, b"");
    assert_eq!(
        slash_tone.stdout,
        "Notes:\n  1: G\n  2: C\n  3: E\n".as_bytes()
    );

    let slash_non_tone = mt()
        .args(["chord", "C", "major/Gseventh"])
        .output()
        .unwrap();
    assert_eq!(slash_non_tone.status.code(), Some(0));
    assert_eq!(slash_non_tone.stderr, b"");
    assert_eq!(
        slash_non_tone.stdout,
        "Notes:\n  1: C\n  2: E\n  3: G\n".as_bytes()
    );

    let tolerated_suffix = mt().args(["chord", "C/G", "trailing"]).output().unwrap();
    assert_eq!(tolerated_suffix.status.code(), Some(0));
    assert_eq!(tolerated_suffix.stderr, b"");
    assert_eq!(
        tolerated_suffix.stdout,
        "Notes:\n  1: G\n  2: C\n  3: E\n".as_bytes()
    );
}

#[test]
fn parser_contract_cli_preserves_unicode_scale_direction() {
    let output = mt()
        .args(["scale", "--descending", " C♯", "dorian "])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, b"");
    assert_eq!(
        output.stdout,
        "Notes:\n  1: C#\n  2: B\n  3: A#\n  4: G#\n  5: F#\n  6: E\n  7: D#\n  8: C#\n".as_bytes()
    );
}

#[test]
fn parser_contract_cli_reports_recognition_errors_on_stderr() {
    let invalid_root = mt().args(["chord", "Q", "minor"]).output().unwrap();
    assert_eq!(invalid_root.status.code(), Some(1));
    assert_eq!(invalid_root.stdout, b"");
    assert_eq!(invalid_root.stderr, b"error: invalid regex\n");

    let invalid_mode = mt()
        .args(["scale", "C", "nonsense", "dorian"])
        .output()
        .unwrap();
    assert_eq!(invalid_mode.status.code(), Some(1));
    assert_eq!(invalid_mode.stdout, b"");
    assert_eq!(invalid_mode.stderr, b"error: cannot determine mode\n");
}

#[test]
fn oth_orbit_commands_accept_all_exact_names_case_and_outer_whitespace() {
    let names = [
        "Q777", "Q767", "Q787", "Q676", "Q686", "Q878", "Q868", "Q776", "Q877", "Q867", "Q876",
        "Q788", "Q786", "Q688",
    ];
    for name in names {
        for command in ["modes", "parent-scales"] {
            for input in [
                name.to_owned(),
                name.to_ascii_lowercase(),
                format!("  {name}  "),
            ] {
                let output = mt()
                    .args(["oth", command, "--orbit", input.as_str()])
                    .output()
                    .unwrap();
                assert_eq!(output.status.code(), Some(0), "{command} {input:?}");
                assert!(output.stderr.is_empty(), "{command} {input:?}");
                assert!(!output.stdout.is_empty(), "{command} {input:?}");
            }
        }
    }
}

#[test]
fn oth_orbit_commands_reject_non_exact_names_before_stdout() {
    for (command, input) in [
        ("modes", ""),
        ("modes", "Q"),
        ("modes", "Q777suffix"),
        ("modes", "prefixQ777"),
        ("modes", "Q(7,7,7)"),
        ("modes", "Q999"),
        ("parent-scales", "Q777suffix"),
        ("parent-scales", "prefixQ777"),
        ("parent-scales", ""),
    ] {
        let output = mt()
            .args(["oth", command, "--orbit", input])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{command} {input:?}");
        assert!(output.stdout.is_empty(), "{command} {input:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("invalid orbit"), "{stderr}");
        assert!(stderr.contains(input), "{stderr}");
    }
}

#[test]
fn supplied_orbit_is_checked_before_opening_filter_precedence() {
    let opening = mt()
        .args(["oth", "modes", "--opening", "1"])
        .output()
        .unwrap();
    assert_eq!(opening.status.code(), Some(0));

    for orbit in ["Q777", "q777", "  Q777  "] {
        let combined = mt()
            .args(["oth", "modes", "--orbit", orbit, "--opening", "1"])
            .output()
            .unwrap();
        assert_eq!(combined.status.code(), Some(0), "{orbit:?}");
        assert_eq!(combined.stdout, opening.stdout, "{orbit:?}");
        assert!(combined.stderr.is_empty());
    }

    for orbit in ["prefixQ777", "Q777suffix", ""] {
        let combined = mt()
            .args(["oth", "modes", "--orbit", orbit, "--opening", "1"])
            .output()
            .unwrap();
        assert_eq!(combined.status.code(), Some(1), "{orbit:?}");
        assert!(combined.stdout.is_empty(), "{orbit:?}");
        assert!(String::from_utf8_lossy(&combined.stderr).contains("invalid orbit"));
    }
}

fn identify(args: &[&str]) -> String {
    let output = mt().args(["oth", "identify"]).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn identify_distinguishes_two_d_bass_voicings_and_accepts_order_without_octaves() {
    let fifths = identify(&["D3", "A3", "G4", "C5"]);
    assert_eq!(fifths, identify(&["--midi", "50,57,67,72"]));
    assert_eq!(
        fifths,
        "Notes:              D3 A3 G4 C5
Pitch classes:      [0, 2, 7, 9]
Spacing:            verified

OTH
  Symbol:           C⟨5⟩/D
  Generating root:  C
  Perspective:      Quintal
  Inversion:        1
  Intervals:        <7,7,7>
  Open position:    C G D A
  Dual:             A⟨4⟩
  Orbit:            Q777

Natural scale
  Parent key:       G major
  Mode:             C Lydian
  Notes:            C D E F♯ G A B

Jazz
  Symbol:           D7sus4
"
    );
    let fourths = identify(&["D3", "A3", "C4", "G4"]);
    assert_eq!(fourths, identify(&["--midi", "50", "57", "60", "67"]));
    for part in [
        "A⟨4⟩/D",
        "Quartal",
        "Inversion:        2",
        "<5,5,5>",
        "A D G C",
        "Dual:             C⟨5⟩",
        "B♭ major",
        "A Locrian",
        "A B♭ C D E♭ F G",
        "D7sus4",
    ] {
        assert!(fourths.contains(part), "{part}: {fourths}");
    }
    for (notes, physical) in [
        (["D", "A", "C", "G"], fourths),
        (["D", "A", "G", "C"], fifths),
    ] {
        let order = identify(&notes);
        assert!(order.contains("Spacing:            unverified (octaves omitted)"));
        assert_eq!(
            order.split_once("OTH\n").unwrap().1,
            physical.split_once("OTH\n").unwrap().1
        );
    }
}

#[test]
fn identify_altered_stacks_uses_the_actual_transposition_and_lists_every_parent() {
    for (notes, parents) in [
        (["C", "G", "Db", "Ab"], "  A♭ major\n  F harmonic minor"),
        (["D", "A", "E♭", "B♭"], "  B♭ major\n  G harmonic minor"),
    ] {
        let out = identify(&notes);
        assert!(out.contains("⟨5 ♭3 ♭4⟩"));
        assert!(out.contains("Inversion:        0"));
        assert!(out.contains("Q767"));
        assert!(!out.contains("Natural scale") && !out.contains("Mode:"));
        assert_eq!(
            out.split_once("Compatible parent scales\n")
                .unwrap()
                .1
                .split_once("\n\nJazz")
                .unwrap()
                .0,
            parents
        );
    }
    let octatonic = identify(&["C", "G", "Db", "A"]);
    assert!(octatonic.contains("C octatonic (half–whole)"));
    assert!(octatonic.contains("D♭ octatonic (whole–half)"));
}

#[test]
fn identify_handles_spelling_and_octave_boundaries() {
    let flats = identify(&["B♭2", "F3", "C4", "G4"]);
    assert!(flats.contains("B♭⟨5⟩"));
    assert!(flats.contains("B♭ Lydian"));
    assert!(identify(&["C,F,Bb,Eb"]).contains("D♭ major"));
    assert!(identify(&["C-1", "G-1", "D0", "A0"]).contains("C⟨5⟩"));
    assert!(identify(&["B#2", "G3", "D4", "A4"]).contains("B♯⟨5⟩"));
}

#[test]
fn identify_recovers_bar_38_and_ranks_the_shared_dyads() {
    let report = identify(&["G", "C", "B", "E"]);
    assert!(report.contains("unverified (octaves omitted)"));
    assert!(report.contains("G[4]|B[4]"));
    assert!(report.contains("Cmaj7/G"));
    assert!(report.contains("C⟨5⟩ ↔ A⟨4⟩"));
    assert!(report.contains("D⟨5⟩ ↔ B⟨4⟩"));
    let paths: Vec<_> = report
        .lines()
        .filter(|s| s.starts_with("  ") && s.contains('→'))
        .collect();
    assert_eq!(paths.len(), 7);
    assert_eq!(paths[0], "  D–A → C⟨5⟩ and D⟨5⟩ (both pure)");
    let physical = identify(&["G2", "C3", "B3", "E4"]);
    assert_eq!(physical, identify(&["--midi", "43,48,59,64"]));
    assert!(physical.contains("Spacing:            verified"));
    assert_eq!(
        physical.split_once("Dyads\n").unwrap().1,
        report.split_once("Dyads\n").unwrap().1
    );
    for args in [&["G[4]|B[4]"][..], &["--midi", "43,48,59,64"]] {
        let output = mt().args(["oth", "name"]).args(args).output().unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap(),
            "Dyads: G[4]|B[4]\nASCII: G[4]|B[4]\nNotes: G C B E\nJazz: Cmaj7/G\n"
        );
    }
}

#[test]
fn identify_offers_the_dyad_reading_of_a_formal_ending_on_request() {
    let stack = identify(&["C", "G", "B", "F#"]);
    assert!(stack.contains("G⟨4 ♯3 ♯4⟩/C"));
    assert!(stack.contains("Cmaj7(#11,no3)"));
    let pair = identify(&["--dyads", "C", "G", "B", "F#"]);
    assert!(pair.contains("C[5]|B[5]"));
    assert!(pair.contains("Cmaj7(#11,no3)"));
    assert_eq!(pair.matches("(one pure)").count(), 4);
    assert!(!pair.contains("(both pure)"));
    assert!(pair.contains("D–A → C⟨5⟩ and B⟨5 ♯3 ♯4⟩"));
    assert!(pair.contains("E–A → A⟨5 ♯3 ♯4⟩ and A⟨5⟩"));
    assert_eq!(
        identify(&["--dyads", "C3", "G3", "B3", "F♯4"]),
        identify(&["--dyads", "--midi", "48,55,59,66"])
    );
}

#[test]
fn identify_rejects_partial_or_impossible_input_without_a_report() {
    for args in [
        &["C", "G", "D"][..],
        &["C", "G", "D", "A", "E"],
        &["C3", "G", "D4", "A4"],
        &["C", "D", "G", "A"],
        &["C", "D", "G", "C"],
        &["C3", "G3", "D4", "A5"],
        &["G2", "C3", "B3", "E5"],
        &["G", "C", "C", "F"],
        &["--dyads", "C", "D", "G", "A"],
        &["--midi", "48,55,71,78"],
        &["C4", "G3", "D4", "A4"],
        &["C", "C#", "D", "Eb"],
        &["H", "G", "D", "A"],
        &["C3?", "G3", "D4", "A4"],
        &["C10", "G10", "D11", "A11"],
        &["--midi", "48,55,62,128"],
        &["--midi", "48,x,62,69"],
    ] {
        let result = mt().args(["oth", "identify"]).args(args).output().unwrap();
        assert!(
            !result.status.success() && result.stdout.is_empty() && !result.stderr.is_empty(),
            "{args:?}"
        );
    }
}
