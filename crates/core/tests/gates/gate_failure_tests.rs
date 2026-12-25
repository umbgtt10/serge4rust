// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Each way a gate fails, said exactly as the run has always said it, so typing
// the failures changed what a test can match and not what a reader sees.

use serge4rust::crap::report_failure::ReportFailure;
use serge4rust::gates::boundary::source_read_failure::SourceReadFailure;
use serge4rust::gates::gate_failure::GateFailure;
use serge4rust::process::launch_failure::LaunchFailure;
use std::path::PathBuf;

#[test]
fn from_a_launch_failure_wraps_it() {
    // Arrange
    let launch = LaunchFailure::new("cargo", "denied");

    // Act
    let failure = GateFailure::from(launch.clone());

    // Assert
    assert_eq!(failure, GateFailure::Launch(launch));
}

// What a technology-free package was found to reach, one finding a line, in
// the order the gate found them: its manifest, its root, then its files.
#[test]
fn to_string_of_a_breached_boundary_puts_each_finding_on_its_line() {
    // Arrange
    let failure = GateFailure::Breached {
        findings: vec![
            String::from("widget depends on walkdir, which its rule does not allow"),
            String::from("/w/widget/src/a.rs uses std::fs"),
        ],
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "widget depends on walkdir, which its rule does not allow\n/w/widget/src/a.rs uses std::fs"
    );
}

#[test]
fn to_string_of_a_broken_rule_says_so() {
    // Arrange & Act
    let shown = GateFailure::RuleBroken.to_string();

    // Assert
    assert_eq!(shown, "a house coding rule was broken");
}

#[test]
fn to_string_of_a_dag_broken_names_the_baseline() {
    // Arrange
    let failure = GateFailure::Entangled {
        baseline: String::from("mudball4rust-baseline.json"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "the dependency DAG was broken, or a figure rose, beyond mudball4rust-baseline.json"
    );
}

#[test]
fn to_string_of_a_failure_to_launch_is_the_launch_failures() {
    // Arrange
    let failure = GateFailure::Launch(LaunchFailure::new("cargo", "denied"));

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "failed to launch cargo: denied");
}

#[test]
fn to_string_of_a_file_above_the_ceiling_names_the_ceiling() {
    // Arrange
    let failure = GateFailure::AboveCeiling {
        ceiling: String::from("5"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "a file is at or above the ceiling of 5");
}

#[test]
fn to_string_of_a_knotted_body_names_the_baseline() {
    // Arrange
    let failure = GateFailure::Knotted {
        baseline: String::from("octopus4rust-baseline.json"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "a body's crossings or knot reached its threshold, or rose, beyond octopus4rust-baseline.json"
    );
}

#[test]
fn to_string_of_a_missing_tool_says_how_to_install_it() {
    // Arrange
    let failure = GateFailure::NotInstalled {
        binary: String::from("cargo-twin4rust"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "cargo-twin4rust is not installed -- run: cargo install cargo-twin4rust"
    );
}

#[test]
fn to_string_of_a_package_not_in_the_workspace_names_it() {
    // Arrange & Act
    let shown = GateFailure::NotInWorkspace {
        package: String::from("widget"),
    }
    .to_string();

    // Assert
    assert_eq!(shown, "widget is not in the workspace");
}

// A gate of a repository's own, which no other repository runs, fails in its
// own words, said as it gives them.
#[test]
fn to_string_of_a_repositorys_own_failure_is_its_reason() {
    // Arrange
    let failure = GateFailure::Own {
        reason: String::from("the smoke run failed, exit code 1"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "the smoke run failed, exit code 1");
}

#[test]
fn to_string_of_a_scan_that_saw_nothing_names_the_package() {
    // Arrange & Act
    let shown = GateFailure::NothingScanned {
        package: String::from("widget"),
    }
    .to_string();

    // Assert
    assert_eq!(shown, "no source file of widget was scanned");
}

#[test]
fn to_string_of_a_source_unread_is_the_read_failures() {
    // Arrange
    let failure = GateFailure::SourceUnreadable(SourceReadFailure {
        path: PathBuf::from("/w/widget/src"),
        reason: String::from("No such file or directory"),
    });

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not read /w/widget/src: No such file or directory"
    );
}

// A process a signal ended has no exit code at all, and says so in words
// rather than as an absent value.
#[test]
fn to_string_of_a_tool_that_a_signal_ended_says_it_was_terminated() {
    // Arrange
    let failure = GateFailure::CouldNotRun { exit_code: None };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "could not run, terminated by signal");
}

#[test]
fn to_string_of_a_tool_that_could_not_run_names_its_exit_code() {
    // Arrange
    let failure = GateFailure::CouldNotRun {
        exit_code: Some(101),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "could not run, exit code 101");
}

#[test]
fn to_string_of_added_duplication_names_the_baseline() {
    // Arrange
    let failure = GateFailure::DuplicationAdded {
        baseline: String::from("dry4rust-baseline.json"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "duplication was added beyond dry4rust-baseline.json");
}

#[test]
fn to_string_of_an_unparsable_source_names_the_file_and_why() {
    // Arrange
    let failure = GateFailure::Unparsable {
        file: String::from("/w/widget/src/broken.rs"),
        reason: String::from("expected identifier"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not parse /w/widget/src/broken.rs: expected identifier"
    );
}

#[test]
fn to_string_of_an_unread_report_carries_what_the_tool_left() {
    // Arrange
    let failure = GateFailure::Unreported {
        failure: ReportFailure::NotFound,
        exit_code: Some(101),
        stderr: String::from("error: cargo llvm-cov failed"),
        stdout_tail: String::from("line 1\nline 2"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not find a JSON report in crap4rust's output (exit code 101)\n\
         stderr: error: cargo llvm-cov failed\nstdout tail:\nline 1\nline 2"
    );
}

#[test]
fn to_string_of_an_unread_report_from_a_run_a_signal_ended_says_it_was_terminated() {
    // Arrange
    let failure = GateFailure::Unreported {
        failure: ReportFailure::NotFound,
        exit_code: None,
        stderr: String::new(),
        stdout_tail: String::from("line 1"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not find a JSON report in crap4rust's output (terminated by signal)\n\
         stderr: \nstdout tail:\nline 1"
    );
}

#[test]
fn to_string_of_an_unused_or_misplaced_dependency_says_so() {
    // Arrange & Act
    let shown = GateFailure::UnusedDependency.to_string();

    // Assert
    assert_eq!(shown, "an unused or misplaced dependency");
}

// Singular when there is one: the reason is the gate's failure line, and "1
// crappy functions detected" reads as a bug in the gate rather than as a
// finding about the code.
#[test]
fn to_string_of_crappy_functions_agrees_with_their_number() {
    // Arrange
    let one = GateFailure::Crappy { count: 1 };
    let three = GateFailure::Crappy { count: 3 };

    // Act
    let shown = [one.to_string(), three.to_string()];

    // Assert
    assert_eq!(
        shown,
        [
            String::from("1 crappy function detected"),
            String::from("3 crappy functions detected")
        ]
    );
}

// An exception cargo-shear would honour, with no reason given for it, names
// its owner and its crate, each once, in the order they were found.
#[test]
fn to_string_of_exceptions_without_a_reason_names_each() {
    // Arrange
    let failure = GateFailure::UnexplainedIgnores {
        ignores: vec![
            String::from("widget: proc-macro2"),
            String::from("workspace: anyhow"),
        ],
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "cargo-shear ignores without a reason: widget: proc-macro2, workspace: anyhow"
    );
}

#[test]
fn to_string_of_rejected_dependencies_names_the_checks() {
    // Arrange
    let failure = GateFailure::Rejected {
        checks: String::from("advisories, licenses"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "cargo-deny rejected: advisories, licenses");
}

#[test]
fn to_string_of_sources_without_a_mirror_says_so() {
    // Arrange & Act
    let shown = GateFailure::Unmirrored.to_string();

    // Assert
    assert_eq!(shown, "source files without a mirrored test");
}

#[test]
fn to_string_of_uncovered_code_names_the_scope_and_why_it_matters() {
    // Arrange
    let failure = GateFailure::Uncovered {
        scope: String::from("the conformance tier alone"),
        subject: String::from("widget"),
        reason: Some(String::from("every line is one the specification asks for")),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "the conformance tier alone leaves lines, regions or functions of widget uncovered -- every line is one the specification asks for"
    );
}

#[test]
fn to_string_of_uncovered_code_without_a_reason_names_the_scope_and_the_subject() {
    // Arrange
    let failure = GateFailure::Uncovered {
        scope: String::from("every tier"),
        subject: String::from("widget"),
        reason: None,
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "every tier leaves lines, regions or functions of widget uncovered"
    );
}

#[test]
fn to_string_of_unreadable_metadata_carries_why() {
    // Arrange
    let failure = GateFailure::MetadataUnreadable {
        reason: String::from("expected value at line 1 column 1"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not read cargo metadata: expected value at line 1 column 1"
    );
}
