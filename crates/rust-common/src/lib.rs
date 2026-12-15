//! Small, dependency-free helpers for building CLIs and services.
//!
//! Each module sits behind a cargo feature of the same name:
//!
//! | Feature | Module | What it does |
//! |---|---|---|
//! | `text` (default) | [`text`] | Panic-free `truncate`, `mask`, `plural` and `printable` |

#[cfg(feature = "text")]
pub mod text;
