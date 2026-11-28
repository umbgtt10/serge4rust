// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::boundary::disk_source_files::DiskSourceFiles;
use serge4rust::gates::boundary::source_files::SourceFiles;
use std::env::temp_dir;
use std::fs::create_dir_all;
use std::fs::remove_dir_all;
use std::fs::write;
use std::path::Path;
use std::path::PathBuf;
use std::process::id;

// Under the platform's own temp directory, named after the test and the
// process: these tests share one process, where their names differ, and a run
// beside them has its own id. Cleared first, so a tree a failed run left under
// the same name is not mistaken for this test's.
fn tree(name: &str) -> PathBuf {
    let root = temp_dir().join(format!("disk-source-files-tests-{name}-{}", id()));
    remove_dir_all(&root).ok();
    create_dir_all(&root).expect("failed to create the test's directory");
    root
}

fn write_file(root: &Path, relative_path: &str, contents: &str) {
    let full_path = root.join(relative_path);
    if let Some(parent) = full_path.parent() {
        create_dir_all(parent).expect("failed to create parent dirs");
    }
    write(full_path, contents).expect("failed to write file");
}

#[test]
fn default_reads_a_file_as_new_does() {
    // Arrange
    let root = tree("default");
    write_file(&root, "lib.rs", "pub mod a;");

    // Act
    let files: DiskSourceFiles = Default::default();
    let source = files.read(&root.join("lib.rs"));

    // Assert
    assert_eq!(source, Ok(String::from("pub mod a;")));
    remove_dir_all(&root).ok();
}

#[test]
fn read_of_a_file_on_disk_returns_its_contents() {
    // Arrange
    let root = tree("read");
    write_file(&root, "lib.rs", "pub mod a;");

    // Act
    let source = DiskSourceFiles::new().read(&root.join("lib.rs"));

    // Assert
    assert_eq!(source, Ok(String::from("pub mod a;")));
    remove_dir_all(&root).ok();
}

#[test]
fn read_of_a_file_that_does_not_exist_returns_a_failure_naming_it() {
    // Arrange
    let root = tree("missing-file");
    let missing = root.join("lib.rs");

    // Act
    let source = DiskSourceFiles::new().read(&missing);

    // Assert
    assert_eq!(source.expect_err("missing").path, missing);
    remove_dir_all(&root).ok();
}

#[test]
fn rust_files_of_a_directory_that_does_not_exist_returns_a_failure() {
    // Arrange
    let root = tree("missing-directory");

    // Act
    let files = DiskSourceFiles::new().rust_files(&root.join("src"));

    // Assert
    assert!(files.is_err());
    remove_dir_all(&root).ok();
}

#[test]
fn rust_files_of_a_tree_lists_its_rust_files_recursively_in_path_order() {
    // Arrange
    let root = tree("listing");
    write_file(&root, "z.rs", "");
    write_file(&root, "a/b.rs", "");
    write_file(&root, "readme.md", "");

    // Act
    let files = DiskSourceFiles::new().rust_files(&root).expect("listable");

    // Assert
    assert_eq!(files, vec![root.join("a").join("b.rs"), root.join("z.rs")]);
    remove_dir_all(&root).ok();
}
