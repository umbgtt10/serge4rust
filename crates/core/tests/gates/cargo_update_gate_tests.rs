// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::cargo_update_gate::CargoUpdateGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

fn gate(runner: &FakeCommandRunner) -> CargoUpdateGate<'_> {
    CargoUpdateGate::new(runner, String::from("/repo/Cargo.toml"))
}

#[test]
fn label_names_the_update_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "Update");
}

#[test]
fn run_updates_the_workspace_lock_file() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("update"),
            String::from("--manifest-path"),
            String::from("/repo/Cargo.toml"),
        ]]
    );
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
}

#[test]
fn run_with_a_failing_update_reports_its_exit_code() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(101));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::CouldNotRun {
            exit_code: Some(101)
        })
    );
}

#[test]
fn run_with_an_update_that_cannot_launch_fails_with_the_launch() {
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
