// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::process::process_end::ProcessEnd;

#[test]
fn to_string_of_an_exit_code_names_it() {
    // Arrange
    let end = ProcessEnd { exit_code: Some(2) };

    // Act
    let shown = end.to_string();

    // Assert
    assert_eq!(shown, "exit code 2");
}

// A process a signal ended has no exit code at all, which is said in words
// rather than shown as an absent value.
#[test]
fn to_string_of_no_exit_code_says_a_signal_terminated_the_process() {
    // Arrange
    let end = ProcessEnd { exit_code: None };

    // Act
    let shown = end.to_string();

    // Assert
    assert_eq!(shown, "terminated by signal");
}
