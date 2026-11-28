// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::process::command_runner::CommandRunner;
use serge4rust::process::directory_runner::DirectoryRunner;
use serge4rust::process::system_command_runner::SystemCommandRunner;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::path::Path;
use std::path::PathBuf;
use std::process::id;

// A cargo alias defined only where a test defines it -- through the
// environment, or in one directory's cargo configuration: the probe runs
// `cargo version` where the definition reaches cargo, and is no command where
// it does not -- the same on every platform the gates run on.
const PROBE: &str = "fourrustprobe";

fn probe_alias() -> Vec<(String, String)> {
    vec![(
        String::from("CARGO_ALIAS_FOURRUSTPROBE"),
        String::from("version"),
    )]
}

// A directory whose own cargo configuration defines the probe: run there, it
// is `cargo version`, and in a directory beside it, no command.
fn probing(name: &str) -> PathBuf {
    let directory = scratch(name);
    create_dir_all(directory.join(".cargo")).expect("failed to create .cargo");
    write(
        directory.join(".cargo").join("config.toml"),
        format!("[alias]\n{PROBE} = \"version\"\n"),
    )
    .expect("failed to write the probe's configuration");
    directory
}

// Under the target directory rather than the platform's temp directory: a
// cargo started there finds this repository's rust-toolchain.toml above it, so
// it is the pinned one whether or not the machine has a default. Named after
// the test and the process, and cleared first, so a directory a failed run
// left is not mistaken for this test's.
fn scratch(name: &str) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("system-command-runner-tests-{name}-{}", id()));
    remove_dir_all(&directory).ok();
    create_dir_all(&directory).expect("failed to create the test's directory");
    directory
}

// Default is new: a runner that hands its processes no variable of its own.
#[test]
fn default_runs_the_program_with_no_environment_of_its_own() {
    // Arrange
    let args = vec![String::from(PROBE)];

    // Act
    let outcome = SystemCommandRunner::default()
        .run_capturing("cargo", &args)
        .expect("cargo runs");

    // Assert
    assert_ne!(outcome.exit_code(), Some(0));
}

#[test]
fn is_available_for_a_binary_on_the_path_returns_true() {
    // Arrange
    let runner = SystemCommandRunner::new();

    // Act
    let available = runner.is_available("cargo");

    // Assert
    assert!(available, "cargo runs this test, so it is on the PATH");
}

#[test]
fn is_available_for_a_binary_that_does_not_exist_returns_false() {
    // Arrange
    let runner = SystemCommandRunner::new();

    // Act
    let available = runner.is_available("cargo-no-such-subcommand-4rust");

    // Assert
    assert!(!available);
}

#[test]
fn run_capturing_a_program_that_does_not_exist_returns_a_launch_error() {
    // Arrange
    let runner = SystemCommandRunner::new();

    // Act
    let result = runner.run_capturing("no-such-program-4rust", &[]);

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().starts_with("failed to launch")),
        "a missing program is a launch failure, not an exit code"
    );
}

#[test]
fn run_capturing_a_succeeding_command_returns_its_stdout_and_zero() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let args = vec![String::from("--version")];

    // Act
    let outcome = runner.run_capturing("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(outcome.exit_code(), Some(0));
    assert!(outcome.stdout().starts_with("cargo "));
}

#[test]
fn run_capturing_with_an_environment_hands_it_to_the_program() {
    // Arrange
    let runner = SystemCommandRunner::with_environment(probe_alias());
    let args = vec![String::from(PROBE)];

    // Act
    let outcome = runner.run_capturing("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(outcome.exit_code(), Some(0));
    assert!(outcome.stdout().starts_with("cargo "));
}

#[test]
fn run_capturing_without_that_environment_leaves_the_alias_undefined() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let args = vec![String::from(PROBE)];

    // Act
    let outcome = runner.run_capturing("cargo", &args).expect("cargo runs");

    // Assert
    assert_ne!(outcome.exit_code(), Some(0));
}

#[test]
fn run_streaming_a_program_that_does_not_exist_returns_a_launch_error() {
    // Arrange
    let runner = SystemCommandRunner::new();

    // Act
    let result = runner.run_streaming("no-such-program-4rust", &[]);

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().starts_with("failed to launch")),
        "a missing program is a launch failure, not an exit code"
    );
}

#[test]
fn run_streaming_a_succeeding_command_returns_zero() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let args = vec![String::from("--version")];

    // Act
    let code = runner.run_streaming("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
}

#[test]
fn run_streaming_in_a_directory_runs_the_program_there() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let directory = probing("there");
    let args = vec![String::from(PROBE)];

    // Act
    let code = runner
        .run_streaming_in(&directory.to_string_lossy(), "cargo", &args)
        .expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
    remove_dir_all(&directory).ok();
}

// A program cannot start in a directory that is not there: it never ran, so
// there is no exit code to judge.
#[test]
fn run_streaming_in_a_directory_that_does_not_exist_returns_a_launch_error() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let parent = scratch("missing");
    let missing = parent.join("no-such-directory");
    let args = vec![String::from("--version")];

    // Act
    let result = runner.run_streaming_in(&missing.to_string_lossy(), "cargo", &args);

    // Assert
    assert!(
        result.is_err_and(|error| error.to_string().starts_with("failed to launch cargo")),
        "a missing directory is a launch failure, not an exit code"
    );
    remove_dir_all(&parent).ok();
}

// The control for the first: beside the directory that defines the probe, and
// under the same configuration above it, the probe is no command.
#[test]
fn run_streaming_in_a_directory_without_the_probe_leaves_it_undefined() {
    // Arrange
    let runner = SystemCommandRunner::new();
    let directory = scratch("elsewhere");
    let args = vec![String::from(PROBE)];

    // Act
    let code = runner
        .run_streaming_in(&directory.to_string_lossy(), "cargo", &args)
        .expect("cargo runs");

    // Assert
    assert_ne!(code, Some(0));
    remove_dir_all(&directory).ok();
}

#[test]
fn run_streaming_in_with_an_environment_hands_it_to_the_program() {
    // Arrange
    let runner = SystemCommandRunner::with_environment(probe_alias());
    let directory = scratch("environment");
    let args = vec![String::from(PROBE)];

    // Act
    let code = runner
        .run_streaming_in(&directory.to_string_lossy(), "cargo", &args)
        .expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
    remove_dir_all(&directory).ok();
}

#[test]
fn run_streaming_with_an_environment_hands_it_to_the_program() {
    // Arrange
    let runner = SystemCommandRunner::with_environment(probe_alias());
    let args = vec![String::from(PROBE)];

    // Act
    let code = runner.run_streaming("cargo", &args).expect("cargo runs");

    // Assert
    assert_eq!(code, Some(0));
}
