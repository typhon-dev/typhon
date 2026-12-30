//! Tests for [`LexWarning`] variants produced by the lexer.
//!
//! [`LexWarning`] currently has a single variant, `Message`, used by the
//! lexer to flag mixed tabs and spaces in indentation. The variant is open
//! for future warnings (per the doc-comment in
//! [`crates/typhon-lexer/src/error.rs`](../../src/error.rs)).
//!
//! The tests here cover:
//!
//! - The `Message` variant fires for tab characters in indentation.
//! - Multiple offending tabs accumulate independent warnings.
//! - A tab used *outside* of indentation (for example, between tokens) does not produce a warning
//!   because logos skips it as whitespace.
//! - The constructor [`LexWarning::message`] preserves its inputs.

#[path = "fixtures/support.rs"]
mod fixtures;

use fixtures::{DiagnosticsFixture, diagnostics};
use typhon_lexer::error::LexWarning;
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
fn multiple_tab_characters_accumulate_separate_warnings(
    #[with("if True:\n\tpass\n\tx = 1")] diagnostics: DiagnosticsFixture,
) {
    // Two indented lines, each starting with a tab, should produce two
    // distinct warnings (one per offending tab).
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
fn tab_in_indentation_produces_message_warning(
    #[with("if True:\n\tpass")] diagnostics: DiagnosticsFixture,
) {
    // Tab character in indentation triggers the mixed-indent warning.
    let DiagnosticsFixture { warnings, .. } = diagnostics;

    assert!(
        warnings.iter().any(|w| matches!(w, LexWarning::Message { message, .. } if message.contains("mixing tabs and spaces"))),
        "expected at least one mixed-indent warning, got {warnings:?}"
    );
}
