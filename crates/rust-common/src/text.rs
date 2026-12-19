//! Panic-free text helpers: [`truncate`], [`mask`], [`plural`] and [`printable`].
//!
//! The Rust counterpart to js-common's `strings` module. Lengths count `char`s
//! (Unicode scalar values), not bytes or grapheme clusters, so nothing here can
//! split a multi-byte character or panic on a byte index.

use std::borrow::Cow;
use std::ops::Range;

/// Shortens `s` to at most `max` chars, ending in `…` when it was cut.
///
/// The ellipsis counts towards `max`. Borrows `s` when it already fits. With
/// `max == 0` a longer string becomes empty. Never panics.
///
/// ```
/// use rust_common::text::truncate;
///
/// assert_eq!(truncate("héllo wörld", 6), "héllo…");
/// assert_eq!(truncate("short", 10), "short");
/// ```
#[must_use]
pub fn truncate(s: &str, max: usize) -> Cow<'_, str> {
    // Byte offset of the first char past `max`, if there is one.
    if s.char_indices().nth(max).is_none() {
        return Cow::Borrowed(s);
    }
    let Some(keep) = max.checked_sub(1) else {
        return Cow::Owned(String::new());
    };
    let mut out: String = s.chars().take(keep).collect();
    out.push('…');
    Cow::Owned(out)
}

/// Replaces the chars of `s` at char indices `range` with `with`.
///
/// The range is clamped to the string, and an empty or reversed range changes
/// nothing. Never panics.
///
/// ```
/// use rust_common::text::mask;
///
/// assert_eq!(mask("4111111111111111", 0..12, '*'), "************1111");
/// ```
#[must_use]
pub fn mask(s: &str, range: Range<usize>, with: char) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| if range.contains(&i) { with } else { c })
        .collect()
}

/// Returns `word` when `count` is 1, otherwise `plural`, or `word` plus `s`
/// when no explicit plural is given.
///
/// ```
/// use rust_common::text::plural;
///
/// assert_eq!(plural("file", 1, None), "file");
/// assert_eq!(plural("file", 3, None), "files");
/// assert_eq!(plural("child", 2, Some("children")), "children");
/// ```
#[must_use]
pub fn plural<'a>(word: &'a str, count: u64, plural: Option<&'a str>) -> Cow<'a, str> {
    if count == 1 {
        Cow::Borrowed(word)
    } else if let Some(p) = plural {
        Cow::Borrowed(p)
    } else {
        Cow::Owned(format!("{word}s"))
    }
}

/// Drops control chars ([`char::is_control`], which includes ESC) so untrusted
/// text can't inject terminal escape sequences. Also drops the bidi controls
/// (U+061C, U+200E, U+200F, U+202A to U+202E, U+2066 to U+2069) and the
/// invisible U+200B, U+2060 and U+FEFF, which can reorder or hide text in logs.
/// U+200C and U+200D stay: scripts and emoji sequences need them.
///
/// Only the ESC byte goes, so the rest of an escape sequence (`[31m`) stays as
/// harmless visible text. Newlines and tabs are control chars and are dropped
/// too; split on lines before calling this if you need them. Borrows `s` when
/// there is nothing to drop.
///
/// ```
/// use rust_common::text::printable;
///
/// assert_eq!(printable("\x1b[31mred\x1b[0m"), "[31mred[0m");
/// assert_eq!(printable("clean"), "clean");
/// ```
#[must_use]
pub fn printable(s: &str) -> Cow<'_, str> {
    if !s.chars().any(is_unprintable) {
        return Cow::Borrowed(s);
    }
    Cow::Owned(s.chars().filter(|c| !is_unprintable(*c)).collect())
}

/// Control chars, bidi controls and invisible zero-width chars.
fn is_unprintable(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{061C}'
                | '\u{200B}'
                | '\u{200E}'
                | '\u{200F}'
                | '\u{202A}'..='\u{202E}'
                | '\u{2060}'
                | '\u{2066}'..='\u{2069}'
                | '\u{FEFF}'
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLES: [&str; 6] = [
        "",
        "hello world",
        "héllo wörld",
        "😀😀😀😀😀",
        "日本語のテキスト",
        "e\u{301}e\u{301}e\u{301} 👨‍👩‍👧",
    ];

    #[test]
    fn truncate_ascii() {
        assert_eq!(truncate("hello world", 8), "hello w…");
    }

    #[test]
    fn truncate_multibyte() {
        assert_eq!(truncate("héllo wörld", 6), "héllo…");
    }

    #[test]
    fn truncate_emoji() {
        assert_eq!(truncate("😀😀😀😀", 3), "😀😀…");
    }

    #[test]
    fn truncate_max_zero_and_one() {
        assert_eq!(truncate("hello", 0), "");
        assert_eq!(truncate("hello", 1), "…");
        assert_eq!(truncate("", 0), "");
    }

    #[test]
    fn truncate_borrows_when_it_fits() {
        assert!(matches!(truncate("hello", 5), Cow::Borrowed(_)));
        assert!(matches!(truncate("hello", 50), Cow::Borrowed(_)));
        assert!(matches!(truncate("héllo", 5), Cow::Borrowed(_)));
        assert!(matches!(truncate("hello", 4), Cow::Owned(_)));
    }

    #[test]
    fn truncate_never_panics_or_overflows_max() {
        for s in SAMPLES {
            for max in 0..=12 {
                let out = truncate(s, max);
                assert!(out.chars().count() <= max, "{s:?} at {max} gave {out:?}");
            }
        }
    }

    #[test]
    fn mask_card_number() {
        assert_eq!(mask("4111111111111111", 0..12, '*'), "************1111");
    }

    #[test]
    fn mask_multibyte() {
        assert_eq!(mask("héllo", 1..3, '#'), "h##lo");
    }

    #[test]
    fn mask_range_past_the_end() {
        assert_eq!(mask("abc", 1..10, '*'), "a**");
        assert_eq!(mask("abc", 5..10, '*'), "abc");
    }

    #[test]
    fn mask_empty_or_reversed_range() {
        assert_eq!(mask("abc", 1..1, '*'), "abc");
        let (start, end) = (2, 1);
        assert_eq!(mask("abc", start..end, '*'), "abc");
        assert_eq!(mask("", 0..3, '*'), "");
    }

    #[test]
    fn plural_counts() {
        assert_eq!(plural("file", 0, None), "files");
        assert_eq!(plural("file", 1, None), "file");
        assert_eq!(plural("file", 2, None), "files");
    }

    #[test]
    fn plural_explicit() {
        assert_eq!(plural("child", 0, Some("children")), "children");
        assert_eq!(plural("child", 1, Some("children")), "child");
        assert_eq!(plural("child", 2, Some("children")), "children");
    }

    #[test]
    fn printable_drops_control_chars() {
        assert_eq!(printable("\x1b[31mred\x1b[0m"), "[31mred[0m");
        assert!(!printable("a\x1bb\x07c\0d").contains(char::is_control));
        assert_eq!(printable("a\x1bb\x07c\0d"), "abcd");
    }

    #[test]
    fn printable_drops_bidi_and_zero_width_chars() {
        assert_eq!(
            printable("a\u{202E}b\u{2066}c\u{200B}d\u{FEFF}e\u{2060}f"),
            "abcdef"
        );
        assert_eq!(printable("x\u{200E}\u{200F}\u{061C}y"), "xy");
    }

    #[test]
    fn printable_keeps_joiners() {
        let s = "👨\u{200D}👩 a\u{200C}b";
        assert!(matches!(printable(s), Cow::Borrowed(_)));
    }

    #[test]
    fn printable_borrows_clean_input() {
        assert!(matches!(printable("héllo 😀"), Cow::Borrowed(_)));
        assert!(matches!(printable(""), Cow::Borrowed(_)));
    }
}
