// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::boundary::package_dependencies::PackageDependencies;

#[test]
fn default_reads_the_dependencies_as_new_does() {
    // Arrange
    let metadata =
        r#"{"packages":[{"name":"widget","dependencies":[{"name":"syn","kind":null}]}]}"#;

    // Act
    let dependencies: PackageDependencies = Default::default();
    let read = dependencies.of(metadata, "widget");

    // Assert
    assert_eq!(
        read.expect("cargo metadata's document"),
        Some(vec![String::from("syn")])
    );
}

#[test]
fn of_a_document_that_is_not_json_returns_an_error() {
    // Arrange & Act
    let dependencies = PackageDependencies::new().of("not json", "widget");

    // Assert
    assert!(dependencies.is_err());
}

#[test]
fn of_a_package_declaring_a_crate_in_two_sections_names_it_once() {
    // Arrange
    let metadata = r#"{"packages":[{"name":"widget","dependencies":[{"name":"clap","kind":null},{"name":"syn","kind":null},{"name":"clap","kind":"dev"}]}]}"#;

    // Act
    let dependencies = PackageDependencies::new().of(metadata, "widget");

    // Assert
    assert_eq!(
        dependencies.expect("cargo metadata's document"),
        Some(vec![String::from("clap"), String::from("syn")])
    );
}

#[test]
fn of_a_package_in_the_document_names_its_dependencies_in_every_section() {
    // Arrange
    let metadata = r#"{"packages":[{"name":"widget","dependencies":[{"name":"syn","kind":null},{"name":"tempfile","kind":"dev"},{"name":"cc","kind":"build"}]}]}"#;

    // Act
    let dependencies = PackageDependencies::new().of(metadata, "widget");

    // Assert
    assert_eq!(
        dependencies.expect("cargo metadata's document"),
        Some(vec![
            String::from("syn"),
            String::from("tempfile"),
            String::from("cc")
        ])
    );
}

#[test]
fn of_a_package_missing_from_the_document_returns_none() {
    // Arrange
    let metadata = r#"{"packages":[{"name":"widget-cli","dependencies":[]}]}"#;

    // Act
    let dependencies = PackageDependencies::new().of(metadata, "widget");

    // Assert
    assert_eq!(dependencies.expect("cargo metadata's document"), None);
}
