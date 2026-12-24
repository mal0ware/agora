//! The command line refuses what it cannot honour.

use std::process::{Command, Output};

fn agora(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agora"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn error_of(args: &[&str]) -> String {
    let out = agora(args);
    assert_eq!(out.status.code(), Some(1), "{args:?}");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn a_mistyped_option_is_refused() {
    let err = error_of(&["replay", "tests/data/synthetic.itch", "--limti", "5"]);
    assert!(err.contains("unknown option for replay: --limti"), "{err}");
}

#[test]
fn zero_symbols_is_an_error_and_not_a_panic() {
    let err = error_of(&["synth", "unused.itch", "--symbols", "0"]);
    assert!(err.contains("--symbols must be at least 1"), "{err}");
}

#[test]
fn known_options_still_work() {
    let out = agora(&[
        "replay",
        "tests/data/synthetic.itch",
        "--check",
        "--limit",
        "100",
    ]);
    assert!(out.status.success());
}
