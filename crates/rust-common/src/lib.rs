//! Small, dependency-free helpers for building CLIs and services.
//!
//! Each module sits behind a cargo feature of the same name:
//!
//! | Feature | Module | What it does |
//! |---|---|---|
//! | `text` (default) | [`text`] | Panic-free `truncate`, `mask`, `plural` and `printable` |
//! | `env` (default) | [`mod@env`] | Typed reads (`get`, `get_or`, `flag`), `require` and `is_ci` |

#[cfg(feature = "text")]
pub mod text;

#[cfg(feature = "env")]
pub mod env;
