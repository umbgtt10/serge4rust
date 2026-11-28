// Copyright (c) 2026 Umberto Gotti
// SPDX-License-Identifier: MIT

use serge4rust::crap::crap_report_parser::CrapReportParser;
use serge4rust::gates::cargo_update_gate::CargoUpdateGate;
use serge4rust::gates::coverage_gate::CoverageGate;
use serge4rust::gates::crap_gate::CrapGate;
use serge4rust::gates::deny_gate::DenyGate;
use serge4rust::gates::dry_gate::DryGate;
use serge4rust::gates::gate::Gate;
use serge4rust::gates::iceberg_gate::IcebergGate;
use serge4rust::gates::shear_gate::ShearGate;
use serge4rust::gates::stage::Stage;
use serge4rust::gates::stern_gate::SternGate;
use serge4rust::gates::twin_gate::TwinGate;
use serge4rust::process::system_command_runner::SystemCommandRunner;
use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::args;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

const LIBRARY_CRATE: &str = "core";
const LIBRARY_DIRECTORY: &str = "crates";
const LIBRARY_PACKAGE: &str = "serge4rust";
const XTASK_PACKAGE: &str = "xtask";
const CRAP_THRESHOLD: &str = "15";
const DENY_FETCH_ATTEMPTS: usize = 3;
const ICEBERG_THRESHOLD: &str = "5";
const DRY_BASELINE: &str = "dry4rust-baseline.json";
const DRY_MIN_NODES: &str = "25";

// Reading the real process argv and wiring the concrete runner are the two
// things no test can reach, so they are all this binary does.
fn main() -> ExitCode {
    match args().nth(1).as_deref() {
        Some("stage2") => run_stage2(),
        Some("sync") => run_sync(),
        Some("grip-braintax") => match grip_braintax() {
            Ok(()) => ExitCode::SUCCESS,
            Err(reason) => {
                eprintln!("grip-braintax: {reason}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo xtask <stage2|sync|grip-braintax>");
            ExitCode::FAILURE
        }
    }
}

// The library's crate, crates/core, scored as staged, for the commit-msg hook
// in .githooks/: given the message's file, the scores are written into it,
// above its trailers; given none, they are printed.
fn grip_braintax() -> Result<(), HookFailure> {
    let runner = SystemCommandRunner::new();
    ScoringHook::new(
        &runner,
        String::from(LIBRARY_DIRECTORY),
        vec![String::from(LIBRARY_CRATE)],
    )
    .run(args().nth(2))
}

fn run_stage2() -> ExitCode {
    let manifest_path = workspace_manifest_path();
    let runner = SystemCommandRunner::new();
    let parser = CrapReportParser::new();

    // The house rules reach xtask as well: the crate that runs the gates is not
    // exempt from them.
    let stern = SternGate::new(
        &runner,
        manifest_path.clone(),
        vec![String::from(LIBRARY_PACKAGE), String::from(XTASK_PACKAGE)],
    );

    // Second: every declared dependency used, in the section that uses it. Its
    // corrections edit manifests only, so they move nothing the gates behind it
    // measure, and it costs a second.
    let shear = ShearGate::new(&runner, manifest_path.clone());

    // Third, for the same reason stern4rust is first: removing a duplicate
    // moves code between files, which changes what the gates behind it measure.
    // The library's source, what dry4rust.toml leaves in, against a baseline
    // that records nothing: the one near-duplicate that came with the code from
    // beggar's xtask is gone, and the file stays because the gate reads it --
    // dry4rust refuses a baseline that is not there. The floor is the 25 the
    // *4rust tools use, the family this library gates: above it the library
    // holds code units enough to measure, and below it what repeats is the
    // one-line labels and accessors the Gate trait and the records dictate.
    let root = workspace_root();
    let dry = DryGate::new(
        &runner,
        root.to_string_lossy().into_owned(),
        root.join(DRY_BASELINE).to_string_lossy().into_owned(),
        String::from(DRY_MIN_NODES),
    );

    // The library is what every repository's gates run on, so the bill paid
    // here is the library's rather than xtask's.
    let library = vec![String::from(LIBRARY_PACKAGE)];

    let crap = CrapGate::new(
        &runner,
        &parser,
        manifest_path.clone(),
        library.clone(),
        String::from(CRAP_THRESHOLD),
    );
    // Every line, region and function of the library, over all of its tests:
    // the gates every repository runs are held to what the repositories hold
    // their own libraries to.
    let coverage = CoverageGate::new(
        &runner,
        manifest_path.clone(),
        library.clone(),
        None,
        String::from(LIBRARY_PACKAGE),
        None,
    );
    let twin = TwinGate::new(&runner, manifest_path.clone(), library.clone());
    // Last in stage 2: its advisories change without the code changing (see DenyGate).
    let deny = DenyGate::new(&runner, manifest_path.clone(), DENY_FETCH_ATTEMPTS);
    let iceberg = IcebergGate::new(
        &runner,
        manifest_path,
        library,
        String::from(ICEBERG_THRESHOLD),
    );

    let gates: Vec<&dyn Gate> = vec![
        &stern, &shear, &dry, &crap, &coverage, &twin, &iceberg, &deny,
    ];

    match Stage::new(gates).run() {
        Ok(()) => {
            println!("\nserge4rust Stage 2 passed!");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

// Stage 1's first step: the lock file to the newest compatible version of
// every dependency, while the library is in development.
fn run_sync() -> ExitCode {
    let runner = SystemCommandRunner::new();
    let update = CargoUpdateGate::new(&runner, workspace_manifest_path());
    match Stage::new(vec![&update]).run() {
        Ok(()) => {
            println!("\nserge4rust sync done");
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("\nFailed: {reason}");
            ExitCode::FAILURE
        }
    }
}

fn workspace_manifest_path() -> String {
    workspace_root()
        .join("Cargo.toml")
        .to_string_lossy()
        .into_owned()
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one directory below the workspace root")
        .to_path_buf()
}
