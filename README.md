# serge4rust

**The house's quality gates as a library. Every repository runs the same drill.**

Every repository in this family runs the same stages: formatting, lints and tests, then a line of `*4rust` tools
and `cargo-deny`, each a gate in a staged sequence driven by the repository's `xtask`. And every repository
carries its own copy of that drill. Twenty-two copies today, about 45 files recurring across them, the same file
in up to a dozen drifted versions. A tool release means editing every copy by hand; a fix made in one copy never
reaches the others.

`serge4rust` holds the drill once.

**Status: 0.3.1.** 0.2.0, the first release with an API, holds the drill beggar's xtask ran -- beggar is the pilot
-- taken with its tests and made configurable wherever beggar's words were constants. 0.3.0 holds what the next
repositories need: a gate of a repository's own fails in its own words, the runner hands every process it starts
an environment, the commit-msg hook is one call, the coverage gate clears stale data before it measures, and the
failures are non-exhaustive, so a way to fail added later breaks no repository; 0.3.1 lets a stage's second
coverage gate reuse the build the first left. Repositories move onto it one at a
time, each when its `xtask` changes anyway. The plan is in [`docs/DESIGN.md`](docs/DESIGN.md), the releases in
[`CHANGELOG.md`](CHANGELOG.md), with the migration from 0.2.

---

## What 0.3 holds

- **The machinery** (`process`, `gates`): the `Gate` trait, `Stage` -- the sequence that runs a stage's gates in
  order and stops at the first failure -- the `CommandRunner` every gate is constructed against, with the
  `SystemCommandRunner` that runs the real tools -- `new()`, or `with_environment(...)` to hand every process it
  starts some variables -- and the failures they report: `LaunchFailure`, `GateFailure`, `StageFailure`. A gate a
  repository has of its own implements the same trait against the same runner, runs in the same `Stage`, and fails
  in its own words, `GateFailure::Own`; `CargoSubcommand` streams a cargo subcommand over a manifest's packages
  once its binary is found installed, as `SternGate` and `TwinGate` do. The failures are `#[non_exhaustive]`: a
  `match` on one outside the crate carries a wildcard arm.
- **A gate for each tool,** configurable where repositories legitimately differ:

| Tool | Asks | Gate | Configured with |
|---|---|---|---|
| [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) | do the house coding rules hold? | `SternGate` | manifest, packages |
| [`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust) | did this change add duplicated code? | `DryGate` | path, baseline, floor (minimum nodes) |
| [`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust) | is any function complex and untested? | `CrapGate` | manifest, packages, threshold |
| [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) | is any line, region or function left uncovered? -- measured from clean data | `CoverageGate` | manifest, packages, tier, the subject and reason its failure names |
| [`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust) | does every source file have its mirrored test file? | `TwinGate` | manifest, packages |
| [`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) | is any file's private implementation risk too high? | `IcebergGate` | manifest, packages, ceiling |
| `cargo-deny` | do the dependencies carry an advisory, a refused licence or a foreign source? | `DenyGate` | manifest, advisory-database fetch attempts |

- **The commit scoring** (`scores`): `ScoringHook` is a `commit-msg` hook's work in one call. `LibraryScorer`
  exports the staged files of a repository's library crates into a `ScratchDirectory` under the temp dir and
  scores each with [`cargo-grip4rust`](https://crates.io/crates/cargo-grip4rust) and
  [`cargo-braintax4rust`](https://crates.io/crates/cargo-braintax4rust); `ScoreSheet` renders the block, and
  `MessageScoring` writes it into the commit message above its trailers, in place of an earlier one; a failure is a
  `HookFailure`.
- **crap4rust's report** (`crap`): `CrapReportParser` finds the JSON report behind the test run's output.

Gates for [`cargo-stingy4rust`](https://crates.io/crates/cargo-stingy4rust) and
[`cargo-ripe4rust`](https://crates.io/crates/cargo-ripe4rust) are planned.

---

## How a repository uses it

The `xtask` depends on it, and its `main.rs` builds its stages from its own constants:

```toml
[dependencies]
serge4rust = "0.3"
```

```rust
use serge4rust::gates::gate::Gate;
use serge4rust::gates::stage::Stage;
use serge4rust::gates::stern_gate::SternGate;
use serge4rust::gates::twin_gate::TwinGate;
use serge4rust::process::system_command_runner::SystemCommandRunner;

let runner = SystemCommandRunner::new();
let manifest = String::from("/path/to/Cargo.toml");
let stern = SternGate::new(&runner, manifest.clone(), vec![String::from("my-crate"), String::from("xtask")]);
let twin = TwinGate::new(&runner, manifest, vec![String::from("my-crate")]);

let gates: Vec<&dyn Gate> = vec![&stern, &twin];
Stage::new(gates).run()?;
```

`Stage` prints each gate's label as it starts it; a failure names the gate and says why, as the gate always has. A
coverage gate measures every tier, or one tier alone, and clears the data an earlier run left before it does:

```rust
use serge4rust::gates::coverage_gate::CoverageGate;

let coverage = CoverageGate::new(
    &runner,
    manifest.clone(),
    vec![String::from("my-crate")],
    None,
    String::from("my-crate"),
    Some(String::from("every line is one the specification asks for")),
);
```

A second coverage gate in the same stage -- one tier alone, after every tier -- is built with
`CoverageGate::reusing_build(...)`, the same arguments: it measures on the build the first left, which the same
compiler made once the first had cleared the data, rather than clearing it again and building every dependency anew.

A runner that hands every process it starts a variable -- the name of a run whose logs they write, say:

```rust
let runner = SystemCommandRunner::with_environment(vec![(String::from("MY_LOG_RUN"), run_name)]);
```

The commit scoring is the hook's one call. `.githooks/commit-msg` runs `exec cargo xtask grip-braintax "$1"`, and
the xtask's `main.rs` hands the message file git passes to `ScoringHook` -- the library's directory and crates
named, `"crates"` and `["core", ...]`, say:

```rust
use serge4rust::scores::hook_failure::HookFailure;
use serge4rust::scores::scoring_hook::ScoringHook;
use std::env::args;

fn grip_braintax() -> Result<(), HookFailure> {
    let runner = SystemCommandRunner::new();
    ScoringHook::new(&runner, String::from("crates"), vec![String::from("core")]).run(args().nth(2))
}
```

Given the file, the scores are written into it above its trailers; given none, they are printed. A failure says
what it always said -- the scoring's own words, `could not read <file>: ...`, `could not write <file>: ...` -- and
the xtask prints it and fails, so git stops the commit.

This repository's own [`xtask/src/main.rs`](xtask/src/main.rs) is a complete example: it runs the library's gates
over the library, and scores it.

---

## Quality gates

```sh
just stage1   # format, clippy and the tests
just stage2   # house rules, duplication, CRAP, coverage, mirrored tests, file risk, dependencies
```

A gate this library provides is a gate it holds itself to: stage 2 is its own `xtask`, running stern4rust over the
library and the xtask, and dry4rust, crap4rust, cargo-llvm-cov -- every line, region and function -- twin4rust,
iceberg4rust and cargo-deny over the library. `just hooks`, once a clone, has every commit message carry the
library's grip and braintax, through the library's own `ScoringHook`.

---

## The name

A sergeant puts every recruit through the same drill. Serge is the cloth uniforms were cut from. `serge4rust`
puts every repository through the same drill, in the same uniform.

---

## License

MIT. See [LICENSE](./LICENSE).
