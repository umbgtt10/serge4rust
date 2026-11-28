// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::dry_gate::DryGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

fn gate(runner: &FakeCommandRunner) -> DryGate<'_> {
    DryGate::new(
        runner,
        String::from("/repo/crates/core/src"),
        String::from("/repo/dry4rust-baseline.json"),
        String::from("20"),
    )
}

#[test]
fn label_names_the_duplication_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "Duplication");
}

// The baseline is what turns a zero ceiling into a gate on what a change adds
// rather than a wall made of what was already there. The floor keeps out the
// one-line accessors every rule has to write, which would otherwise grow a
// recorded group with each rule added.
#[test]
fn run_checks_the_path_above_the_floor_against_the_baseline_with_zero_ceilings() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = gate(&runner).run();

    // Assert
    assert_eq!(
        runner.calls()[0],
        vec![
            String::from("dry4rust"),
            String::from("--path"),
            String::from("/repo/crates/core/src"),
            String::from("--baseline"),
            String::from("/repo/dry4rust-baseline.json"),
            String::from("--min-nodes"),
            String::from("20"),
            String::from("check"),
            String::from("--max-exact"),
            String::from("0"),
            String::from("--max-near"),
            String::from("0"),
        ]
    );
}

// dry4rust matches an exclusion as a substring of each file's path, so every
// one reaches it as given, after the path it narrows and before the baseline.
#[test]
fn run_passes_each_exclusion_between_the_path_and_the_baseline() {
    // Arrange
    let runner = FakeCommandRunner::new();
    let gate = DryGate::excluding(
        &runner,
        String::from("/repo"),
        vec![
            String::from("/repo/xtask"),
            String::from("/repo/widget/tests"),
        ],
        String::from("/repo/dry4rust-baseline.json"),
        String::from("25"),
    );

    // Act
    let _ = gate.run();

    // Assert
    assert_eq!(
        runner.calls()[0],
        vec![
            String::from("dry4rust"),
            String::from("--path"),
            String::from("/repo"),
            String::from("--exclude"),
            String::from("/repo/xtask"),
            String::from("--exclude"),
            String::from("/repo/widget/tests"),
            String::from("--baseline"),
            String::from("/repo/dry4rust-baseline.json"),
            String::from("--min-nodes"),
            String::from("25"),
            String::from("check"),
            String::from("--max-exact"),
            String::from("0"),
            String::from("--max-near"),
            String::from("0"),
        ]
    );
}

// No exit code at all is a run a signal ended before dry4rust could judge
// anything: it could not run, and says how it ended.
#[test]
fn run_terminated_by_a_signal_reports_it_could_not_run() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(None);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("could not run, terminated by signal"))
    );
}

#[test]
fn run_with_a_tool_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::Launch(LaunchFailure::new(
            "cargo",
            "refused by the fake"
        )))
    );
}

#[test]
fn run_with_a_zero_exit_code_returns_ok() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(result.is_ok());
}

// 1 is dry4rust's own "a ceiling was exceeded", which has to read as
// duplication added rather than as the tool failing to run.
#[test]
fn run_with_exit_code_one_reports_duplication_beyond_the_baseline() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(1));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from(
            "duplication was added beyond /repo/dry4rust-baseline.json"
        ))
    );
}

// 2 is a configuration dry4rust refused, or a baseline it could not read --
// the tool did not get as far as measuring anything.
#[test]
fn run_with_exit_code_two_reports_the_exit_code() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(2));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("could not run, exit code 2"))
    );
}

#[test]
fn run_with_the_tool_missing_returns_an_install_hint() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(result.is_err_and(|error| error.to_string().contains("cargo install cargo-dry4rust")));
}

#[test]
fn run_with_the_tool_missing_runs_nothing() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let _ = gate(&runner).run();

    // Assert
    assert_eq!(runner.calls(), Vec::<Vec<String>>::new());
}
