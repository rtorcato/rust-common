# Contributing

Thanks for your interest in `rust-common`. It is a workspace of Rust crates for
CLIs and services; contributions that keep it small, idiomatic and
dependency-light are welcome.

## Setup

- [rustup](https://rustup.rs). `rust-toolchain.toml` selects the toolchain,
  `clippy` and `rustfmt`.
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny): `cargo install cargo-deny`.

## Checks

Run these before opening a PR. CI runs the same set.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny check
```

## Adding a module

1. Add `crates/rust-common/src/<module>.rs` and a cargo feature `<module>` in
   `crates/rust-common/Cargo.toml`, with
   `#[cfg(feature = "<module>")] pub mod <module>;` in `lib.rs`. Add the feature
   to `default` only if it costs nothing.
2. Add module docs, doc comments on every public item, tests and doc examples.
3. Add a row to the module table in `README.md`.
4. Prefer the standard library. If you add a dependency, explain why in the PR.

Adding a whole new crate is rare. Copy `crates/rust-common/Cargo.toml` so it
inherits the workspace settings.

## Commits and PRs

- [Conventional Commits](https://www.conventionalcommits.org/): `feat:`,
  `fix:`, `chore:`, `docs:`, `refactor:`, `test:`, `build:`, `ci:`, `perf:`.
  Use the crate as the scope: `feat(<crate>): …`.
- One issue per branch and PR, branched from `main`. Put `Closes #N` in the PR
  body.
- Every `TODO`/`FIXME` comment references an issue: `// TODO(#42): …`.

Releases are cut by the maintainer; contributors never tag or bump versions.

## Reporting bugs

Open an issue with a minimal reproduction, your Rust version (`rustc --version`)
and OS. Report security issues privately; see [SECURITY.md](SECURITY.md).
