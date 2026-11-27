# serge4rust

**The house's quality gates as a library. Every repository runs the same drill.**

Every repository in this family runs the same stages: formatting, lints and tests, then a line of `*4rust` tools
and `cargo-deny`, each a gate in a staged sequence driven by the repository's `xtask`. And every repository
carries its own copy of that drill. Twenty-two copies today, about 45 files recurring across them, the same file
in up to a dozen drifted versions. A tool release means editing every copy by hand; a fix made in one copy never
reaches the others.

`serge4rust` holds the drill once.

**Status: 0.2.1.** 0.2.0, the first release with an API, holds the drill beggar's xtask ran -- beggar is the pilot
-- taken with its tests and made configurable wherever beggar's words were constants; 0.2.1 lets a repository's
own gate fail in its own words. Repositories move onto it one
at a time, each when its `xtask` changes anyway. The plan is in [`docs/DESIGN.md`](docs/DESIGN.md), the releases
in [`CHANGELOG.md`](CHANGELOG.md).

---

## What 0.2 holds

- **The machinery** (`process`, `gates`): the `Gate` trait, `Stage` -- the sequence that runs a stage's gates in
  order and stops at the first failure -- the `CommandRunner` every gate is constructed against, with the
  `SystemCommandRunner` that runs the real tools, and the failures they report: `LaunchFailure`, `GateFailure`,
  `StageFailure`. A gate a repository has of its own implements the same trait against the same runner, runs in
  the same `Stage`, and fails in its own words, `GateFailure::Own`.
- **A gate for each tool,** configurable where repositories legitimately differ:

| Tool | Asks | Gate | Configured with |
|---|---|---|---|
| [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) | do the house coding rules hold? | `SternGate` | manifest, packages |
| [`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust) | did this change add duplicated code? | `DryGate` | path, baseline, floor (minimum nodes) |
| [`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust) | is any function complex and untested? | `CrapGate` | manifest, packages, threshold |
| [`cargo-llvm-cov`](https://crates.io/crates/cargo-llvm-cov) | is any line, region or function left uncovered? | `CoverageGate` | manifest, packages, tier, the subject and reason its failure names |
| [`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust) | does every source file have its mirrored test file? | `TwinGate` | manifest, packages |
| [`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) | is any file's private implementation risk too high? | `IcebergGate` | manifest, packages, ceiling |
| `cargo-deny` | do the dependencies carry an advisory, a refused licence or a foreign source? | `DenyGate` | manifest, advisory-database fetch attempts |

- **The commit scoring** (`scores`): `LibraryScorer` exports the staged files of a repository's library crates and
  scores each with [`cargo-grip4rust`](https://crates.io/crates/cargo-grip4rust) and
  [`cargo-braintax4rust`](https://crates.io/crates/cargo-braintax4rust); `ScoreSheet` renders the block, and
  `MessageScoring` writes it into a commit message above its trailers, in place of an earlier one -- the support a
  `commit-msg` hook needs.
- **crap4rust's report** (`crap`): `CrapReportParser` finds the JSON report behind the test run's output.

Gates for [`cargo-stingy4rust`](https://crates.io/crates/cargo-stingy4rust) and
[`cargo-ripe4rust`](https://crates.io/crates/cargo-ripe4rust) are planned.

---

## How a repository uses it

The `xtask` depends on it, and its `main.rs` builds its stages from its own constants:

```toml
[dependencies]
serge4rust = "0.2"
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

`Stage` prints each gate's label as it starts it; a failure names the gate and says why, as the gate always has.
The commit scoring is `LibraryScorer::new(&runner, scratch, directory, crates).score()` -- `"crates"` and
`["core", ...]`, say -- its sheet rendered and handed to `MessageScoring::applied_to` with the message file git
passes the hook.

This repository's own [`xtask/src/main.rs`](xtask/src/main.rs) is a complete example: it runs the library's gates
over the library, and scores it.

---

## Quality gates

```sh
just stage1   # format, clippy and the tests
just stage2   # house rules, duplication, CRAP, mirrored tests, file risk, dependencies
```

A gate this library provides is a gate it holds itself to: stage 2 is its own `xtask`, running stern4rust over the
library and the xtask, and dry4rust, crap4rust, twin4rust, iceberg4rust and cargo-deny over the library. `just
hooks`, once a clone, has every commit message carry the library's grip and braintax.

---

## The name

A sergeant puts every recruit through the same drill. Serge is the cloth uniforms were cut from. `serge4rust`
puts every repository through the same drill, in the same uniform.

---

## License

MIT. See [LICENSE](./LICENSE).
