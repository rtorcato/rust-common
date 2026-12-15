# rust-common

Cargo workspace of small, focused crates for building CLIs and services. The
Rust counterpart to js-common. One crate, `rust-common`, with a module per
cargo feature. Nothing published.

## Layout

- One crate, `crates/rust-common`, with each module behind a cargo feature of
  the same name (`text`, and so on). New modules go in `src/<module>.rs` with a
  `#[cfg(feature = "<module>")] pub mod <module>;` line in `lib.rs`. The crate
  must build with `--no-default-features` and with `--all-features`.
- Shared settings (edition, MSRV, licence, lints) live in the root `Cargo.toml`;
  members inherit them with `<key>.workspace = true` and `[lints] workspace = true`.
- Standard library first. Adding a third-party dependency needs a stated reason
  in the PR body, and it must pass `cargo deny check`.

## Code rules

- The toolchain is pinned in `rust-toolchain.toml`; `rust-version` in the root
  `Cargo.toml` is the oldest release supported. Don't use anything newer.
- `unsafe` is forbidden. Every public item has a doc comment.
- Library code returns `Result`; it doesn't panic, `unwrap` or `process::exit`.
- No global mutable state.

## Tests

- Unit tests sit next to the code in a `#[cfg(test)]` module; integration tests
  go in `crates/<name>/tests/`. Doc examples must compile and pass.

## Before you push

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny check               # cargo install cargo-deny
```

CI runs all of these; the required check is the `ci` gate job.

## Conventions

- Conventional Commits (`feat(<crate>): …`, `fix: …`, `chore(ci): …`).
- One issue per branch and PR; include `Closes #N`.
- Every TODO/FIXME references an issue: `// TODO(#42): …`.
- Commit `Cargo.lock`.
- Don't bump versions, tag, publish, or add release workflows. Releases are
  decided by the maintainer.
- GitHub Actions are pinned to a full commit SHA with the version in a
  trailing comment; Dependabot keeps them current.
