// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::support::in_memory_source_files::InMemorySourceFiles;
use serge4rust::gates::boundary::boundary_rule::BoundaryRule;
use serge4rust::gates::boundary::crate_root_attributes::CrateRootAttributes;
use serge4rust::gates::boundary::source_read_failure::SourceReadFailure;
use serge4rust::gates::boundary::source_scan::SourceScan;
use serge4rust::gates::gate_failure::GateFailure;
use std::path::PathBuf;

const CLEAN_ROOT: &str =
    "#![no_std]\n#![forbid(unsafe_code)]\n\nextern crate alloc;\n\npub mod a;\n";

fn rule() -> BoundaryRule {
    BoundaryRule {
        package: String::from("widget"),
        allowed_crates: vec![],
        crate_root: PathBuf::from("/w/widget/src/lib.rs"),
        required_attributes: vec![String::from("no_std"), String::from("forbid(unsafe_code)")],
        source_dirs: vec![
            PathBuf::from("/w/widget/src"),
            PathBuf::from("/w/widget/tests"),
        ],
        forbidden_modules: vec![String::from("std::fs")],
        forbidden_macros: vec![String::from("println")],
        forbidden_methods: vec![String::from("exists")],
    }
}

#[test]
fn root_findings_of_a_clean_root_is_empty() {
    // Arrange
    let sources = InMemorySourceFiles::new().with_file("/w/widget/src/lib.rs", CLEAN_ROOT);
    let attributes = CrateRootAttributes::new();
    let scan = SourceScan::new(&sources, &attributes, rule());

    // Act
    let findings = scan.root_findings();

    // Assert
    assert_eq!(findings, Ok(Vec::new()));
}

#[test]
fn root_findings_of_a_root_without_its_attributes_names_each_missing() {
    // Arrange
    let sources = InMemorySourceFiles::new().with_file("/w/widget/src/lib.rs", "pub mod a;\n");
    let attributes = CrateRootAttributes::new();
    let scan = SourceScan::new(&sources, &attributes, rule());

    // Act
    let findings = scan.root_findings();

    // Assert
    assert_eq!(
        findings,
        Ok(vec![
            String::from("/w/widget/src/lib.rs does not carry #![no_std]"),
            String::from("/w/widget/src/lib.rs does not carry #![forbid(unsafe_code)]"),
        ])
    );
}

#[test]
fn source_findings_of_a_directory_that_cannot_be_listed_fails_naming_it() {
    // Arrange
    let sources = InMemorySourceFiles::new().with_file("/w/widget/src/lib.rs", CLEAN_ROOT);
    let attributes = CrateRootAttributes::new();
    let scan = SourceScan::new(&sources, &attributes, rule());

    // Act
    let findings = scan.source_findings();

    // Assert
    assert_eq!(
        findings,
        Err(GateFailure::SourceUnreadable(SourceReadFailure {
            path: PathBuf::from("/w/widget/tests"),
            reason: String::from("not held"),
        }))
    );
}

#[test]
fn source_findings_of_directories_holding_no_file_fails_saying_nothing_was_scanned() {
    // Arrange
    let sources = InMemorySourceFiles::new()
        .with_directory("/w/widget/src")
        .with_directory("/w/widget/tests");
    let attributes = CrateRootAttributes::new();
    let scan = SourceScan::new(&sources, &attributes, rule());

    // Act
    let findings = scan.source_findings();

    // Assert
    assert_eq!(
        findings,
        Err(GateFailure::NothingScanned {
            package: String::from("widget")
        })
    );
}

#[test]
fn source_findings_of_every_directory_names_each_file_and_what_it_reaches() {
    // Arrange
    let sources = InMemorySourceFiles::new()
        .with_file("/w/widget/src/lib.rs", CLEAN_ROOT)
        .with_file("/w/widget/src/a.rs", "use std::fs;")
        .with_file(
            "/w/widget/tests/a_tests.rs",
            "fn f(p: &Path) { if p.exists() { println!(); } }",
        );
    let attributes = CrateRootAttributes::new();
    let scan = SourceScan::new(&sources, &attributes, rule());

    // Act
    let findings = scan.source_findings();

    // Assert
    assert_eq!(
        findings,
        Ok(vec![
            String::from("/w/widget/src/a.rs uses std::fs"),
            String::from("/w/widget/tests/a_tests.rs uses .exists(), println!"),
        ])
    );
}
