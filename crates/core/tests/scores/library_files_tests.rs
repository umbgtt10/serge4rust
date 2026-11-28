// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::scores::library_files::LibraryFiles;

const DIRECTORY: &str = "crates";
const LIBRARY: [&str; 2] = ["core", "model"];

fn listing(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| String::from(*path)).collect()
}

#[test]
fn crates_of_a_listing_leaves_out_a_crate_with_no_source_file() {
    // Arrange
    let files = listing(&[
        "crates/core/src/lib.rs",
        "crates/model/Cargo.toml",
        "crates/model/tests/all_tests.rs",
    ]);

    // Act
    let crates = LibraryFiles::crates(DIRECTORY, &LIBRARY, &files);

    // Assert
    assert_eq!(crates, ["core"]);
}

#[test]
fn crates_of_a_listing_names_each_crate_with_a_source_file_once_in_the_library_order() {
    // Arrange
    let files = listing(&[
        "crates/model/src/model.rs",
        "crates/core/Cargo.toml",
        "crates/core/src/lib.rs",
        "crates/core/src/registry.rs",
        "crates/model/tests/model_tests.rs",
    ]);

    // Act
    let crates = LibraryFiles::crates(DIRECTORY, &LIBRARY, &files);

    // Assert
    assert_eq!(crates, ["core", "model"]);
}

#[test]
fn crates_of_a_listing_reads_only_the_library_crates() {
    // Arrange
    let files = listing(&[
        "harness/core-harness/src/lib.rs",
        "harness/scenarios/src/lib.rs",
        "harness/fixtures/src/lib.rs",
        "core/src/lib.rs",
        "crates/model/src/lib.rs",
    ]);

    // Act
    let crates = LibraryFiles::crates(DIRECTORY, &LIBRARY, &files);

    // Assert
    assert_eq!(crates, ["model"]);
}

#[test]
fn crates_of_a_listing_with_no_source_is_empty() {
    // Arrange
    let files = listing(&["crates/core/Cargo.toml", "crates/model/README.md"]);

    // Act
    let crates = LibraryFiles::crates(DIRECTORY, &LIBRARY, &files);

    // Assert
    assert!(crates.is_empty(), "{crates:?}");
}

#[test]
fn holds_source_of_a_listing_with_a_source_file_under_the_directory_is_true() {
    // Arrange
    let files = listing(&["core/Cargo.toml", "core/src/lib.rs", "cli/src/main.rs"]);

    // Act
    let holds = LibraryFiles::holds_source("core", &files);

    // Assert
    assert!(holds);
}

// A manifest, a test or a note is no source to score, and neither is another
// directory's source.
#[test]
fn holds_source_of_a_listing_without_a_source_file_under_the_directory_is_false() {
    // Arrange
    let files = listing(&[
        "core/Cargo.toml",
        "core/src/NOTES.md",
        "core/tests/all_tests.rs",
        "cli/src/main.rs",
    ]);

    // Act
    let holds = LibraryFiles::holds_source("core", &files);

    // Assert
    assert!(!holds);
}
