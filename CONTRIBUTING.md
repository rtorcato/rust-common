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

## Adding a crate

1. Create `crates/<name>/` with a `Cargo.toml` that inherits the workspace
   settings (copy `crates/example/Cargo.toml`).
2. Add crate docs, doc comments on every public item, and tests.
3. Add a row to the crate table in `README.md`.
4. Prefer the standard library. If you add a dependency, explain why in the PR.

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
