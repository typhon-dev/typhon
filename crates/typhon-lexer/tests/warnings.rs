//! Tests for [`LexWarning`] variants produced by the lexer.
//!
//! [`LexWarning`] currently has a single variant, `Message`, used by the
//! lexer to flag mixed tabs and spaces in indentation. The variant is open
//! for future warnings (per the doc-comment in
//! [`crates/typhon-lexer/src/error.rs`](../../src/error.rs)).
//!
//! The tests here cover:
//!
//! - The `Message` variant fires for mixed tabs and spaces in indentation.
//! - Multiple mixed lines accumulate independent warnings.
//! - A tab used *outside* of indentation (for example, between tokens) does not produce a warning
//!   because logos skips it as whitespace.
//! - The constructor [`LexWarning::message`] preserves its inputs.

#[path = "fixtures/support.rs"]
mod fixtures;

use fixtures::{DiagnosticsFixture, diagnostics};
use typhon_lexer::error::{LexError, LexWarning};
use typhon_source::types::{FileId, Position, SourceSpan};

#[test]
fn message_constructor_preserves_message_and_span() {
    let span = SourceSpan::new(Position::new(2, 1, 9), Position::new(2, 1, 9), FileId::new(1));
    let warn = LexWarning::message("hi", span);

    match warn {
        LexWarning::Message { message, span: got_span } => {
            assert_eq!(message, "hi");
            assert_eq!(got_span, span);
        }
    }
}

#[rstest::rstest]
#[case::equal_width("if x:\n\tpass\n        pass", 3, 12, "        ")]
#[case::increase("if x:\n    if y:\n\tpass", 3, 16, "\t")]
#[case::dedent("if x:\n\tif y:\n\t\tpass\n        pass", 4, 20, "        ")]
fn ambiguous_indentation_is_located(
    #[case] source: &str,
    #[case] line: usize,
    #[case] start: usize,
    #[case] prefix: &str,
    #[with(source)] diagnostics: DiagnosticsFixture,
) {
    let [LexError::InvalidSyntax { message, span }] = diagnostics.errors.as_slice() else {
        panic!("expected one located error: {diagnostics:?}");
    };

    assert!(message.contains("indentation"));
    assert_eq!(span.start, Position::new(line, 1, start));
    assert_eq!(span.end, Position::new(line, 1 + prefix.len(), start + prefix.len()));
    assert_eq!(&source[span.start.offset..span.end.offset], prefix);
}

#[rstest::rstest]
fn mixed_indentation_produces_message_warning(
    #[with("if True:\n \tpass")] diagnostics: DiagnosticsFixture,
) {
    // Mixed indentation triggers the mixed-indent warning.
    let DiagnosticsFixture { warnings, .. } = diagnostics;

    assert!(
        warnings.iter().any(|w| matches!(w, LexWarning::Message { message, .. } if message.contains("mixing tabs and spaces"))),
        "expected at least one mixed-indent warning, got {warnings:?}"
    );
}

#[rstest::rstest]
fn multiple_mixed_prefixes_accumulate_separate_warnings(
    #[with("if True:\n \tpass\n \tx = 1")] diagnostics: DiagnosticsFixture,
) {
    // Two indented lines, each mixing spaces and tabs, should produce two
    // distinct warnings (one per mixed prefix).
    let DiagnosticsFixture { warnings, .. } = diagnostics;

    assert_eq!(
        warnings.len(),
        2,
        "expected exactly two mixed-indent warnings (one per indented line), got {warnings:?}"
    );
}

#[rstest::rstest]
fn pure_space_indentation_produces_no_warning(
    #[with("if True:\n    pass")] diagnostics: DiagnosticsFixture,
) {
    let DiagnosticsFixture { warnings, .. } = diagnostics;

    assert!(warnings.is_empty(), "pure-space indent should not warn, got {warnings:?}");
}

#[rstest::rstest]
fn tab_between_tokens_is_not_warned_about(#[with("x\t=\t1")] diagnostics: DiagnosticsFixture) {
    // A tab between non-indent positions is treated as ordinary whitespace
    // by logos and should not produce a warning.
    let DiagnosticsFixture { warnings, .. } = diagnostics;

    assert!(
        warnings.is_empty(),
        "a tab between tokens (not in indentation) must not warn: {warnings:?}"
    );
}

#[rstest::rstest]
#[case::tabs("if True:\n\tpass\n\tx = 1")]
#[case::ignored_lines("if x:\n\ty\n \t# comment\n \t\n\tz")]
fn valid_tabs_are_clean(#[case] source: &str, #[with(source)] diagnostics: DiagnosticsFixture) {
    assert!(diagnostics.errors.is_empty(), "{source:?}");
    assert!(diagnostics.warnings.is_empty());
}
