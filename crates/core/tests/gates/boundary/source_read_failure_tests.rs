// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::boundary::source_read_failure::SourceReadFailure;
use std::path::PathBuf;

#[test]
fn to_string_names_the_path_and_the_reason() {
    // Arrange
    let failure = SourceReadFailure {
        path: PathBuf::from("/w/widget/src"),
        reason: String::from("No such file or directory"),
    };

    // Act
    let text = failure.to_string();

    // Assert
    assert_eq!(
        text,
        "could not read /w/widget/src: No such file or directory"
    );
}
