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
    assert!(stdout.contains("Major") || stdout.contains("Triad"));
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
