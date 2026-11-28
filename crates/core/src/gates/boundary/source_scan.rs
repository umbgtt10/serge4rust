// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::boundary::boundary_rule::BoundaryRule;
use crate::gates::boundary::crate_root_attributes::CrateRootAttributes;
use crate::gates::boundary::source_files::SourceFiles;
use crate::gates::boundary::technology_use_collector::TechnologyUseCollector;
use crate::gates::gate_failure::GateFailure;
use std::path::Path;
use syn::File;
use syn::parse_file;

// A technology-free package's source read against its rule: the attributes
// its crate root lacks, and what each file in the directories scanned reaches
// that it may not. A file that cannot be read or parsed, a directory that
// cannot be listed, or directories holding no file at all is a scan that saw
// less than it was asked to, and fails.
pub struct SourceScan<'a> {
    sources: &'a dyn SourceFiles,
    attributes: &'a CrateRootAttributes,
    rule: BoundaryRule,
}

impl<'a> SourceScan<'a> {
    pub fn new(
        sources: &'a dyn SourceFiles,
        attributes: &'a CrateRootAttributes,
        rule: BoundaryRule,
    ) -> Self {
        Self {
            sources,
            attributes,
            rule,
        }
    }

    pub fn root_findings(&self) -> Result<Vec<String>, GateFailure> {
        let present = self.attributes.of(&self.parsed(&self.rule.crate_root)?);
        Ok(self
            .rule
            .required_attributes
            .iter()
            .filter(|required| !present.contains(required))
            .map(|missing| {
                format!(
                    "{} does not carry #![{missing}]",
                    self.rule.crate_root.display()
                )
            })
            .collect())
    }

    pub fn source_findings(&self) -> Result<Vec<String>, GateFailure> {
        let mut findings = Vec::new();
        let mut scanned = 0;
        for dir in &self.rule.source_dirs {
            for file in self.sources.rust_files(dir)? {
                scanned += 1;
                let uses = TechnologyUseCollector::collect(&self.parsed(&file)?, &self.rule);
                if !uses.is_empty() {
                    findings.push(format!("{} uses {}", file.display(), uses.join(", ")));
                }
            }
        }
        if scanned == 0 {
            return Err(GateFailure::NothingScanned {
                package: self.rule.package.clone(),
            });
        }
        Ok(findings)
    }

    fn parsed(&self, file: &Path) -> Result<File, GateFailure> {
        let source = self.sources.read(file)?;
        parse_file(&source).map_err(|error| GateFailure::Unparsable {
            file: file.display().to_string(),
            reason: error.to_string(),
        })
    }
}
