// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::cargo_subcommand::CargoSubcommand;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

fn subcommand(runner: &FakeCommandRunner) -> CargoSubcommand<'_> {
    CargoSubcommand::new(
        runner,
        "sample4rust",
        String::from("Cargo.toml"),
        vec![String::from("widget"), String::from("widget-model")],
    )
}

#[test]
fn run_of_a_tool_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();

    // Act
    let result = subcommand(&runner).run();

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
fn run_returns_the_tools_exit_code_for_the_gate_to_judge() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(3));

    // Act
    let result = subcommand(&runner).run();

    // Assert
    assert_eq!(result, Ok(Some(3)));
}

#[test]
fn run_streams_the_subcommand_over_the_manifest_and_each_package() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = subcommand(&runner).run();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![
            [
                "sample4rust",
                "--manifest-path",
                "Cargo.toml",
                "--package",
                "widget",
                "--package",
                "widget-model",
            ]
            .map(String::from)
            .to_vec()
        ]
    );
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
}

#[test]
fn run_with_the_tool_missing_names_its_binary_and_runs_nothing() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = subcommand(&runner).run();

    // Assert
    assert_eq!(
        (result, runner.calls().len()),
        (
            Err(GateFailure::NotInstalled {
                binary: String::from("cargo-sample4rust"),
            }),
            0
        )
    );
}
