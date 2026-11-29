// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::coverage_clear::CoverageClear;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

fn clear(runner: &FakeCommandRunner) -> CoverageClear<'_> {
    CoverageClear::new(runner, String::from("Cargo.toml"))
}

// The whole coverage directory, not `--workspace`'s part of it: that part is
// what the current cargo's layout names, and a binary another layout left
// survives it to be reported.
#[test]
fn run_asks_cargo_llvm_cov_to_remove_the_whole_coverage_directory() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = clear(&runner).run();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![
            ["llvm-cov", "clean", "--manifest-path", "Cargo.toml"]
                .map(String::from)
                .to_vec()
        ]
    );
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
}

#[test]
fn run_with_a_cargo_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();

    // Act
    let result = clear(&runner).run();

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
fn run_with_a_non_zero_exit_code_reports_it_could_not_run() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(1));

    // Act
    let result = clear(&runner).run();

    // Assert
    assert_eq!(result, Err(GateFailure::CouldNotRun { exit_code: Some(1) }));
}

#[test]
fn run_with_a_zero_exit_code_returns_ok() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let result = clear(&runner).run();

    // Assert
    assert_eq!(result, Ok(()));
}

#[test]
fn run_without_cargo_llvm_cov_reports_it_not_installed_and_runs_nothing() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = clear(&runner).run();

    // Assert
    assert_eq!(
        (result, runner.calls().len()),
        (
            Err(GateFailure::NotInstalled {
                binary: String::from("cargo-llvm-cov")
            }),
            0
        )
    );
}
