// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::scores::crate_score::CrateScore;
use serge4rust::scores::score_sheet::ScoreSheet;

fn crate_score(name: &str, grip: f64, braintax: f64) -> CrateScore {
    CrateScore {
        name: String::from(name),
        grip,
        braintax,
    }
}

// Each crate's grip over its braintax, and their ratio; then the sums and
// theirs -- the tools' versions named, since scores of different releases do
// not compare.
#[test]
fn render_lists_each_crate_and_the_total_with_their_ratios() {
    // Arrange
    let sheet = ScoreSheet::new(
        String::from("crates"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![
            crate_score("core", 107.38, 844.21),
            crate_score("model", 4.05, 27.65),
        ],
    );

    // Act
    let rendered = sheet.render();

    // Assert
    assert_eq!(
        rendered,
        "Grip / braintax, crates/ (cargo-grip4rust 0.10.0, cargo-braintax4rust 0.14.0):\n  core              107.38 /   844.21  0.1272\n  model               4.05 /    27.65  0.1465\n  total             111.43 /   871.86  0.1278"
    );
}

#[test]
fn render_names_the_library_directory_it_was_given() {
    // Arrange
    let sheet = ScoreSheet::new(
        String::from("libs"),
        String::from("0.11.0"),
        String::from("0.15.0"),
        vec![crate_score("one", 1.0, 2.0)],
    );

    // Act
    let rendered = sheet.render();

    // Assert
    assert_eq!(
        rendered,
        "Grip / braintax, libs/ (cargo-grip4rust 0.11.0, cargo-braintax4rust 0.15.0):\n  one                 1.00 /     2.00  0.5000\n  total               1.00 /     2.00  0.5000"
    );
}

// A crate whose functions cost nothing has no ratio to show.
#[test]
fn render_of_a_crate_with_no_braintax_shows_no_ratio() {
    // Arrange
    let sheet = ScoreSheet::new(
        String::from("crates"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![crate_score("model", 3.80, 0.0)],
    );

    // Act
    let rendered = sheet.render();

    // Assert
    assert_eq!(
        rendered,
        "Grip / braintax, crates/ (cargo-grip4rust 0.10.0, cargo-braintax4rust 0.14.0):\n  model               3.80 /     0.00  -\n  total               3.80 /     0.00  -"
    );
}

#[test]
fn render_of_a_sheet_without_a_total_of_a_crate_with_no_braintax_shows_no_ratio() {
    // Arrange
    let sheet = ScoreSheet::without_total(
        String::from("core"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![crate_score("core", 3.80, 0.0)],
    );

    // Act
    let rendered = sheet.render();

    // Assert
    assert_eq!(
        rendered,
        "Grip / braintax, core/ (cargo-grip4rust 0.10.0, cargo-braintax4rust 0.14.0):\n  core                3.80 /     0.00  -"
    );
}

// A library of one crate, the directory it sits in named in the title: its
// grip over its braintax and their ratio, and no total, the sum of one being
// itself.
#[test]
fn render_of_a_sheet_without_a_total_shows_the_crate_alone() {
    // Arrange
    let sheet = ScoreSheet::without_total(
        String::from("core"),
        String::from("0.10.0"),
        String::from("0.14.0"),
        vec![crate_score("core", 40.1, 163.99)],
    );

    // Act
    let rendered = sheet.render();

    // Assert
    assert_eq!(
        rendered,
        "Grip / braintax, core/ (cargo-grip4rust 0.10.0, cargo-braintax4rust 0.14.0):\n  core               40.10 /   163.99  0.2445"
    );
}
