//! Placeholder crate so the workspace has something to build and test.
//! The first real crate replaces it.

/// Returns a greeting for `name`.
#[must_use]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("Rust"), "Hello, Rust!");
    }
}
