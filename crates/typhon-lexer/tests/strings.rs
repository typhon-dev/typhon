//! Tests for string-literal token recognition.
//!
//! Covers every string-shaped `TokenKind`:
//!
//! - [`StringLiteral`](typhon_lexer::token::TokenKind::StringLiteral) and
//!   [`MultilineStringLiteral`](typhon_lexer::token::TokenKind::MultilineStringLiteral)
//! - [`FmtStringLiteral`](typhon_lexer::token::TokenKind::FmtStringLiteral) and
//!   [`MultilineFmtStringLiteral`](typhon_lexer::token::TokenKind::MultilineFmtStringLiteral)
//!   (including `rf` / `fr` raw-format prefixes)
//! - [`TmplStringLiteral`](typhon_lexer::token::TokenKind::TmplStringLiteral) and
//!   [`MultilineTmplStringLiteral`](typhon_lexer::token::TokenKind::MultilineTmplStringLiteral)
//!   (including `rt` / `tr` raw-template prefixes)
//! - [`RawStringLiteral`](typhon_lexer::token::TokenKind::RawStringLiteral)
//! - [`BytesLiteral`](typhon_lexer::token::TokenKind::BytesLiteral) and
//!   [`MultilineBytesLiteral`](typhon_lexer::token::TokenKind::MultilineBytesLiteral) (including
//!   `rb` / `br` raw-bytes prefixes)
//!
//! Implicit string concatenation (the
//! [`is_string_literal`](typhon_lexer::rules::is_string_literal) /
//! [`join_string_literals`](typhon_lexer::rules::join_string_literals) flow) is also
//! exercised.

#[path = "fixtures/support.rs"]
mod fixtures;

use fixtures::{IMPLICIT_STRING_CONCAT, first_token, kinds, tokens};
use typhon_lexer::rules;
use typhon_lexer::token::{Token, TokenKind};

//
// The lexer flags adjacent string-shaped tokens and emits a *combined* token
// (kind taken from the first string, span widened to cover both lexemes) on
// the second `next()` call. The first string token is still surfaced
// individually, so the resulting stream is `[s1, joined(s1+s2)]` rather than a
// single token. Tests below assert this exact shape so future refactors
// cannot silently drop or duplicate the join.

#[rstest::rstest]
fn adjacent_string_literals_emit_first_then_combined(
    #[with(IMPLICIT_STRING_CONCAT)] kinds: Vec<TokenKind>,
) {
    assert_eq!(
        kinds,
        vec![TokenKind::StringLiteral, TokenKind::StringLiteral],
        "expected first StringLiteral followed by a combined StringLiteral"
    );
}

#[rstest::rstest]
#[case::original_first_literal(0, 3)]
#[case::joined_literal_covers_both_originals(1, 7)]
fn concatenated_string_token_spans(#[case] index: usize, #[case] expected_end: usize) {
    let toks = tokens("\"a\" \"b\"");

    assert_eq!(toks.len(), 2, "expected two tokens, got {toks:?}");
    assert_eq!(toks[index].kind, TokenKind::StringLiteral);
    assert_eq!(toks[index].span.start, 0);
    assert_eq!(toks[index].span.end, expected_end);
}

#[rstest::rstest]
#[case::bytes(TokenKind::BytesLiteral)]
#[case::format(TokenKind::FmtStringLiteral)]
#[case::multiline_bytes(TokenKind::MultilineBytesLiteral)]
#[case::multiline_format(TokenKind::MultilineFmtStringLiteral)]
#[case::multiline_string(TokenKind::MultilineStringLiteral)]
#[case::multiline_template(TokenKind::MultilineTmplStringLiteral)]
#[case::raw(TokenKind::RawStringLiteral)]
#[case::string(TokenKind::StringLiteral)]
#[case::template(TokenKind::TmplStringLiteral)]
fn is_string_literal_recognises_every_string_kind(#[case] kind: TokenKind) {
    assert!(rules::is_string_literal(kind), "{kind:?} should be classified as a string literal");
}

#[rstest::rstest]
#[case::identifier(TokenKind::Identifier)]
#[case::integer(TokenKind::IntLiteral)]
#[case::plus(TokenKind::Plus)]
#[case::newline(TokenKind::Newline)]
fn is_string_literal_rejects_non_string_kinds(#[case] kind: TokenKind) {
    assert!(
        !rules::is_string_literal(kind),
        "{kind:?} should not be classified as a string literal"
    );
}

#[rstest::rstest]
#[case::lowercase_b_double("b\"bytes\"")]
#[case::lowercase_b_single("b'bytes'")]
#[case::raw_bytes_rb("rb\"raw bytes\"")]
#[case::raw_bytes_br("br\"raw bytes\"")]
fn lexes_bytes_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::BytesLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_f_double("f\"hello {name}\"")]
#[case::lowercase_f_single("f'hello {name}'")]
#[case::raw_format_rf("rf\"raw fmt {x}\"")]
#[case::raw_format_fr("fr\"raw fmt {x}\"")]
fn lexes_format_string_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::FmtStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("b\"\"\"hi\"\"\"")]
#[case::triple_single("b'''hi'''")]
#[case::raw_bytes_rb_triple("rb\"\"\"raw multi\"\"\"")]
#[case::raw_bytes_br_triple("br\"\"\"raw multi\"\"\"")]
fn lexes_multiline_bytes_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::MultilineBytesLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("f\"\"\"hi {x}\"\"\"")]
#[case::triple_single("f'''hi {x}'''")]
#[case::raw_format_rf_triple("rf\"\"\"raw multi {x}\"\"\"")]
#[case::raw_format_fr_triple("fr\"\"\"raw multi {x}\"\"\"")]
fn lexes_multiline_format_string_literal(
    #[case] source: &str,
    #[with(source)] first_token: Token<'_>,
) {
    assert_eq!(first_token.kind, TokenKind::MultilineFmtStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("\"\"\"hello\"\"\"")]
#[case::triple_single("'''hello'''")]
#[case::with_newlines("\"\"\"line1\nline2\"\"\"")]
fn lexes_multiline_string_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::MultilineStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("t\"\"\"hi {x}\"\"\"")]
#[case::triple_single("t'''hi {x}'''")]
#[case::raw_template_rt_triple("rt\"\"\"raw multi {x}\"\"\"")]
#[case::raw_template_tr_triple("tr\"\"\"raw multi {x}\"\"\"")]
fn lexes_multiline_template_string_literal(
    #[case] source: &str,
    #[with(source)] first_token: Token<'_>,
) {
    assert_eq!(first_token.kind, TokenKind::MultilineTmplStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_r_double("r\"raw\\nstring\"")]
#[case::lowercase_r_single("r'raw\\nstring'")]
#[case::uppercase_r("R\"raw\"")]
fn lexes_raw_string_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::RawStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::double_quoted("\"hello\"")]
#[case::single_quoted("'hello'")]
#[case::empty_double("\"\"")]
#[case::empty_single("''")]
#[case::with_escape("\"hi\\nthere\"")]
fn lexes_string_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::StringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_t_double("t\"hello {name}\"")]
#[case::lowercase_t_single("t'hello {name}'")]
#[case::raw_template_rt("rt\"raw tmpl {x}\"")]
#[case::raw_template_tr("tr\"raw tmpl {x}\"")]
fn lexes_template_string_literal(#[case] source: &str, #[with(source)] first_token: Token<'_>) {
    assert_eq!(first_token.kind, TokenKind::TmplStringLiteral, "{source:?}");
    assert_eq!(first_token.lexeme, source);
}
