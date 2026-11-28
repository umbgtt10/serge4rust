// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use crate::gates::boundary::boundary_rule::BoundaryRule;
use crate::gates::boundary::crate_root_attributes::CrateRootAttributes;
use crate::gates::boundary::package_dependencies::PackageDependencies;
use crate::gates::boundary::source_files::SourceFiles;
use crate::gates::boundary::source_scan::SourceScan;
use crate::gates::cargo_metadata::CargoMetadata;
use crate::gates::gate::Gate;
use crate::gates::gate_failure::GateFailure;
use crate::process::command_runner::CommandRunner;

// A package kept free of technology: its manifest names only the crates its
// rule allows, its crate root carries the attributes that make the compiler
// guard its source, and no scanned file reaches the rule's modules, macros or
// methods. Every finding is reported at once: manifest, root, then files.
pub struct BoundaryGate<'a> {
    metadata: CargoMetadata<'a>,
    dependencies: &'a PackageDependencies,
    scan: SourceScan<'a>,
    rule: BoundaryRule,
}

impl<'a> BoundaryGate<'a> {
    pub fn new(
        runner: &'a dyn CommandRunner,
        sources: &'a dyn SourceFiles,
        dependencies: &'a PackageDependencies,
        attributes: &'a CrateRootAttributes,
        manifest_path: String,
        rule: BoundaryRule,
    ) -> Self {
        Self {
            metadata: CargoMetadata::new(runner, manifest_path),
            dependencies,
            scan: SourceScan::new(sources, attributes, rule.clone()),
            rule,
        }
    }

    fn manifest_findings(&self) -> Result<Vec<String>, GateFailure> {
        let document = self.metadata.read()?;
        let declared = self
            .dependencies
            .of(&document, &self.rule.package)
            .map_err(|error| GateFailure::MetadataUnreadable {
                reason: error.to_string(),
            })?
            .ok_or_else(|| GateFailure::NotInWorkspace {
                package: self.rule.package.clone(),
            })?;
        Ok(declared
            .iter()
            .filter(|crate_name| !self.rule.allowed_crates.contains(crate_name))
            .map(|crate_name| {
                format!(
                    "{} depends on {crate_name}, which its rule does not allow",
                    self.rule.package
                )
            })
            .collect())
    }
}

impl Gate for BoundaryGate<'_> {
    fn label(&self) -> String {
        String::from("Technology-free core")
    }

    fn run(&self) -> Result<(), GateFailure> {
        let mut findings = self.manifest_findings()?;
        findings.extend(self.scan.root_findings()?);
        findings.extend(self.scan.source_findings()?);
        if findings.is_empty() {
            Ok(())
        } else {
            Err(GateFailure::Breached { findings })
        }
    }
}
