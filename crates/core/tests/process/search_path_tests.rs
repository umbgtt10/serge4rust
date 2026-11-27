// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::process::search_path::SearchPath;
use std::env::consts::EXE_SUFFIX;
use std::env::join_paths;
use std::env::temp_dir;
use std::ffi::OsString;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::path::Path;
use std::path::PathBuf;
use std::process::id;

const PROGRAM: &str = "probe";

// A directory of the test's own under the platform's temp directory, named
// after the test and the process, cleared first.
fn directory(name: &str) -> PathBuf {
    let directory = temp_dir().join(format!("search-path-tests-{name}-{}", id()));
    remove_dir_all(&directory).ok();
    create_dir_all(&directory).expect("failed to create the test's directory");
    directory
}

fn program_in(directory: &Path) -> PathBuf {
    let program = directory.join(format!("{PROGRAM}{EXE_SUFFIX}"));
    write(&program, "").expect("failed to write the program");
    program
}

fn search_path(directories: &[&Path]) -> Option<OsString> {
    Some(join_paths(directories).expect("the directories join into a search path"))
}

#[test]
fn locate_finds_the_program_in_a_directory_of_the_search_path() {
    // Arrange
    let empty = directory("found-empty");
    let holding = directory("found-holding");
    let program = program_in(&holding);
    let search = SearchPath::new(search_path(&[&empty, &holding]));

    // Act
    let located = search.locate(PROGRAM);

    // Assert
    assert_eq!(located, Some(program));
    remove_dir_all(&empty).ok();
    remove_dir_all(&holding).ok();
}

#[test]
fn locate_of_a_program_in_no_directory_of_the_search_path_finds_nothing() {
    // Arrange
    let empty = directory("nowhere");
    let search = SearchPath::new(search_path(&[&empty]));

    // Act
    let located = search.locate(PROGRAM);

    // Assert
    assert_eq!(located, None);
    remove_dir_all(&empty).ok();
}

// A program is a file: a directory that happens to bear its name is passed
// over for the next directory of the search path.
#[test]
fn locate_passes_over_a_directory_named_as_the_program() {
    // Arrange
    let shadowed = directory("shadowed");
    create_dir_all(shadowed.join(format!("{PROGRAM}{EXE_SUFFIX}")))
        .expect("failed to create the directory named as the program");
    let holding = directory("shadowed-holding");
    let program = program_in(&holding);
    let search = SearchPath::new(search_path(&[&shadowed, &holding]));

    // Act
    let located = search.locate(PROGRAM);

    // Assert
    assert_eq!(located, Some(program));
    remove_dir_all(&shadowed).ok();
    remove_dir_all(&holding).ok();
}

#[test]
fn locate_takes_the_first_directory_that_holds_the_program() {
    // Arrange
    let first = directory("first");
    let second = directory("second");
    let program = program_in(&first);
    program_in(&second);
    let search = SearchPath::new(search_path(&[&first, &second]));

    // Act
    let located = search.locate(PROGRAM);

    // Assert
    assert_eq!(located, Some(program));
    remove_dir_all(&first).ok();
    remove_dir_all(&second).ok();
}

// No PATH at all is no program to be found, rather than the current
// directory searched in its place.
#[test]
fn locate_with_no_search_path_finds_nothing() {
    // Arrange
    let search = SearchPath::new(None);

    // Act
    let located = search.locate("cargo");

    // Assert
    assert_eq!(located, None);
}
