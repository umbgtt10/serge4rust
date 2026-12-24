// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::gates::mudball_gate::MudballGate;
use serge4rust::process::launch_failure::LaunchFailure;

fn gate(runner: &FakeCommandRunner) -> MudballGate<'_> {
    MudballGate::new(runner, String::from("/repo/Cargo.toml"))
}

#[test]
fn label_names_the_dependency_dag_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "Dependency DAG");
}

#[test]
fn run_checks_the_workspace_of_the_manifest() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = gate(&runner).run();

    // Assert
    assert_eq!(
        runner.calls()[0],
        vec![
            String::from("mudball4rust"),
            String::from("--manifest-path"),
            String::from("/repo/Cargo.toml"),
        ]
    );
}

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

#[test]
fn run_with_exit_code_one_reports_the_exit_code() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(1));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("could not run, exit code 1"))
    );
}

#[test]
fn run_with_exit_code_two_reports_the_dag_broken_beyond_the_baseline() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(2));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::Entangled {
            baseline: String::from("mudball4rust-baseline.json"),
        })
    );
}

#[test]
fn run_with_the_tool_missing_returns_an_install_hint() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(result.is_err_and(|error| {
        error
            .to_string()
            .contains("cargo install cargo-mudball4rust")
    }));
}
