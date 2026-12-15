//! Typed environment reads: [`get`], [`get_or`], [`flag`], [`require`] and [`is_ci`].
//!
//! The Rust counterpart to js-common's `env` helpers. Every free function reads
//! the process environment through [`Os`] and has a `*_from` twin that takes any
//! [`Source`], so tests can pass a `HashMap` instead of mutating the process
//! environment (`std::env::set_var` is `unsafe`, and this crate forbids
//! `unsafe`).
//!
//! An unset variable and an empty one are treated the same: both mean "not
//! provided".
//!
//! # Secrets
//!
//! Environment values are often secrets. Neither the [`Display`](fmt::Display)
//! nor the [`Debug`](fmt::Debug) output of [`Error`] contains the raw value or
//! the text of the wrapped parse error (which may repeat the value). The
//! `value` and `source` fields stay readable in code, and [`Error::source`]
//! returns `None` so an error-chain printer can't leak them either.
//!
//! [`Error::source`]: std::error::Error::source

use std::collections::HashMap;
use std::error::Error as StdError;
use std::ffi::OsString;
use std::fmt;
use std::hash::BuildHasher;
use std::str::FromStr;

/// Variables that signal a CI run, checked by [`is_ci`].
const CI_KEYS: [&str; 4] = ["CI", "CONTINUOUS_INTEGRATION", "BUILD_NUMBER", "RUN_ID"];

/// Where variables come from.
///
/// [`Os`] reads the process environment; a `HashMap<String, String>` works too,
/// which is what tests should use.
pub trait Source {
    /// Returns the raw value of `key`, or `None` when it is unset.
    fn get(&self, key: &str) -> Option<OsString>;
}

/// The process environment.
#[derive(Debug, Clone, Copy, Default)]
pub struct Os;

impl Source for Os {
    /// Returns `None` for a key that can't exist (empty, or containing `=` or
    /// NUL) instead of panicking like [`std::env::var_os`] does.
    fn get(&self, key: &str) -> Option<OsString> {
        if key.is_empty() || key.contains(['=', '\0']) {
            return None;
        }
        std::env::var_os(key)
    }
}

impl<S: BuildHasher> Source for HashMap<String, String, S> {
    fn get(&self, key: &str) -> Option<OsString> {
        HashMap::get(self, key).map(OsString::from)
    }
}

/// Why a variable could not be read as the requested type.
///
/// `Display` and `Debug` never print `value` or the text of `source`; see the
/// [module docs](self#secrets).
#[non_exhaustive]
pub enum Error {
    /// The value is not valid Unicode.
    NotUnicode {
        /// The variable name.
        key: String,
    },
    /// The value did not parse as the requested type.
    Parse {
        /// The variable name.
        key: String,
        /// The raw value. May be a secret: don't log it.
        value: String,
        /// The parse error. Its text may repeat `value`: don't log it.
        source: Box<dyn StdError + Send + Sync>,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUnicode { key } => {
                write!(f, "environment variable `{key}` is not valid unicode")
            }
            Self::Parse { key, .. } => {
                write!(f, "environment variable `{key}` could not be parsed")
            }
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUnicode { key } => f.debug_struct("NotUnicode").field("key", key).finish(),
            Self::Parse { key, .. } => f
                .debug_struct("Parse")
                .field("key", key)
                .field("value", &"<redacted>")
                .field("source", &"<redacted>")
                .finish(),
        }
    }
}

/// Deliberately has no `source()`: the wrapped error may repeat the value, and
/// error-chain printers would show it.
impl StdError for Error {}

/// Variables that [`require`] found unset or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing {
    /// The missing names, in the order they were asked for.
    pub keys: Vec<String>,
}

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "missing required environment variables: {}",
            self.keys.join(", ")
        )
    }
}

impl StdError for Missing {}

/// The error `flag` reports for an unrecognised spelling.
#[derive(Debug)]
struct ParseFlagError;

impl fmt::Display for ParseFlagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("expected one of 1/0, true/false, yes/no, on/off")
    }
}

impl StdError for ParseFlagError {}

/// Reads a non-empty value, or `None` when unset or empty.
fn read(source: &impl Source, key: &str) -> Result<Option<String>, Error> {
    match source.get(key) {
        None => Ok(None),
        Some(raw) if raw.is_empty() => Ok(None),
        Some(raw) => raw.into_string().map(Some).map_err(|_| Error::NotUnicode {
            key: key.to_owned(),
        }),
    }
}

/// Parses `key`'s value from `source`.
///
/// Unset or empty gives `Ok(None)`, a value that isn't Unicode gives
/// [`Error::NotUnicode`], and a failed parse gives [`Error::Parse`].
///
/// ```
/// use std::collections::HashMap;
/// use rust_common::env::get_from;
///
/// let vars = HashMap::from([("PORT".to_string(), "8080".to_string())]);
/// assert_eq!(get_from::<u16>(&vars, "PORT").unwrap(), Some(8080));
/// assert_eq!(get_from::<u16>(&vars, "HOST").unwrap(), None);
/// ```
///
/// # Errors
///
/// See above.
pub fn get_from<T>(source: &impl Source, key: &str) -> Result<Option<T>, Error>
where
    T: FromStr,
    T::Err: StdError + Send + Sync + 'static,
{
    let Some(value) = read(source, key)? else {
        return Ok(None);
    };
    match value.parse::<T>() {
        Ok(parsed) => Ok(Some(parsed)),
        Err(err) => Err(Error::Parse {
            key: key.to_owned(),
            value,
            source: Box::new(err),
        }),
    }
}

/// Parses `key`'s value from the process environment; see [`get_from`].
///
/// # Errors
///
/// As [`get_from`].
pub fn get<T>(key: &str) -> Result<Option<T>, Error>
where
    T: FromStr,
    T::Err: StdError + Send + Sync + 'static,
{
    get_from(&Os, key)
}

/// Like [`get_from`], falling back to `default` when unset or empty.
///
/// # Errors
///
/// As [`get_from`]; a value that is set but invalid is an error, not a
/// fallback.
pub fn get_or_from<T>(source: &impl Source, key: &str, default: T) -> Result<T, Error>
where
    T: FromStr,
    T::Err: StdError + Send + Sync + 'static,
{
    Ok(get_from(source, key)?.unwrap_or(default))
}

/// Like [`get`], falling back to `default` when unset or empty.
///
/// ```
/// use rust_common::env::get_or;
///
/// // This variable is not set, so the default wins.
/// let port: u16 = get_or("RUST_COMMON_DOC_EXAMPLE_PORT", 8080).unwrap();
/// assert_eq!(port, 8080);
/// ```
///
/// # Errors
///
/// As [`get_or_from`].
pub fn get_or<T>(key: &str, default: T) -> Result<T, Error>
where
    T: FromStr,
    T::Err: StdError + Send + Sync + 'static,
{
    get_or_from(&Os, key, default)
}

/// Spellings [`flag_from`] reads as `true`, then as `false`.
const TRUE_WORDS: [&str; 3] = ["1", "true", "yes"];
const FALSE_WORDS: [&str; 3] = ["0", "false", "no"];

/// Reads a lenient boolean: `1`/`0`, `true`/`false`, `yes`/`no` or `on`/`off`,
/// ignoring ASCII case.
///
/// Unset or empty gives `Ok(None)`; any other spelling is [`Error::Parse`].
///
/// ```
/// use std::collections::HashMap;
/// use rust_common::env::flag_from;
///
/// let vars = HashMap::from([("DEBUG".to_string(), "Yes".to_string())]);
/// assert_eq!(flag_from(&vars, "DEBUG").unwrap(), Some(true));
/// assert_eq!(flag_from(&vars, "QUIET").unwrap(), None);
/// ```
///
/// # Errors
///
/// [`Error::NotUnicode`] or [`Error::Parse`], as [`get_from`].
pub fn flag_from(source: &impl Source, key: &str) -> Result<Option<bool>, Error> {
    let Some(value) = read(source, key)? else {
        return Ok(None);
    };
    match parse_flag(&value) {
        Some(parsed) => Ok(Some(parsed)),
        None => Err(Error::Parse {
            key: key.to_owned(),
            value,
            source: Box::new(ParseFlagError),
        }),
    }
}

/// Reads a lenient boolean from the process environment; see [`flag_from`].
///
/// # Errors
///
/// As [`flag_from`].
pub fn flag(key: &str) -> Result<Option<bool>, Error> {
    flag_from(&Os, key)
}

fn parse_flag(value: &str) -> Option<bool> {
    let is = |words: &[&str; 3]| words.iter().any(|w| value.eq_ignore_ascii_case(w));
    if is(&TRUE_WORDS) || value.eq_ignore_ascii_case("on") {
        Some(true)
    } else if is(&FALSE_WORDS) || value.eq_ignore_ascii_case("off") {
        Some(false)
    } else {
        None
    }
}

/// Checks that every key in `keys` is set and non-empty, reporting all the
/// missing ones at once, in argument order.
///
/// ```
/// use std::collections::HashMap;
/// use rust_common::env::require_from;
///
/// let vars = HashMap::from([("A".to_string(), "1".to_string())]);
/// assert!(require_from(&vars, &["A"]).is_ok());
///
/// let missing = require_from(&vars, &["B", "A", "C"]).unwrap_err();
/// assert_eq!(missing.keys, ["B", "C"]);
/// ```
///
/// # Errors
///
/// [`Missing`], listing every unset or empty key.
pub fn require_from(source: &impl Source, keys: &[&str]) -> Result<(), Missing> {
    let keys: Vec<String> = keys
        .iter()
        .filter(|key| source.get(key).is_none_or(|v| v.is_empty()))
        .map(|key| (*key).to_owned())
        .collect();
    if keys.is_empty() {
        Ok(())
    } else {
        Err(Missing { keys })
    }
}

/// Checks the process environment; see [`require_from`].
///
/// ```
/// use rust_common::env::require;
///
/// let missing = require(&["RUST_COMMON_DOC_EXAMPLE_A", "RUST_COMMON_DOC_EXAMPLE_B"])
///     .unwrap_err();
/// assert_eq!(
///     missing.to_string(),
///     "missing required environment variables: RUST_COMMON_DOC_EXAMPLE_A, RUST_COMMON_DOC_EXAMPLE_B",
/// );
/// ```
///
/// # Errors
///
/// As [`require_from`].
pub fn require(keys: &[&str]) -> Result<(), Missing> {
    require_from(&Os, keys)
}

/// Whether `source` looks like a CI run: any of `CI`, `CONTINUOUS_INTEGRATION`,
/// `BUILD_NUMBER` or `RUN_ID` is set to something other than empty or a false
/// value (`0`, `false`, `no`, `off`, ignoring ASCII case).
///
/// ```
/// use std::collections::HashMap;
/// use rust_common::env::is_ci_from;
///
/// let ci = HashMap::from([("CI".to_string(), "true".to_string())]);
/// let not_ci = HashMap::from([("CI".to_string(), "false".to_string())]);
/// assert!(is_ci_from(&ci));
/// assert!(!is_ci_from(&not_ci));
/// ```
#[must_use]
pub fn is_ci_from(source: &impl Source) -> bool {
    CI_KEYS.iter().any(|key| {
        source
            .get(key)
            .is_some_and(|raw| !raw.is_empty() && raw.to_str().and_then(parse_flag) != Some(false))
    })
}

/// Whether the process environment looks like a CI run; see [`is_ci_from`].
#[must_use]
pub fn is_ci() -> bool {
    is_ci_from(&Os)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    /// A parse error that repeats its input, like many real ones do.
    #[derive(Debug)]
    struct Echo(String);
    impl fmt::Display for Echo {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "bad input {}", self.0)
        }
    }
    impl StdError for Echo {}
    impl FromStr for Echo {
        type Err = Self;
        fn from_str(s: &str) -> Result<Self, Self> {
            Err(Self(s.to_owned()))
        }
    }

    #[test]
    fn get_unset_empty_and_valid() {
        let v = vars(&[("EMPTY", ""), ("PORT", "8080")]);
        assert_eq!(get_from::<u16>(&v, "UNSET").unwrap(), None);
        assert_eq!(get_from::<u16>(&v, "EMPTY").unwrap(), None);
        assert_eq!(get_from::<u16>(&v, "PORT").unwrap(), Some(8080));
    }

    #[test]
    fn get_parse_error_carries_key_and_value() {
        let v = vars(&[("PORT", "x")]);
        let Err(Error::Parse { key, value, .. }) = get_from::<u16>(&v, "PORT") else {
            panic!("expected a parse error");
        };
        assert_eq!(key, "PORT");
        assert_eq!(value, "x");
    }

    #[test]
    fn get_or_unset_and_set() {
        let v = vars(&[("PORT", "9000")]);
        assert_eq!(get_or_from(&v, "UNSET", 80_u16).unwrap(), 80);
        assert_eq!(get_or_from(&v, "PORT", 80_u16).unwrap(), 9000);
        let bad = vars(&[("PORT", "x")]);
        assert!(get_or_from(&bad, "PORT", 80_u16).is_err());
    }

    #[test]
    fn flag_spellings() {
        for word in ["1", "true", "TRUE", "yes", "Yes", "on", "ON"] {
            let v = vars(&[("F", word)]);
            assert_eq!(flag_from(&v, "F").unwrap(), Some(true), "{word}");
        }
        for word in ["0", "false", "False", "no", "NO", "off", "Off"] {
            let v = vars(&[("F", word)]);
            assert_eq!(flag_from(&v, "F").unwrap(), Some(false), "{word}");
        }
        let v = vars(&[("E", "")]);
        assert_eq!(flag_from(&v, "E").unwrap(), None);
        assert_eq!(flag_from(&v, "UNSET").unwrap(), None);
    }

    #[test]
    fn flag_rejects_unknown_spelling() {
        let v = vars(&[("F", "maybe")]);
        assert!(matches!(flag_from(&v, "F"), Err(Error::Parse { .. })));
    }

    #[test]
    fn require_reports_every_missing_key_in_order() {
        let v = vars(&[("A", "1"), ("EMPTY", "")]);
        assert!(require_from(&v, &["A"]).is_ok());
        assert!(require_from(&v, &[]).is_ok());
        let missing = require_from(&v, &["Z", "A", "EMPTY", "Y"]).unwrap_err();
        assert_eq!(missing.keys, ["Z", "EMPTY", "Y"]);
        let shown = missing.to_string();
        assert!(shown.contains("Z, EMPTY, Y"), "{shown}");
    }

    #[test]
    fn is_ci_for_each_key() {
        for key in CI_KEYS {
            assert!(is_ci_from(&vars(&[(key, "1")])), "{key}");
            assert!(is_ci_from(&vars(&[(key, "true")])), "{key}");
        }
        // Any value that isn't a false word counts, as in `BUILD_NUMBER=42`.
        assert!(is_ci_from(&vars(&[("BUILD_NUMBER", "42")])));
        assert!(!is_ci_from(&vars(&[])));
        assert!(!is_ci_from(&vars(&[("CI", "")])));
    }

    #[test]
    fn is_ci_treats_false_values_as_not_ci() {
        for word in ["false", "FALSE", "0", "no", "off"] {
            assert!(!is_ci_from(&vars(&[("CI", word)])), "{word}");
        }
        // One false key doesn't hide another that is set.
        assert!(is_ci_from(&vars(&[("CI", "false"), ("RUN_ID", "7")])));
    }

    #[test]
    fn os_source_does_not_panic_on_impossible_keys() {
        for key in ["", "A=B", "A\0B"] {
            assert_eq!(Os.get(key), None);
        }
        assert_eq!(get::<u16>("RUST_COMMON_TEST_SURELY_UNSET").unwrap(), None);
        assert!(require(&["RUST_COMMON_TEST_SURELY_UNSET"]).is_err());
    }

    #[test]
    fn error_display_and_debug_never_print_the_value_or_source() {
        let secret = "s3cr3t-token";
        let v = vars(&[("TOKEN", secret)]);
        let err = get_from::<Echo>(&v, "TOKEN").unwrap_err();

        // The source error does repeat the value ...
        let Error::Parse { value, source, .. } = &err else {
            panic!("expected a parse error");
        };
        assert_eq!(value, secret);
        assert!(source.to_string().contains(secret));

        // ... but neither output of the wrapper does.
        for shown in [
            err.to_string(),
            format!("{err:?}"),
            format!("{err:#?}"),
            format!("{:?}", Some(&err)),
        ] {
            assert!(!shown.contains(secret), "{shown}");
            assert!(!shown.contains("bad input"), "{shown}");
            assert!(shown.contains("TOKEN"), "{shown}");
        }
        assert!(StdError::source(&err).is_none());
    }

    #[test]
    fn flag_error_never_prints_the_value() {
        let v = vars(&[("F", "hunter2")]);
        let err = flag_from(&v, "F").unwrap_err();
        for shown in [err.to_string(), format!("{err:?}")] {
            assert!(!shown.contains("hunter2"), "{shown}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn not_unicode_is_reported() {
        use std::os::unix::ffi::OsStringExt;

        struct Raw(OsString);
        impl Source for Raw {
            fn get(&self, _key: &str) -> Option<OsString> {
                Some(self.0.clone())
            }
        }

        let source = Raw(OsString::from_vec(vec![0x66, 0x6f, 0x80]));
        let err = get_from::<String>(&source, "BAD").unwrap_err();
        assert!(matches!(&err, Error::NotUnicode { key } if key == "BAD"));
        assert!(err.to_string().contains("BAD"));
        assert!(matches!(
            flag_from(&source, "BAD"),
            Err(Error::NotUnicode { .. })
        ));
        // A non-unicode value still counts as set.
        assert!(require_from(&source, &["BAD"]).is_ok());
        assert!(is_ci_from(&source));
    }
}
