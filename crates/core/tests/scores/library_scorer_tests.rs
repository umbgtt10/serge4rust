// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::fake_command_runner::FakeCommandRunner;
use serge4rust::process::launch_failure::LaunchFailure;
use serge4rust::scores::crate_score::CrateScore;
use serge4rust::scores::library_scorer::LibraryScorer;
use serge4rust::scores::score_failure::ScoreFailure;
use serge4rust::scores::score_sheet::ScoreSheet;

const LISTING: &str = "crates/core/src/lib.rs\0crates/core/Cargo.toml\0crates/model/src/model.rs\0";
const SINGLE_LISTING: &str = "core/Cargo.toml\0core/src/lib.rs\0core/tests/all_tests.rs\0";

fn answering_a_single_crate() -> FakeCommandRunner {
    FakeCommandRunner::new().with_replies(&[
        SINGLE_LISTING,
        "",
        r#"{"version":"0.10.0","overall":{"grip_absolute_total":40.1}}"#,
        r#"{"version":"0.14.0","overall":{"total_braintax":163.99}}"#,
    ])
}

fn answering_two_crates() -> FakeCommandRunner {
    FakeCommandRunner::new().with_replies(&[
        LISTING,
        "",
        r#"{"version":"0.10.0","overall":{"grip_absolute_total":107.38}}"#,
        r#"{"version":"0.14.0","overall":{"total_braintax":844.21}}"#,
        r#"{"version":"0.10.0","overall":{"grip_absolute_total":4.05}}"#,
        r#"{"version":"0.14.0","overall":{"total_braintax":27.65}}"#,
    ])
}

fn arguments(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| String::from(*arg)).collect()
}

fn library() -> Vec<String> {
    vec![String::from("core"), String::from("model")]
}

#[test]
fn score_exports_the_staged_library_files_then_scores_each_crate_there() {
    // Arrange
    let runner = answering_two_crates();
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    scorer.score().expect("scored");

    // Assert
    assert_eq!(
        runner.calls()[..4],
        [
            arguments(&["ls-files", "-z", "--", "crates/core", "crates/model"]),
            arguments(&[
                "checkout-index",
                "--force",
                "--prefix=/scratch/",
                "--",
                "crates/core/src/lib.rs",
                "crates/core/Cargo.toml",
                "crates/model/src/model.rs",
            ]),
            arguments(&["grip4rust", "--json", "/scratch/crates/core"]),
            arguments(&["braintax4rust", "--json", "/scratch/crates/core"]),
        ]
    );
    assert_eq!(runner.programs()[..3], ["git", "git", "cargo"]);
}

#[test]
fn score_of_a_failing_braintax_names_its_command_with_what_it_said() {
    // Arrange
    let runner = answering_two_crates().with_capturing_codes(&[Some(0), Some(0), Some(0), Some(1)]);
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        scored.err(),
        Some(ScoreFailure::CommandFailed {
            command: String::from("cargo braintax4rust --json /scratch/crates/core"),
            stderr: String::new(),
        })
    );
}

#[test]
fn score_of_a_failing_tool_names_its_command_with_what_it_said() {
    // Arrange
    let runner = answering_two_crates().with_capturing_codes(&[Some(0), Some(0), Some(1)]);
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        scored.err(),
        Some(ScoreFailure::CommandFailed {
            command: String::from("cargo grip4rust --json /scratch/crates/core"),
            stderr: String::new(),
        })
    );
}

// The library is the repository's to name: its directory and its crates, the
// listing, the export and the scoring all reading them.
#[test]
fn score_of_a_library_elsewhere_lists_and_scores_its_crates_there() {
    // Arrange
    let runner = FakeCommandRunner::new().with_replies(&[
        "libs/one/src/lib.rs\0",
        "",
        r#"{"version":"0.11.0","overall":{"grip_absolute_total":3.5}}"#,
        r#"{"version":"0.15.0","overall":{"total_braintax":7.0}}"#,
    ]);
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("libs"),
        vec![String::from("one")],
    );

    // Act
    let scored = scorer.score().map(|sheet| sheet.render());

    // Assert
    assert_eq!(
        runner.calls(),
        [
            arguments(&["ls-files", "-z", "--", "libs/one"]),
            arguments(&[
                "checkout-index",
                "--force",
                "--prefix=/scratch/",
                "--",
                "libs/one/src/lib.rs",
            ]),
            arguments(&["grip4rust", "--json", "/scratch/libs/one"]),
            arguments(&["braintax4rust", "--json", "/scratch/libs/one"]),
        ]
    );
    assert_eq!(
        scored,
        Ok(String::from(
            "Grip / braintax, libs/ (cargo-grip4rust 0.11.0, cargo-braintax4rust 0.15.0):\n  one                 3.50 /     7.00  0.5000\n  total               3.50 /     7.00  0.5000"
        ))
    );
}

#[test]
fn score_of_a_runner_that_cannot_launch_fails_with_the_launch() {
    // Arrange
    let runner = FakeCommandRunner::new().with_launch_failure();
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        scored.err(),
        Some(ScoreFailure::Launch(LaunchFailure::new(
            "git",
            "refused by the fake"
        )))
    );
}

// A library of one crate whose directory sits at the repository's root: what
// the index holds under that directory is exported, and the crate is scored
// there.
#[test]
fn score_of_a_single_crate_exports_its_staged_files_then_scores_it_there() {
    // Arrange
    let runner = answering_a_single_crate();
    let scorer =
        LibraryScorer::single_crate(&runner, String::from("/scratch"), String::from("core"));

    // Act
    scorer.score().expect("scored");

    // Assert
    assert_eq!(
        runner.calls(),
        [
            arguments(&["ls-files", "-z", "--", "core"]),
            arguments(&[
                "checkout-index",
                "--force",
                "--prefix=/scratch/",
                "--",
                "core/Cargo.toml",
                "core/src/lib.rs",
                "core/tests/all_tests.rs",
            ]),
            arguments(&["grip4rust", "--json", "/scratch/core"]),
            arguments(&["braintax4rust", "--json", "/scratch/core"]),
        ]
    );
    assert_eq!(runner.programs(), ["git", "git", "cargo", "cargo"]);
}

#[test]
fn score_of_a_single_crate_scores_it_as_staged_without_a_total() {
    // Arrange
    let runner = answering_a_single_crate();
    let scorer =
        LibraryScorer::single_crate(&runner, String::from("/scratch"), String::from("core"));

    // Act
    let scored = scorer.score().map(|sheet| sheet.render());

    // Assert
    let expected = ScoreSheet::without_total(
        String::from("core"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![CrateScore {
            name: String::from("core"),
            grip: 40.1,
            braintax: 163.99,
        }],
    );
    assert_eq!(scored, Ok(expected.render()));
}

#[test]
fn score_of_a_single_crate_with_no_source_staged_fails_naming_its_directory() {
    // Arrange
    let runner = FakeCommandRunner::new()
        .with_replies(&["core/Cargo.toml\0core/src/NOTES.md\0core/tests/all_tests.rs\0"]);
    let scorer =
        LibraryScorer::single_crate(&runner, String::from("/scratch"), String::from("core"));

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        scored.err(),
        Some(ScoreFailure::NoSource {
            directory: String::from("core")
        })
    );
    assert_eq!(runner.calls().len(), 1);
}

// A library that could not be exported is not scored at all: what the scratch
// directory holds would not be what is staged.
#[test]
fn score_of_an_export_that_fails_names_it_and_scores_nothing() {
    // Arrange
    let runner = answering_two_crates().with_capturing_codes(&[Some(0), Some(1)]);
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        (scored.err(), runner.calls().len()),
        (
            Some(ScoreFailure::CommandFailed {
                command: String::from(
                    "git checkout-index --force --prefix=/scratch/ -- crates/core/src/lib.rs crates/core/Cargo.toml crates/model/src/model.rs"
                ),
                stderr: String::new(),
            }),
            2
        )
    );
}

#[test]
fn score_scores_each_library_crate_as_staged() {
    // Arrange
    let runner = answering_two_crates();
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score().map(|sheet| sheet.render());

    // Assert
    let expected = ScoreSheet::new(
        String::from("crates"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![
            CrateScore {
                name: String::from("core"),
                grip: 107.38,
                braintax: 844.21,
            },
            CrateScore {
                name: String::from("model"),
                grip: 4.05,
                braintax: 27.65,
            },
        ],
    );
    assert_eq!(scored, Ok(expected.render()));
}

#[test]
fn score_with_no_library_crate_staged_fails_saying_so() {
    // Arrange
    let runner = FakeCommandRunner::new().with_replies(&[""]);
    let scorer = LibraryScorer::new(
        &runner,
        String::from("/scratch"),
        String::from("crates"),
        library(),
    );

    // Act
    let scored = scorer.score();

    // Assert
    assert_eq!(
        scored.err(),
        Some(ScoreFailure::NoCrates {
            directory: String::from("crates"),
        })
    );
}
