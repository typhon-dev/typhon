//! Tests for indentation tracking: synthetic
//! [`Indent`](typhon_lexer::token::TokenKind::Indent) and
//! [`Dedent`](typhon_lexer::token::TokenKind::Dedent) generation.
//!
//! Covers:
//!
//! - Simple INDENT after a colon-introduced block
//! - Multi-level nested INDENT/DEDENT pairing
//! - DEDENT generation at end of file when the indent stack still has pending levels (no trailing
//!   newline)
//! - Blank lines and comment-only lines do *not* affect the indent stack
//! - Indentation tokens are suppressed inside brackets (implicit continuation)
//! - The [`calculate_indentation`](typhon_lexer::rules::calculate_indentation) helper reports
//!   tab-vs-space mixing

#[path = "fixtures/support.rs"]
mod fixtures;

use std::iter;

use fixtures::{
    EOF_TERMINATED_DEDENT,
    IMPLICIT_BRACKET_CONTINUATION,
    KindsFixture,
    NESTED_INDENT,
    TokensFixture,
    kinds,
    tokens,
};
use typhon_lexer::rules;
use typhon_lexer::token::TokenKind;

// Blank and comment-only lines do not change the indentation stack. Both statements stay
// inside the original block, even though the lexer emits intervening newlines.
#[rstest::rstest]
fn blank_line_inside_block_preserves_inner_tokens(
    #[with("if True:\n    pass\n\n    x = 1")] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;

    assert!(
        kinds.contains(&TokenKind::Pass),
        "first body token (pass) must survive the blank line: {kinds:?}"
    );
    assert!(
        kinds.contains(&TokenKind::Assign),
        "second body token (x = 1) must survive the blank line: {kinds:?}"
    );
}

#[rstest::rstest]
#[case::four_spaces("    foo", 4, false)]
#[case::tab_counts_as_eight_spaces("\tfoo", 8, false)]
#[case::next_tab_stop(" \tfoo", 8, true)]
#[case::empty_line("", 0, false)]
fn calculate_indentation_reports_level_and_mixing(
    #[case] line: &str,
    #[case] expected_level: usize,
    #[case] expected_mixed: bool,
) {
    let (level, mixed) = rules::calculate_indentation(line);

    assert_eq!(level, expected_level, "indentation level for {line:?}");
    assert_eq!(mixed, expected_mixed, "mixed-indentation flag for {line:?}");
}

#[rstest::rstest]
fn comment_only_line_preserves_inner_tokens_and_emits_no_comment_token(
    #[with("if True:\n    pass\n# top-level comment\n    x = 1")] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;

    assert!(
        kinds.contains(&TokenKind::Pass),
        "first body token must survive the comment line: {kinds:?}"
    );
    assert!(
        kinds.contains(&TokenKind::Assign),
        "second body token must survive the comment line: {kinds:?}"
    );
    assert!(
        !kinds.contains(&TokenKind::Comment),
        "comments use logos::skip and should never appear in the stream: {kinds:?}"
    );
}

#[rstest::rstest]
fn dedent_returns_to_outer_block(#[with("if True:\n    pass\noutside")] kinds: KindsFixture) {
    let kinds = kinds.kinds;
    let dedent_count = kinds.iter().filter(|k| **k == TokenKind::Dedent).count();

    assert!(dedent_count >= 1, "expected at least one DEDENT, got {kinds:?}");
    assert!(kinds.contains(&TokenKind::Identifier));
}

#[rstest::rstest]
fn eof_terminated_block_emits_dedent(#[with(EOF_TERMINATED_DEDENT)] kinds: KindsFixture) {
    let kinds = kinds.kinds;

    // Source ends inside an indented block; the lexer must emit a DEDENT
    // when the iterator is drained instead of leaving the indent stack
    // dangling.
    assert!(
        kinds.contains(&TokenKind::Dedent),
        "EOF inside an indented block should emit a DEDENT, got {kinds:?}"
    );
}

#[rstest::rstest]
fn indent_token_has_zero_length_span(tokens: TokensFixture<'_>) {
    let block_tokens = tokens.tokens;
    let indent = block_tokens
        .iter()
        .find(|t| t.kind == TokenKind::Indent)
        .expect("expected at least one INDENT token");

    assert_eq!(
        indent.span.start, indent.span.end,
        "INDENT is a synthetic token and should have a zero-length span"
    );
    assert_eq!(indent.lexeme, "");
}

#[rstest::rstest]
fn indented_block_emits_indent_token(kinds: KindsFixture) {
    let kinds = kinds.kinds;

    assert!(
        kinds.windows(2).any(|w| w == [TokenKind::Newline, TokenKind::Indent]),
        "expected an INDENT token after the introductory newline, got {kinds:?}"
    );
    assert!(kinds.contains(&TokenKind::Pass));
}

#[rstest::rstest]
fn list_literal_spans_lines_without_indent_tokens(
    #[with("x = [\n    1,\n    2,\n]")] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;

    assert!(!kinds.contains(&TokenKind::Indent));
    assert!(!kinds.contains(&TokenKind::Dedent));
}

#[rstest::rstest]
fn multi_level_dedent_emits_one_dedent_per_level(
    #[with("if True:\n    if False:\n        pass\n    x = 1\ny = 2")] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;
    let dedent_count = kinds.iter().filter(|k| **k == TokenKind::Dedent).count();

    // Two levels of nesting → at least two DEDENT tokens by EOF.
    assert!(
        dedent_count >= 2,
        "expected ≥2 DEDENT tokens for two-level nesting, got {dedent_count} in {kinds:?}"
    );
}

#[rstest::rstest]
fn nested_block_emits_two_indent_tokens(#[with(NESTED_INDENT)] kinds: KindsFixture) {
    let kinds = kinds.kinds;
    let indent_count = kinds.iter().filter(|k| **k == TokenKind::Indent).count();

    assert_eq!(indent_count, 2, "two-level nesting should emit two INDENT tokens, got {kinds:?}");
}

#[rstest::rstest]
fn newline_inside_brackets_does_not_emit_dedent(
    #[with(IMPLICIT_BRACKET_CONTINUATION)] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;

    assert!(
        !kinds.contains(&TokenKind::Dedent),
        "newlines inside `(`…`)` are implicit continuations: \
         no INDENT/DEDENT/Newline tokens should be emitted. got {kinds:?}"
    );
}

#[rstest::rstest]
fn newline_inside_brackets_does_not_emit_indent(
    #[with(IMPLICIT_BRACKET_CONTINUATION)] kinds: KindsFixture,
) {
    let kinds = kinds.kinds;

    assert!(
        !kinds.contains(&TokenKind::Indent),
        "newlines inside `(`…`)` are implicit continuations: \
         no INDENT/DEDENT/Newline tokens should be emitted. got {kinds:?}"
    );
}

#[rstest::rstest]
#[case::single_character("if x:\n    y\nz = 2\n", TokenKind::Identifier, 1)]
#[case::blank_line("if x:\n    pass\n\nz = 2\n", TokenKind::Pass, 2)]
#[case::comment("if x:\n\ty\n# comment\nz = 2\n", TokenKind::Identifier, 2)]
#[case::formfeed("if x:\n\x0c    y\nz = 2\n", TokenKind::Identifier, 1)]
fn suite_preserves_outer_assignment(
    #[case] source: &str,
    #[case] body: TokenKind,
    #[case] newlines: usize,
    #[with(source)] kinds: KindsFixture,
) {
    let mut expected = vec![
        TokenKind::If,
        TokenKind::Identifier,
        TokenKind::Colon,
        TokenKind::Newline,
        TokenKind::Indent,
        body,
    ];

    expected.extend(iter::repeat_n(TokenKind::Newline, newlines));
    expected.extend([
        TokenKind::Dedent,
        TokenKind::Identifier,
        TokenKind::Assign,
        TokenKind::IntLiteral,
        TokenKind::Newline,
    ]);

    assert_eq!(kinds.kinds, expected, "{source:?}");
}
