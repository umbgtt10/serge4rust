// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::scores::scratch_directory::ScratchDirectory;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::read_dir;
use std::fs::remove_dir_all;
use std::fs::write;
use std::path::PathBuf;
use std::process::id;

// Under the platform's own temp directory, named after the test and the
// process: these tests share one process, where their names differ, and a run
// beside them has its own id. Cleared first, so a directory a failed run left
// under the same name is not mistaken for this test's.
fn base(name: &str) -> PathBuf {
    let base = temp_dir().join(format!("scratch-directory-tests-{name}-{}", id()));
    remove_dir_all(&base).ok();
    base
}

#[test]
fn path_names_the_process_under_the_base() {
    // Arrange
    let scratch = ScratchDirectory::new(PathBuf::from("base"), 42);

    // Act
    let path = scratch.path();

    // Assert
    assert_eq!(
        path,
        PathBuf::from("base")
            .join("xtask-grip-braintax-42")
            .to_string_lossy()
    );
}

#[test]
fn remove_deletes_the_directory_with_what_was_exported_into_it() {
    // Arrange
    let base = base("exported");
    let exported = base.join("xtask-grip-braintax-7").join("crates");
    create_dir_all(&exported).expect("failed to create the scratch directory");
    write(exported.join("lib.rs"), "pub mod gates;").expect("failed to export a file");
    let scratch = ScratchDirectory::new(base.clone(), 7);

    // Act
    scratch.remove();

    // Assert
    assert!(!base.join("xtask-grip-braintax-7").exists());
    assert!(base.is_dir(), "only the scratch directory goes");
    remove_dir_all(&base).ok();
}

// A scoring that failed before it exported anything leaves no directory to
// remove, and that is no failure of its own.
#[test]
fn remove_of_a_directory_never_made_leaves_the_base_as_it_was() {
    // Arrange
    let base = base("never-made");
    create_dir_all(&base).expect("failed to create the base");
    let scratch = ScratchDirectory::new(base.clone(), 7);

    // Act
    scratch.remove();

    // Assert
    assert_eq!(read_dir(&base).expect("the base is still there").count(), 0);
    remove_dir_all(&base).ok();
}
