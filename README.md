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

> **Early.** One crate, `rust-common`, with a cargo feature per module. Nothing
> is published yet. See [ROADMAP.md](ROADMAP.md).

## Crates

| Crate | Path | What it does |
|---|---|---|
| `rust-common` | `crates/rust-common` | Small, dependency-free helpers, one cargo feature per module |

Modules of `rust-common` (each is a cargo feature of the same name):

| Module | Feature | What it does |
|---|---|---|
| `text` | `text` (default) | Panic-free `truncate`, `mask`, `plural` and `printable` |
| `env` | `env` (default) | Typed reads (`get`, `get_or`, `flag`), `require` and `is_ci` |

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
