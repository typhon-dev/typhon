//! Tests for [`Token::span`](typhon_lexer::token::Token::span) start/end byte
//! offsets, parametrised over every token category.
//!
//! Span tests assert only on `start` and `end` to avoid coupling to the
//! lexer's internal arithmetic (line/column tracking). The byte offsets are
//! the same offsets [`logos::Lexer::span`] would report for the underlying
//! byte slice plus the lexer's own synthetic-token bookkeeping.

#[path = "fixtures/support.rs"]
mod fixtures;

use fixtures::{IF_TRUE_PASS, TokenSelection, TokensFixture, token, tokens};
use typhon_lexer::token::{Token, TokenKind};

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
