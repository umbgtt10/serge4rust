// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::gates::shear_gate::ShearGate;
use serge4rust::process::launch_failure::LaunchFailure;

const NO_EXCEPTIONS: &str = r#"{"packages":[{"name":"widget","metadata":null}],"metadata":null}"#;

fn gate(runner: &FakeCommandRunner) -> ShearGate<'_> {
    ShearGate::new(runner, String::from("/repo/Cargo.toml"))
}

#[test]
fn label_names_the_dependency_gate() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = gate(&runner).label();

    // Assert
    assert_eq!(label, "Dependencies");
}

#[test]
fn run_reads_the_workspace_metadata_then_runs_shear_locked_and_strict() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(NO_EXCEPTIONS);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        runner.calls(),
        vec![
            vec![
                String::from("metadata"),
                String::from("--no-deps"),
                String::from("--format-version"),
                String::from("1"),
                String::from("--manifest-path"),
                String::from("/repo/Cargo.toml"),
            ],
            vec![
                String::from("shear"),
                String::from("--locked"),
                String::from("--deny-warnings"),
                String::from("/repo"),
            ],
        ]
    );
}

#[test]
fn run_with_a_shear_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_stdout(NO_EXCEPTIONS)
        .with_launches(1);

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
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn run_with_an_exception_without_a_reason_names_it_and_runs_no_shear() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout(
        r#"{"packages":[{"name":"widget","metadata":{"cargo-shear":{"ignored":["proc-macro2"]}}}],"metadata":null}"#,
    );

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from(
            "cargo-shear ignores without a reason: widget: proc-macro2"
        ))
    );
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn run_with_exit_code_one_reports_a_dependency_finding() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_stdout(NO_EXCEPTIONS)
        .with_streaming_code(Some(1))
        .with_capturing_code(Some(0));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("an unused or misplaced dependency"))
    );
}

#[test]
fn run_with_exit_code_two_reports_it_could_not_run() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_stdout(NO_EXCEPTIONS)
        .with_streaming_code(Some(2))
        .with_capturing_code(Some(0));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(result, Err(GateFailure::CouldNotRun { exit_code: Some(2) }));
}

#[test]
fn run_with_metadata_failing_reports_its_exit_code_and_runs_no_shear() {
    // Arrange
    let runner = FakeCommandRunner::new().with_capturing_code(Some(101));

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::CouldNotRun {
            exit_code: Some(101)
        })
    );
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn run_with_metadata_unreadable_reports_it_and_runs_no_shear() {
    // Arrange
    let runner = FakeCommandRunner::new().with_stdout("not a cargo metadata document");

    // Act
    let result = gate(&runner).run();

    // Assert
    assert!(
        matches!(&result, Err(failure) if failure.to_string().starts_with("could not read cargo metadata: ")),
        "{result:?}"
    );
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn run_with_the_tool_missing_returns_an_install_hint_and_runs_nothing() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = gate(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::NotInstalled {
            binary: String::from("cargo-shear")
        })
    );
    assert_eq!(runner.calls(), Vec::<Vec<String>>::new());
}
