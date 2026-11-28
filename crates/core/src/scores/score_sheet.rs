// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::scores::crate_score::CrateScore;

const TOTAL: &str = "total";

// The library's crates scored: each one's grip over its braintax and their
// ratio, then the sums and theirs, under a title naming the directory that
// holds them and both tools' releases -- scores of different releases do not
// compare. A library of one crate at the repository's root has no sums: the
// title names the crate's directory, and its row is the sheet.
pub struct ScoreSheet {
    directory: String,
    grip_version: String,
    braintax_version: String,
    crates: Vec<CrateScore>,
    totalled: bool,
}

impl ScoreSheet {
    pub fn new(
        directory: String,
        grip_version: String,
        braintax_version: String,
        crates: Vec<CrateScore>,
    ) -> Self {
        Self {
            directory,
            grip_version,
            braintax_version,
            crates,
            totalled: true,
        }
    }

    pub fn without_total(
        directory: String,
        grip_version: String,
        braintax_version: String,
        crates: Vec<CrateScore>,
    ) -> Self {
        Self {
            totalled: false,
            ..Self::new(directory, grip_version, braintax_version, crates)
        }
    }

    pub fn render(&self) -> String {
        let mut lines = vec![format!(
            "Grip / braintax, {}/ (cargo-grip4rust {}, cargo-braintax4rust {}):",
            self.directory, self.grip_version, self.braintax_version
        )];
        lines.extend(
            self.crates
                .iter()
                .map(|score| Self::row(&score.name, score.grip, score.braintax)),
        );
        if self.totalled {
            let grip: f64 = self.crates.iter().map(|score| score.grip).sum();
            let braintax: f64 = self.crates.iter().map(|score| score.braintax).sum();
            lines.push(Self::row(TOTAL, grip, braintax));
        }
        lines.join("\n")
    }

    // A crate whose functions cost nothing has no ratio.
    fn row(name: &str, grip: f64, braintax: f64) -> String {
        let ratio = if braintax > 0.0 {
            format!("{:.4}", grip / braintax)
        } else {
            String::from("-")
        };
        format!("  {name:<16}{grip:>8.2} / {braintax:>8.2}  {ratio}")
    }
}
