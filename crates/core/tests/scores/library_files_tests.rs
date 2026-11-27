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
