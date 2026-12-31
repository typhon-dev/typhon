//! Tests for [`Token::span`](typhon_lexer::token::Token::span) start/end byte
//! offsets, parametrised over every token category.
//!
//! Token byte offsets are
//! the same offsets [`logos::Lexer::span`] would report for the underlying
//! byte slice plus the lexer's own synthetic-token bookkeeping.

#[path = "fixtures/support.rs"]
mod fixtures;

use fixtures::{IF_TRUE_PASS, TokenSelection, TokensFixture, lexer, token, tokens};
use typhon_lexer::error::LexError;
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::{Token, TokenKind};
use typhon_source::types::Source;

#[rstest::rstest]
#[case::spaced_assignment("x = 42 + y", 5)]
#[case::adjacent_tokens("x=42+y", 5)]
#[case::indented_block(IF_TRUE_PASS, 4)]
fn consecutive_token_spans_are_non_overlapping_and_monotonic(
    #[case] source: &str,
    #[case] expected_count: usize,
    #[with(source, TokenSelection::SourceOnly)] tokens: TokensFixture<'_>,
) {
    let real_tokens = tokens.tokens;

    assert_eq!(
        real_tokens.len(),
        expected_count,
        "unexpected tokens for {source:?}: {real_tokens:?}"
    );
    assert!(
        real_tokens.windows(2).all(|pair| pair[0].span.end <= pair[1].span.start),
        "consecutive token spans must not overlap for {source:?}: {real_tokens:?}"
    );
}

#[rstest::rstest]
#[case::keyword("def", 0, 3)]
#[case::identifier("foo_bar", 0, 7)]
#[case::int_literal("42", 0, 2)]
#[case::float_literal("3.14", 0, 4)]
#[case::operator("+=", 0, 2)]
#[case::delimiter("(", 0, 1)]
#[case::ellipsis("...", 0, 3)]
#[case::arrow("->", 0, 2)]
#[case::string("\"hi\"", 0, 4)]
#[case::raw_string("r\"hi\"", 0, 5)]
#[case::format_string("f\"hi {x}\"", 0, 9)]
#[case::bytes("b\"hi\"", 0, 5)]
fn first_token_span_matches_source_bounds(
    #[case] source: &str,
    #[case] expected_start: usize,
    #[case] expected_end: usize,
    #[with(source)] token: Token<'_>,
) {
    assert_eq!(token.span.start, expected_start, "{source:?} -> {token:?}");
    assert_eq!(token.span.end, expected_end, "{source:?} -> {token:?}");
}

#[rstest::rstest]
#[case::lf("# note\nx", "\n")]
#[case::crlf("# note\r\nx", "\r\n")]
#[case::cr("# note\rx", "\r")]
fn increments_line_once_after_comment(
    #[case] source: &str,
    #[case] ending: &str,
    #[with(source)] mut lexer: Lexer<'_>,
) {
    let newline = lexer.next().unwrap();
    let name = lexer.next().unwrap();

    assert_eq!(newline.kind, TokenKind::Newline);
    assert_eq!(newline.lexeme, ending);
    assert_eq!(newline.span, 6..6 + ending.len());
    assert_eq!(name.lexeme, "x");
    assert_eq!(name.span, source.len() - 1..source.len());
    assert_eq!(lexer.line(), 2);
    assert_eq!(lexer.column(), 2);
    assert_eq!(lexer.take_errors().len(), 0);
}

#[rstest::rstest]
#[case::multibyte_name("cafés", "é")]
#[case::skipped_spaces("x   $next", "$")]
#[case::multiline("'''a\né'''  $next", "$")]
fn invalid_token_ends_at_original_byte_boundary(
    #[case] source: &str,
    #[case] offending: &str,
    #[with(source)] mut lexer: Lexer<'_>,
) {
    let _ = lexer.by_ref().count();
    let end = lexer.byte_offset();
    let start = end - offending.len();

    assert_eq!(&source[start..end], offending);

    let expected = Source::new(source).get_line_column(start);
    let errors = lexer.take_errors();
    let [LexError::InvalidToken { line, column, .. }] = errors.as_slice() else {
        panic!("expected a single invalid token: {errors:?}");
    };

    assert_eq!((*line, *column), expected);
}

#[rstest::rstest]
#[case::assignment("x = 1")]
#[case::before_eof_dedent(IF_TRUE_PASS)]
fn last_real_token_span_end_equals_source_length(
    #[case] source: &str,
    #[with(source, TokenSelection::SourceOnly)] tokens: TokensFixture<'_>,
) {
    let real_tokens = tokens.tokens;
    let last_real = real_tokens.last().expect("expected at least one real token");

    assert_eq!(last_real.span.end, source.len());
}

#[rstest::rstest]
#[case::format("f\"\"\"hi\n{x}\n\"\"\"", TokenKind::MultilineFmtStringLiteral)]
#[case::plain("\"\"\"line1\nline2\nline3\"\"\"", TokenKind::MultilineStringLiteral)]
fn multiline_string_span_covers_all_lines(
    #[case] source: &str,
    #[case] expected: TokenKind,
    #[with(source)] token: Token<'_>,
) {
    assert_eq!(token.kind, expected);
    assert_eq!(token.span.start, 0);
    assert_eq!(token.span.end, source.len());
}

#[rstest::rstest]
fn nested_tabs_unwind_at_eof(#[with("\tx\n\t\ty")] tokens: TokensFixture<'_>) {
    let actual: Vec<_> =
        tokens.tokens.iter().map(|token| (token.kind, token.span.start, token.span.end)).collect();

    assert_eq!(actual, [
        (TokenKind::Indent, 0, 0),
        (TokenKind::Identifier, 1, 2),
        (TokenKind::Newline, 2, 3),
        (TokenKind::Indent, 3, 3),
        (TokenKind::Identifier, 5, 6),
        (TokenKind::Dedent, 6, 6),
        (TokenKind::Dedent, 6, 6)
    ]);
}

#[rstest::rstest]
#[case::dedent(TokenKind::Dedent)]
#[case::indent(TokenKind::Indent)]
fn synthetic_block_token_span_is_zero_length(#[case] kind: TokenKind, tokens: TokensFixture<'_>) {
    let block_tokens = tokens.tokens;
    let token = block_tokens
        .iter()
        .find(|token| token.kind == kind)
        .unwrap_or_else(|| panic!("expected {kind:?}"));

    assert_eq!(token.span.start, token.span.end, "{token:?}");
}
