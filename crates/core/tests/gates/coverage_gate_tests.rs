// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::gates::coverage_gate::CoverageGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;

const REASON: &str = "every line is one the specification asks for";

fn every_tier(runner: &FakeCommandRunner) -> CoverageGate<'_> {
    CoverageGate::new(
        runner,
        String::from("Cargo.toml"),
        vec![String::from("widget"), String::from("widget-harness")],
        None,
        String::from("widget"),
        Some(String::from(REASON)),
    )
}

fn one_tier(runner: &FakeCommandRunner) -> CoverageGate<'_> {
    CoverageGate::new(
        runner,
        String::from("Cargo.toml"),
        vec![String::from("widget"), String::from("widget-harness")],
        Some(String::from("conformance")),
        String::from("widget"),
        Some(String::from(REASON)),
    )
}

#[test]
fn label_of_every_tier_names_it() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = every_tier(&runner).label();

    // Assert
    assert_eq!(label, "Coverage, every tier");
}

#[test]
fn label_of_one_tier_names_it_alone() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let label = one_tier(&runner).label();

    // Assert
    assert_eq!(label, "Coverage, the conformance tier alone");
}

#[test]
fn run_asks_llvm_cov_to_fail_on_any_line_region_or_function_left_uncovered() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = every_tier(&runner).run();

    // Assert
    assert_eq!(
        runner.programs(),
        vec![String::from("cargo"), String::from("cargo")]
    );
    assert_eq!(
        runner.calls()[1],
        [
            "llvm-cov",
            "--manifest-path",
            "Cargo.toml",
            "--package",
            "widget",
            "--package",
            "widget-harness",
            "--summary-only",
            "--fail-uncovered-lines",
            "0",
            "--fail-uncovered-regions",
            "0",
            "--fail-uncovered-functions",
            "0",
        ]
        .map(String::from)
    );
}

// cargo-llvm-cov merges every test binary it finds under its target
// directory into the report. Binaries another compiler left there -- before a
// toolchain change -- count a file's regions twice and report lines no test
// misses as missed; they are removed before anything is measured.
#[test]
fn run_clears_the_coverage_data_before_it_measures() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = every_tier(&runner).run();

    // Assert
    assert_eq!(
        (runner.calls()[0].clone(), runner.calls().len()),
        (
            ["llvm-cov", "clean", "--manifest-path", "Cargo.toml"]
                .map(String::from)
                .to_vec(),
            2
        )
    );
}

#[test]
fn run_of_one_tier_runs_its_tests_alone() {
    // Arrange
    let runner = FakeCommandRunner::new();

    // Act
    let _ = one_tier(&runner).run();

    // Assert
    let args = &runner.calls()[1];
    assert_eq!(
        args[args.len() - 2..],
        [String::from("--"), String::from("conformance::")]
    );
}

// A second coverage gate of the same stage measures on the build the first
// left, made by the same compiler after the first had cleared what another
// left: clearing it again would only make cargo build every dependency anew.
#[test]
fn run_reusing_the_build_measures_without_clearing_it_first() {
    // Arrange
    let runner = FakeCommandRunner::new();
    let gate = CoverageGate::reusing_build(
        &runner,
        String::from("Cargo.toml"),
        vec![String::from("widget")],
        Some(String::from("conformance")),
        String::from("widget"),
        Some(String::from(REASON)),
    );

    // Act
    let _ = gate.run();

    // Assert
    assert_eq!(
        runner.calls(),
        vec![
            [
                "llvm-cov",
                "--manifest-path",
                "Cargo.toml",
                "--package",
                "widget",
                "--summary-only",
                "--fail-uncovered-lines",
                "0",
                "--fail-uncovered-regions",
                "0",
                "--fail-uncovered-functions",
                "0",
                "--",
                "conformance::",
            ]
            .map(String::from)
            .to_vec()
        ]
    );
}

#[test]
fn run_with_a_clean_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();

    // Act
    let result = every_tier(&runner).run();

    // Assert
    assert_eq!(
        (result, runner.calls().len()),
        (
            Err(GateFailure::Launch(LaunchFailure::new(
                "cargo",
                "refused by the fake"
            ))),
            1
        )
    );
}

// A clean that fails leaves the old data where the report would read it, so
// nothing is measured: the gate could not run.
#[test]
fn run_with_a_clean_that_fails_reports_it_could_not_run_and_measures_nothing() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_codes(&[Some(1)]);

    // Act
    let result = every_tier(&runner).run();

    // Assert
    assert_eq!(
        (result.clone(), runner.calls().len()),
        (Err(GateFailure::CouldNotRun { exit_code: Some(1) }), 1)
    );
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from("could not run, exit code Some(1)"))
    );
}

// What is uncovered, and why it matters, are the repository's words: one
// without a reason to give names what it measures and stops there.
#[test]
fn run_with_a_non_zero_exit_code_and_no_reason_names_the_subject_alone() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_codes(&[Some(0), Some(1)]);
    let gate = CoverageGate::new(
        &runner,
        String::from("Cargo.toml"),
        vec![String::from("widget")],
        None,
        String::from("widget"),
        None,
    );

    // Act
    let result = gate.run();

    // Assert
    assert_eq!(
        result.map_err(|failure| failure.to_string()),
        Err(String::from(
            "every tier leaves lines, regions or functions of widget uncovered"
        ))
    );
}

#[test]
fn run_with_a_non_zero_exit_code_reports_what_the_tier_leaves_uncovered() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_codes(&[Some(0), Some(1)]);

    // Act
    let result = one_tier(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::Uncovered {
            scope: String::from("the conformance tier alone"),
            subject: String::from("widget"),
            reason: Some(String::from(REASON)),
        })
    );
}

#[test]
fn run_with_a_report_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launches(1);

    // Act
    let result = every_tier(&runner).run();

    // Assert
    assert_eq!(
        (result, runner.calls().len()),
        (
            Err(GateFailure::Launch(LaunchFailure::new(
                "cargo",
                "refused by the fake"
            ))),
            2
        )
    );
}

#[test]
fn run_with_a_zero_exit_code_returns_ok() {
    // Arrange
    let runner = FakeCommandRunner::new().with_streaming_code(Some(0));

    // Act
    let result = every_tier(&runner).run();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn run_without_cargo_llvm_cov_reports_it_not_installed() {
    // Arrange
    let runner = FakeCommandRunner::new().with_available(false);

    // Act
    let result = every_tier(&runner).run();

    // Assert
    assert_eq!(
        result,
        Err(GateFailure::NotInstalled {
            binary: String::from("cargo-llvm-cov"),
        })
    );
}
