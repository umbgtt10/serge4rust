// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::cargo_metadata::CargoMetadata;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

const DOCUMENT: &str = r#"{"packages":[{"name":"widget","dependencies":[]}]}"#;

fn metadata(runner: &FakeCommandRunner) -> CargoMetadata<'_> {
    CargoMetadata::new(runner, String::from("/repo/Cargo.toml"))
}

// Only the workspace's own packages, and the document's first format: what a
// gate reads its members' manifests from, never the dependencies' packages.
#[test]
fn read_asks_cargo_for_the_workspace_without_its_dependencies() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(DOCUMENT);

    // Act
    let _ = metadata(&runner).read();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![vec![
            String::from("metadata"),
            String::from("--no-deps"),
            String::from("--format-version"),
            String::from("1"),
            String::from("--manifest-path"),
            String::from("/repo/Cargo.toml"),
        ]]
    );
    assert_eq!(runner.programs(), vec![String::from("cargo")]);
}

#[test]
fn read_of_a_cargo_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();

    // Act
    let document = metadata(&runner).read();

    // Assert
    assert_eq!(
        document,
        Err(GateFailure::Launch(LaunchFailure::new(
            "cargo",
            "refused by the fake"
        )))
    );
}

// A manifest cargo cannot read is a gate that could not run: nothing it would
// have judged was seen.
#[test]
fn read_of_a_failing_cargo_reports_its_exit_code() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_stdout(DOCUMENT)
        .with_capturing_code(Some(101));

    // Act
    let document = metadata(&runner).read();

    // Assert
    assert_eq!(
        document,
        Err(GateFailure::CouldNotRun {
            exit_code: Some(101)
        })
    );
}

#[test]
fn read_returns_the_document_cargo_printed() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(DOCUMENT);

    // Act
    let document = metadata(&runner).read();

    // Assert
    assert_eq!(document, Ok(String::from(DOCUMENT)));
}
