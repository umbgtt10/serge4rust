# Changelog

The crate's versions.

## [Unreleased]

## [0.3.7] — 2026-12-25

A gate for cargo-octopus4rust, the octopus structs. Additive in its API: no public item is removed or re-signatured
and no trait gains a required method, so a repository on 0.3.6 builds as before.

#### Added
- `OctopusGate::new(&runner, manifest)`, "Octopus structs": `cargo octopus4rust` over the manifest's workspace, 0
  clean, 2 a body whose crossings or knot reached a threshold or rose above `octopus4rust-baseline.json`
  (`GateFailure::Knotted`), anything else the tool unable to run, once `cargo-octopus4rust` is found installed.

#### Changed
- The library's own stage 2 runs octopus4rust after cargo-shear and before mudball4rust, whose folder rule then
  measures the files its corrections create.
- `src/gates/` holds 21 files, one more than stern4rust allows; `stern4rust-baseline.json` records that offence
  until the breaking release that regroups the folder (`docs/OPEN_POINTS.md`).

## [0.3.6] — 2026-12-24

A gate for cargo-mudball4rust, the dependency DAG. Additive in its API: no public item is removed or re-signatured
and no trait gains a required method, so a repository on 0.3.5 builds as before.

#### Added
- `MudballGate::new(&runner, manifest)`, "Dependency DAG": `cargo mudball4rust` over the manifest's workspace, 0
  clean, 2 an offence or a figure risen beyond `mudball4rust-baseline.json` (`GateFailure::Entangled`), anything
  else the tool unable to run, once `cargo-mudball4rust` is found installed.

#### Changed
- The library's own stage 2 runs mudball4rust after cargo-shear, whose corrections drop dependencies it reads, and
  before dry4rust, against a baseline holding the three offences the library had when the gate arrived.

## [0.3.5] — 2026-12-12

A gate for each of stern4rust's two new siblings. stern4rust 0.28 split its forty rules into three tools on one
engine -- cargo-stern4rust (shape and style), cargo-grout4rust (design) and cargo-shuck4rust (tests and their reach)
-- and a repository's stage 2 runs all three. Additive in its API: no public item is removed or re-signatured and no
trait gains a required method, so a repository on 0.3.4 builds as before, and `SternGate` says what it always said.

#### Added
- `GroutGate::new(&runner, manifest, packages)`, "Design rules": `cargo grout4rust` over the packages, 0 clean, 2 a
  rule broken, anything else the tool unable to run, once `cargo-grout4rust` is found installed.
- `ShuckGate::new(&runner, manifest, packages)`, "Test rules": the same for `cargo shuck4rust`.
- `gates::house_rules::house_rules_command::HouseRulesCommand`: the verdict the three house-rules tools share, under
  `SternGate`, `GroutGate` and `ShuckGate` alike, so the three cannot drift apart.

#### Changed
- The library's own stage 2 runs grout4rust and shuck4rust right after stern4rust, over the library and `xtask`.

## [0.3.4] — 2026-11-29

The CRAP gate measures from clean data, as the coverage gate has since 0.3.0. Additive in its API: no public item is
removed or re-signatured and no trait gains a required method, so a repository on 0.3.3 builds as before. One meaning
moves, and it is the fix: `CrapGate::new` clears the coverage data before crap4rust runs.

#### Added
- CI: `.github/workflows/ci.yml` runs stages 1 and 2 on Linux, Windows and macOS, as the repositories built on the
  library do.
- `CrapGate::reusing_build(...)`, beside `new`, with the same arguments: a CRAP gate that measures on the build an
  earlier gate of the same stage left -- a CRAP gate, one package each, or a coverage gate -- without clearing the
  coverage data first.
- `gates::coverage_clear::CoverageClear::new(&runner, manifest).run()`: `cargo llvm-cov clean --manifest-path
  <manifest>`, the whole coverage directory, once cargo-llvm-cov is found -- the clear both gates hold.

#### Fixed
- The CRAP gate measures from clean data: `CrapGate::new` clears the coverage data before crap4rust runs, as
  `CoverageGate::new` does. cargo-llvm-cov, which crap4rust runs, reports every workspace member's test binary under
  its directory but cleans before a run only the packages it names, so a binary an earlier, wider run left -- a
  validation package's, built against the sources before an edit -- was read with the fresh profiles, its copy of
  each function at the lines it had then: a consumer's fully tested function scored 24% after its file was
  reordered. A clear that fails is a gate that could not run, `could not run, exit code <code>`, and crap4rust
  is not run.

#### Changed
- The library's stage 2 clears once: its CRAP gate, the first to measure, clears; its coverage gate reuses the
  build.
- `CoverageGate` says what cargo-llvm-cov removes before every run as it is: the packages the run names, not every
  workspace member. Its clear is `CoverageClear`'s; its arguments and failures are unchanged.
- The library's stage 1 no longer starts with the lock sync: `just sync` and `cargo xtask sync` are gone. `just ripe`
  plans each compatible move and the round applies it under both stages; a blind sync inside them moved more than the
  upgrade being checked. `gates::cargo_update_gate::CargoUpdateGate` is unchanged, there for a repository that wants
  it.

#### Migrating from 0.3.3
1. Take `serge4rust = "0.3"`, or `cargo update -p serge4rust`: nothing fails to compile, and every `CrapGate::new`
   now clears before it measures.
2. A stage clears once, in its first gate to measure coverage: build every later measuring gate of the stage with
   `reusing_build` -- each CRAP gate after the first, where a stage runs one per package, and a coverage gate behind
   a CRAP gate. Left as `new`, each clears and builds every dependency again; the verdicts are the same.
3. A clear of a repository's own ahead of its CRAP gates goes: `CrapGate::new` clears the whole coverage directory,
   where `cargo llvm-cov clean --workspace` leaves the binaries of a cargo whose layout differs.
4. A test of a repository's own that fakes the runner under `CrapGate::new` sees two commands, the clear streamed
   first: an exit code meant for crap4rust is set for its captured run.

## [0.3.3] — 2026-11-28

How a run ended, said as the house's xtasks said it before serge4rust, and a program started in a directory of the
caller's choosing, which stingy4rust's xtask keeps a copy of. Additive: no public item is removed or re-signatured
and no trait gains a required method, so a repository on 0.3.2 -- its fakes of serge's traits included -- builds as
before.

#### Added
- `process::directory_runner::DirectoryRunner`, a trait of its own beside `CommandRunner`:
  `run_streaming_in(directory, program, args)`, a program started in a directory of the caller's choosing, its
  output streamed, answering its exit code, or a `LaunchFailure` when it never started -- a directory that is not
  there included. `SystemCommandRunner` implements it, with the environment `with_environment` gave it, as every
  process it starts has. A gate that runs a tool inside a fixture's workspace, as stingy4rust's own-budget gate does,
  is constructed against it; stingy4rust's xtask keeps a copy of this trait and its system runner only because
  `CommandRunner` starts every program in the caller's directory. `CommandRunner` is unchanged, so a fake of it
  needs nothing new.
- `process::process_end::ProcessEnd { exit_code }`: how a process that ran came to its end, displayed as
  `exit code <code>` or `terminated by signal` -- the words both failures below use, for a repository's own gate to
  say it the same way.

#### Changed
- How a run ended is said plainly. `GateFailure::CouldNotRun` says `could not run, exit code 2` where 0.3.2 said
  `could not run, exit code Some(2)`, and `could not run, terminated by signal` where it said
  `could not run, exit code None`: the words the house's xtasks used before serge4rust. `GateFailure::Unreported`
  says it the same way, `(exit code 101)` and `(terminated by signal)` where it said `(exit code Some(101))` and
  `(exit code None)`. They are the only two failures that print an exit code, so every gate that meets one it does
  not document says it so -- stern4rust, cargo-shear, dry4rust, the coverage gate's clear, iceberg4rust,
  cargo-deny's fetch and check, `cargo metadata` under the shear and boundary gates, the lock sync -- and crap4rust
  when it leaves no report. The variants and their fields are unchanged; only their text is.
- The tests hold two things again that the migrations had let go: `ToolScoreParser`'s reason for output that is not
  JSON, and the dry gate's failure for a run with no exit code.
- The repository's own toolchain is 1.100.1, from 1.99.1, as `cargo ripe4rust plan` judged it ripe against both
  stages. It builds and gates this repository only; `rust-version` stays 1.85.

#### Migrating from 0.3.2
1. Take `serge4rust = "0.3"`, or `cargo update -p serge4rust`: nothing fails to compile.
2. A test of a repository's own that asserts a failure's text with `Some(..)` or `None` in it takes the plain text:
   `could not run, exit code 2`, `could not run, terminated by signal`, `(exit code 101)`.
3. A `DirectoryRunner` kept in a repository's xtask goes: `serge4rust::process::directory_runner::DirectoryRunner`,
   with `SystemCommandRunner::new()` in place of the system runner the copy kept.

## [0.3.2] — 2026-11-28

What ripe4rust's xtask ran that the library did not, held here so it keeps only its `main.rs`: three gates, and two
things two gates could not say. Everything is added beside what was there -- a constructor, a type, a module, a
variant of a non-exhaustive failure -- so a repository on 0.3.1 builds and gates as before.

#### Added
- `DryGate::excluding(...)`, beside `new`, with the paths to leave out of the scan: `--exclude <path>`, once each,
  after `--path` and before the baseline. A workspace scanned from its root, with its xtask and its tests excluded by
  full path, sees a copy from one crate into another, as ripe4rust's gate does. `new` excludes nothing and passes the
  arguments it passed in 0.3.1.
- `gates::shear_gate::ShearGate::new(&runner, manifest)`: `cargo shear --locked --deny-warnings <workspace root>`,
  every declared dependency used, in the section that uses it, labelled `Dependencies`. The exceptions a workspace
  makes to cargo-shear are read from `cargo metadata` first, and one without its reason fails the gate before
  cargo-shear runs, since cargo-shear would honour it. Taken from ripe4rust's xtask with its tests.
- `shear::ignore_reasons::IgnoreReasons`: those exceptions, each `<package>: <crate>`, the workspace's last.
- `gates::cargo_metadata::CargoMetadata`: `cargo metadata --no-deps --format-version 1` of a manifest, the document
  a gate reads the members' manifests from; a cargo that fails is a gate that could not run.
- `GateFailure::UnusedDependency` (`an unused or misplaced dependency`), `GateFailure::UnexplainedIgnores { ignores }`
  (`cargo-shear ignores without a reason: ...`) and `GateFailure::MetadataUnreadable { reason }`
  (`could not read cargo metadata: ...`), said as ripe4rust's gate says them.
- The library holds itself to the shear gate: it runs second in its own stage 2, after stern4rust.
- `gates::cargo_update_gate::CargoUpdateGate::new(&runner, manifest)`: `cargo update --manifest-path <manifest>`,
  streamed, labelled `Update` -- the lock file to the newest compatible version of every dependency, a stage's first
  step while a repository's tools are in development. A failing update could not run. Taken from ripe4rust's xtask
  with its tests.
- The library's stage 1 starts with that sync, `cargo xtask sync`, as ripe4rust's does: a gate it provides is a gate
  it holds itself to.
- `gates::boundary_gate::BoundaryGate::new(&runner, &sources, &dependencies, &attributes, manifest, rule)`, labelled
  `Technology-free core`: a package kept free of technology. Its manifest names only the crates the rule allows, in
  any section (`cargo metadata`); its crate root carries the inner attributes the rule requires -- `no_std`,
  `forbid(unsafe_code)`; and no `.rs` file under the directories the rule names reaches its forbidden modules,
  macros or methods, or `extern crate std` -- read with syn, so a string literal is data. Every finding is reported at
  once, manifest, root, then files. Everything a repository sets is the rule's, `gates::boundary::boundary_rule::
  BoundaryRule`: package, allowed crates, crate root, required attributes, directories, forbidden modules, macros and
  methods. Taken from ripe4rust's xtask, which iceberg4rust's shares, with its tests.
- Its seams, in `gates::boundary`: `SourceFiles`, the trait source is read through, with `DiskSourceFiles` on disk and
  its `SourceReadFailure`; `PackageDependencies`, a package's crates read from `cargo metadata`;
  `CrateRootAttributes`, a root's inner attributes as they read; `TechnologyUseCollector`, what one parsed file
  reaches; and `SourceScan`, the root's and the files' findings, the half of ripe4rust's gate that held its file risk
  above this library's ceiling of 5. `DiskSourceFiles` lists every directory through one listing, so a subdirectory
  that cannot be read fails the walk as the first does.
- `GateFailure::Breached { findings }` (one finding a line), `NotInWorkspace { package }`,
  `NothingScanned { package }`, `SourceUnreadable(SourceReadFailure)` and `Unparsable { file, reason }`, said as
  ripe4rust's gate says them, and `From<SourceReadFailure>`.
- `syn` 3, `full` and `visit`, which the library's tree already held through `serde_derive`. `rust-version` stays
  1.85: the library builds, and its tests pass, on 1.85.0 with syn 3.0.10, whose own floor is 1.71.
- `ScoringHook::single_crate(&runner, directory)`, beside `new`: a library of one crate whose directory sits at the
  repository's root -- `core`, say, as ripe4rust's -- scored as staged, its block titled with that directory and
  holding the crate's row alone, with no total line: `Grip / braintax, core/ (...):` and `  core ...`, byte for byte
  ripe4rust's. `new` could not score it: it reads each crate under the library's directory. Beneath it,
  `LibraryScorer::single_crate(...)`, `ScoreSheet::without_total(...)`, `LibraryFiles::holds_source(directory, files)`
  -- `LibraryFiles::crates` asks it of each crate's directory -- and `ScoreFailure::NoSource { directory }`, a single
  crate with nothing staged: `<directory>/ has no staged source file`. `new`'s block, words and failures are 0.3.1's.

## [0.3.1] — 2026-11-28

#### Added
- `CoverageGate::reusing_build(...)`, beside `new`, with the same arguments: a coverage gate that measures on the
  build an earlier coverage gate of the same stage left, without clearing the coverage data first. A stage with two
  coverage gates -- every tier, then one tier alone -- cleared twice and built every dependency twice; the second
  gate built this way builds only what cargo-llvm-cov cleans before every run, the workspace members, and the
  profiles are still fresh. `new` clears first, as in 0.3.0.

## [0.3.0] — 2026-11-27

What the next repositories need to move onto serge4rust, and what beggar's and cartel's `main.rs` still repeated,
held here; and the failures made non-exhaustive, which is why this is 0.3.0 and not 0.2.1. 0.2.1 was never
released: `GateFailure::Own`, all it held, is part of this release.

#### Added
- `GateFailure::Own { reason }`: the failure of a gate a repository has of its own -- faction's chaos binary, its
  system tests under slotgate -- said in its words, exactly as it gives them. The repository keeps its own failure
  type and turns it into this one, its `Display` the reason; `Stage` names the gate before it, as it names every
  gate.
- `SystemCommandRunner::with_environment(Vec<(String, String)>)`, beside `new()`: every process the runner starts,
  streamed or captured, gets those variables beside the environment it inherits. Taken from faction's xtask, with
  its three tests. `new()` hands no variable, as before.
- `scores::scoring_hook::ScoringHook`: a `commit-msg` hook's work in one call,
  `ScoringHook::new(&runner, directory, crates).run(message_file)` -- the library's crates scored as staged in a
  scratch directory of the process's own under the temp dir, removed again whether or not the scoring succeeded,
  and the block written into the message file above its trailers, or printed when no file is given. It fails with
  `scores::hook_failure::HookFailure`, in the words every repository's `main.rs` used: the scoring's own,
  `could not read <file>: <reason>`, `could not write <file>: <reason>`. The scratch directory is
  `scores::scratch_directory::ScratchDirectory`, named `xtask-grip-braintax-<pid>` as before. Checked byte for byte
  against the glue it replaces: the same block, placement, printing and words.
- `gates::cargo_subcommand::CargoSubcommand`: a cargo subcommand streamed over a manifest's packages once its
  binary, `cargo-<subcommand>`, is found installed, answering its exit code for the gate to judge. `SternGate` and
  `TwinGate` are built on it; a repository's own gate can be.
- `process::search_path::SearchPath`: the directories a program is looked for in, in order, none finding nothing.
  `SystemCommandRunner::is_available` asks it of the `PATH`, finding what it found before.
- The library holds itself to every line, region and function: `CoverageGate` runs in its own stage 2, and its
  tests cover the library entirely.

#### Changed
- `CoverageGate` clears the coverage data before it measures: `cargo llvm-cov clean --manifest-path <manifest>`,
  streamed, then the report. cargo-llvm-cov merges every test binary under `target/llvm-cov-target` into its
  report, and after a toolchain change the other compiler's binaries count a file's regions twice and report lines
  no test misses as missed. The whole directory goes: `clean --workspace` hands the work to the running cargo's
  `cargo clean --package`, which knows only its own layout, and leaves the binaries a cargo of another layout built
  -- 1.99's beside 1.100's. A clean that fails is `GateFailure::CouldNotRun`, and nothing is measured. Each
  coverage run builds the dependencies again under `target/llvm-cov-target`.
- `SternGate` and `TwinGate` run through `CargoSubcommand`: the same commands, verdicts and words. The
  near-duplicate their `run` shared is gone, and `dry4rust-baseline.json` records nothing.
- The tests' fixtures name packages of no repository.
- `homepage` is gone from the manifest: it repeated the repository's URL, which cargo 1.100.0 warns of.

#### Breaking
- `GateFailure`, `ScoreFailure` and `ReportFailure` are `#[non_exhaustive]`, as is the new `HookFailure`: a `match`
  on one of them outside the crate needs a wildcard arm. A variant added from now on breaks no repository.
  `StageFailure` and `LaunchFailure` are structs with private fields, built through `new`, and already were.
- `GateFailure` has a variant more, `Own`.

#### Migrating from 0.2
1. Take `serge4rust = "0.3"`.
2. A `match` on `GateFailure`, `ScoreFailure` or `ReportFailure` outside the crate gets a wildcard arm,
   `_ => ...`. `matches!`, `assert_eq!` and building a variant need nothing. None of beggar's, cartel's or faction's
   xtasks has such a match.
3. The hook: `grip_braintax()` is the runner and one call, and `main` prints its failure as it did,
   `grip-braintax: {reason}`:

   ```rust
   use serge4rust::scores::hook_failure::HookFailure;
   use serge4rust::scores::scoring_hook::ScoringHook;

   fn grip_braintax() -> Result<(), HookFailure> {
       let runner = SystemCommandRunner::new();
       ScoringHook::new(
           &runner,
           String::from(LIBRARY_DIRECTORY),
           vec![String::from(LIBRARY_CORE), String::from(LIBRARY_SPEC_MODEL)],
       )
       .run(args().nth(2))
   }
   ```

   The imports only the old glue used go: `LibraryScorer`, `MessageScoring`, `std::env::temp_dir`,
   `std::fs::read_to_string`, `std::fs::remove_dir_all`, `std::fs::write`, `std::process::id`.
4. Coverage: nothing to change. The gate clears the data first, so a coverage run builds the dependencies again.
5. A copy of the system runner kept to hand processes an environment goes: `SystemCommandRunner::new()` for none,
   `SystemCommandRunner::with_environment(vec![...])` for some.

## [0.2.0] — 2026-11-27

The first release with an API: the drill beggar's xtask ran, held once. Taken from beggar's xtask at beggar main
f1e6f7a, the pilot repository, with its tests -- every one of its 121 passes here under the same name -- and made
configurable wherever beggar's words were constants. A repository's `xtask` keeps its `main.rs`: which gates its
stages run, in what order, and its constants.

#### Added
- `process`: the `CommandRunner` trait every gate is constructed against, the `SystemCommandRunner` that runs a
  program found on the `PATH`, the `CommandOutcome` it captures and the `LaunchFailure` of a program that never
  started.
- `gates`: the `Gate` trait; `Stage`, the sequence that runs a stage's gates in order and stops at the first
  failure; the `GateFailure` and `StageFailure` they report, said as beggar's xtask has always said them; and a gate
  per tool -- `SternGate`, `DryGate`, `CrapGate`, `CoverageGate`, `TwinGate`, `IcebergGate` and `DenyGate`.
- `crap`: `CrapReportParser`, which finds crap4rust's JSON report behind the test run's output, and the
  `CrapReport`, `CrapFunction` and `ReportFailure` it reads.
- `scores`: the commit scoring -- `LibraryScorer`, which exports the staged library and scores each crate with
  `cargo-grip4rust` and `cargo-braintax4rust`, the `ScoreSheet` it renders and the `MessageScoring` that writes it
  into a commit message above the trailers, for a `commit-msg` hook.
- Configurable where repositories differ: every gate's packages and manifest; `DryGate`'s path, baseline and floor;
  `CrapGate`'s and `IcebergGate`'s thresholds; `CoverageGate`'s tier and the subject and reason its failure names;
  `DenyGate`'s advisory-database fetch attempts; `LibraryScorer`'s library directory and crates.
- The repository holds itself to its gates: `just stage1` and `just stage2`, its own `xtask` running stern4rust,
  dry4rust, crap4rust, twin4rust, iceberg4rust and cargo-deny over the library, and a `commit-msg` hook scoring it.

#### Changed
- `Stage2` from beggar's xtask is `Stage`: a library's sequence runs whichever stage a repository builds.

## [0.1.0] — 2026-11-27

### Published on crates.io

Holds the name. No API.
