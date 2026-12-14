<!-- brand-kit:banner:start -->
<picture>
  <source media="(max-width: 640px)" srcset="./brand/banner-mobile.png">
  <img src="./brand/banner.png" alt="Rust crates for building CLIs and services quicker." width="1600">
</picture>
<!-- brand-kit:banner:end -->

# rust-common

[![CI](https://github.com/rtorcato/rust-common/actions/workflows/ci.yml/badge.svg)](https://github.com/rtorcato/rust-common/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

Rust crates for building CLIs and services quicker: the Rust counterpart to
[js-common](https://github.com/rtorcato/js-common).

> **Scaffold.** The repo is set up (workspace, CI, agent files) but ships no
> feature crates yet, and nothing is published. See [ROADMAP.md](ROADMAP.md).

## Crates

| Crate | Path | What it does |
|---|---|---|
| `example` | `crates/example` | Placeholder; the first real crate replaces it |

## Develop

`rust-toolchain.toml` pins the toolchain, so [rustup](https://rustup.rs) installs
the right one on first use.

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny check               # cargo install cargo-deny
```

CI (`.github/workflows/ci.yml`) runs the same checks. See
[CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md) to report a
vulnerability.

## License

[MIT](LICENSE)
