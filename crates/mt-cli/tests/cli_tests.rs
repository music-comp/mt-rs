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
