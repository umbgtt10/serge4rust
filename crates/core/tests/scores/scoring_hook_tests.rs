// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::score_failure::ScoreFailure;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::read_to_string;
use std::fs::remove_dir_all;
use std::fs::set_permissions;
use std::fs::write;
use std::path::Path;
use std::path::PathBuf;
use std::process::id;

const BLOCK: &str = "Grip / braintax, crates/ (cargo-grip4rust 0.11.0, cargo-braintax4rust 0.15.0):\n  core                3.50 /     7.00  0.5000\n  total               3.50 /     7.00  0.5000";
const MESSAGE: &str = "Subject\n\nBody.\n\nCo-Authored-By: A <a@b>\n";

fn answering_one_crate() -> FakeCommandRunner {
    FakeCommandRunner::new().with_replies(&[
        "crates/core/src/lib.rs\0",
        "",
        r#"{"version":"0.11.0","overall":{"grip_absolute_total":3.5}}"#,
        r#"{"version":"0.15.0","overall":{"total_braintax":7.0}}"#,
    ])
}

fn hook(runner: &FakeCommandRunner) -> ScoringHook<'_> {
    ScoringHook::new(runner, String::from("crates"), vec![String::from("core")])
}

// A message file of the test's own, in a directory named after the test and
// the process under the platform's temp directory, cleared first.
fn message_file(name: &str) -> PathBuf {
    let directory = temp_dir().join(format!("scoring-hook-tests-{name}-{}", id()));
    remove_dir_all(&directory).ok();
    create_dir_all(&directory).expect("failed to create the test's directory");
    let path = directory.join("COMMIT_EDITMSG");
    write(&path, MESSAGE).expect("failed to write the message file");
    path
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

// The scratch directory is the process's own, under the platform's temp
// directory: what the index holds of the library is exported there, never
// over the working tree.
#[test]
fn run_exports_the_library_into_a_scratch_directory_under_the_temp_dir() {
    // Arrange
    let runner = answering_one_crate();
    let scratch = temp_dir().join(format!("xtask-grip-braintax-{}", id()));

    // Act
    hook(&runner).run(None).expect("scored");

    // Assert
    assert_eq!(
        runner.calls()[1],
        [
            String::from("checkout-index"),
            String::from("--force"),
            format!("--prefix={}/", scratch.to_string_lossy()),
            String::from("--"),
            String::from("crates/core/src/lib.rs"),
        ]
    );
}

// A library of one crate at the repository's root writes the block that names
// its directory, with the crate's row alone.
#[test]
fn run_of_a_single_crate_writes_its_block_in_above_the_trailers() {
    // Arrange
    let runner = FakeCommandRunner::new().with_replies(&[
        "core/src/lib.rs\0",
        "",
        r#"{"version":"0.11.0","overall":{"grip_absolute_total":283.52}}"#,
        r#"{"version":"0.15.0","overall":{"total_braintax":1652.7}}"#,
    ]);
    let path = message_file("single-crate");

    // Act
    let result = ScoringHook::single_crate(&runner, String::from("core")).run(Some(text(&path)));

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        read_to_string(&path).expect("the message file is there"),
        "Subject\n\nBody.\n\nGrip / braintax, core/ (cargo-grip4rust 0.11.0, cargo-braintax4rust 0.15.0):\n  core              283.52 /  1652.70  0.1715\n\nCo-Authored-By: A <a@b>\n"
    );
    assert_eq!(runner.calls()[0][3], "core");
    remove_dir_all(path.parent().expect("in the test's directory")).ok();
}

// A message file git cannot hand over is a hook that cannot do its work: it
// fails naming the file, and git stops the commit.
#[test]
fn run_with_a_message_file_that_cannot_be_read_fails_naming_it() {
    // Arrange
    let runner = answering_one_crate();
    let path = message_file("unread").with_file_name("missing");

    // Act
    let result = hook(&runner).run(Some(text(&path)));

    // Assert
    assert!(
        matches!(&result, Err(HookFailure::Read { path: named, .. }) if named == &text(&path)),
        "{result:?}"
    );
    assert!(result.is_err_and(|failure| {
        failure
            .to_string()
            .starts_with(&format!("could not read {}: ", text(&path)))
    }));
    remove_dir_all(path.parent().expect("in the test's directory")).ok();
}

#[test]
fn run_with_a_message_file_that_cannot_be_written_fails_naming_it() {
    // Arrange
    let runner = answering_one_crate();
    let path = message_file("unwritten");
    let mut permissions = path.metadata().expect("the file is there").permissions();
    permissions.set_readonly(true);
    set_permissions(&path, permissions).expect("failed to make the file read-only");

    // Act
    let result = hook(&runner).run(Some(text(&path)));

    // Assert
    assert!(
        matches!(&result, Err(HookFailure::Write { path: named, .. }) if named == &text(&path)),
        "{result:?}"
    );
    assert_eq!(read_to_string(&path).expect("still readable"), MESSAGE);
    remove_dir_all(path.parent().expect("in the test's directory")).ok();
}

#[test]
fn run_with_a_message_file_writes_the_scores_in_above_its_trailers() {
    // Arrange
    let runner = answering_one_crate();
    let path = message_file("trailers");

    // Act
    let result = hook(&runner).run(Some(text(&path)));

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(
        read_to_string(&path).expect("the message file is there"),
        format!("Subject\n\nBody.\n\n{BLOCK}\n\nCo-Authored-By: A <a@b>\n")
    );
    remove_dir_all(path.parent().expect("in the test's directory")).ok();
}

// A scoring that fails stops the commit before the message is read: the file
// is left as git wrote it.
#[test]
fn run_with_a_scoring_that_fails_leaves_the_message_file_as_it_was() {
    // Arrange
    let runner = FakeCommandRunner::new().with_replies(&[""]);
    let path = message_file("unscored");

    // Act
    let result = hook(&runner).run(Some(text(&path)));

    // Assert
    assert_eq!(
        result,
        Err(HookFailure::Score(ScoreFailure::NoCrates {
            directory: String::from("crates"),
        }))
    );
    assert_eq!(
        read_to_string(&path).expect("the message file is there"),
        MESSAGE
    );
    remove_dir_all(path.parent().expect("in the test's directory")).ok();
}

// Given no message file, the scores are printed, and nothing is written.
#[test]
fn run_without_a_message_file_scores_the_library_and_returns_ok() {
    // Arrange
    let runner = answering_one_crate();

    // Act
    let result = hook(&runner).run(None);

    // Assert
    assert_eq!(result, Ok(()));
    assert_eq!(runner.calls().len(), 4);
}
