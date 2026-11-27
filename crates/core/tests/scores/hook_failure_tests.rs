// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

// Said as every repository's main.rs has said them, so a hook moved onto the
// library fails in the same words.

use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::score_failure::ScoreFailure;

#[test]
fn from_a_score_failure_wraps_it() {
    // Arrange
    let scoring = ScoreFailure::NoCrates {
        directory: String::from("crates"),
    };

    // Act
    let failure = HookFailure::from(scoring.clone());

    // Assert
    assert_eq!(failure, HookFailure::Score(scoring));
}

#[test]
fn to_string_of_a_failed_scoring_is_the_scorings() {
    // Arrange
    let failure = HookFailure::Score(ScoreFailure::NoCrates {
        directory: String::from("crates"),
    });

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(shown, "no crate under crates/ has a staged source file");
}

#[test]
fn to_string_of_a_message_file_unread_names_it_and_why() {
    // Arrange
    let failure = HookFailure::Read {
        path: String::from(".git/COMMIT_EDITMSG"),
        reason: String::from("No such file or directory (os error 2)"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not read .git/COMMIT_EDITMSG: No such file or directory (os error 2)"
    );
}

#[test]
fn to_string_of_a_message_file_unwritten_names_it_and_why() {
    // Arrange
    let failure = HookFailure::Write {
        path: String::from(".git/COMMIT_EDITMSG"),
        reason: String::from("Permission denied (os error 13)"),
    };

    // Act
    let shown = failure.to_string();

    // Assert
    assert_eq!(
        shown,
        "could not write .git/COMMIT_EDITMSG: Permission denied (os error 13)"
    );
}
