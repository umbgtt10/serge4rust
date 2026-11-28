// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::gates::boundary::crate_root_attributes::CrateRootAttributes;
use syn::parse_file;

#[test]
fn default_reads_the_attributes_as_new_does() {
    // Arrange
    let root = parse_file("#![no_std]\n").expect("valid Rust");

    // Act
    let attributes: CrateRootAttributes = Default::default();
    let read = attributes.of(&root);

    // Assert
    assert_eq!(read, vec![String::from("no_std")]);
}

#[test]
fn of_a_crate_root_reads_each_inner_attribute_with_its_nested_names() {
    // Arrange
    let root = parse_file("#![no_std]\n#![forbid(unsafe_code, missing_docs)]\n\npub mod a;\n")
        .expect("valid Rust");

    // Act
    let attributes = CrateRootAttributes::new().of(&root);

    // Assert
    assert_eq!(
        attributes,
        vec![
            String::from("no_std"),
            String::from("forbid(unsafe_code, missing_docs)")
        ]
    );
}

#[test]
fn of_a_file_without_inner_attributes_returns_none() {
    // Arrange
    let root = parse_file("#[derive(Debug)]\npub struct A;\n").expect("valid Rust");

    // Act
    let attributes = CrateRootAttributes::new().of(&root);

    // Assert
    assert_eq!(attributes, Vec::<String>::new());
}
