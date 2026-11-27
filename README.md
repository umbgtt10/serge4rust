# serge4rust

**The house's quality gates as a library. Every repository runs the same drill.**

Every repository in this family runs the same stages: formatting, lints and tests, then a line of `*4rust` tools
and `cargo-deny`, each a gate in a staged sequence driven by the repository's `xtask`. And every repository
carries its own copy of that drill. Twenty-two copies today, about 45 files recurring across them, the same file
in up to a dozen drifted versions. A tool release means editing every copy by hand; a fix made in one copy never
reaches the others.

`serge4rust` will hold the drill once.

**Status: design.** Version 0.1.0 holds the name and carries no API. The first release with one is 0.2.0. The
plan is in [`docs/DESIGN.md`](docs/DESIGN.md).

---

## What serge4rust will hold

- **The machinery:** the gate trait, the staged sequence, the command runner, and the failures they report.
- **A gate for each tool,** configurable where repositories legitimately differ:

| Tool | Asks |
|---|---|
| [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust) | do the house coding rules hold? |
| [`cargo-dry4rust`](https://crates.io/crates/cargo-dry4rust) | did this change add duplicated code? |
| [`cargo-crap4rust`](https://crates.io/crates/cargo-crap4rust) | is any function complex and untested? |
| [`cargo-twin4rust`](https://crates.io/crates/cargo-twin4rust) | does every source file have its mirrored test file? |
| [`cargo-iceberg4rust`](https://crates.io/crates/cargo-iceberg4rust) | is any file's private implementation risk too high? |
| [`cargo-stingy4rust`](https://crates.io/crates/cargo-stingy4rust) | did a change move a recorded resource budget? |
| [`cargo-ripe4rust`](https://crates.io/crates/cargo-ripe4rust) | which upgrades are ripe, which need a person, which are ripening? |
| `cargo-deny` | do the dependencies carry an advisory, a refused licence or a foreign source? |

- **The commit scoring** ([`cargo-grip4rust`](https://crates.io/crates/cargo-grip4rust),
  [`cargo-braintax4rust`](https://crates.io/crates/cargo-braintax4rust)) and the hook that writes it into every
  commit message.

An `xtask` keeps only what is its own: which gates its stages run, and in what order.

---

## The name

A sergeant puts every recruit through the same drill. Serge is the cloth uniforms were cut from. `serge4rust`
puts every repository through the same drill, in the same uniform.

---

## License

MIT. See [LICENSE](./LICENSE).
