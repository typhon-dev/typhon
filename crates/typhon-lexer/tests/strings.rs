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

#[path = "fixtures/support.rs"]
mod fixtures;

use std::ops::Range;

use fixtures::{IMPLICIT_STRING_CONCAT, KindsFixture, TokensFixture, kinds, lexer, token, tokens};
use typhon_lexer::lexer::Lexer;
use typhon_lexer::rules;
use typhon_lexer::token::{Token, TokenKind};

#[rstest::rstest]
fn adjacent_string_literals_keep_separate_tokens(
    #[with(IMPLICIT_STRING_CONCAT)] kinds: KindsFixture,
) {
    assert_eq!(kinds.kinds, vec![TokenKind::StringLiteral, TokenKind::StringLiteral]);
}

#[rstest::rstest]
#[case::first(0, 0..3, "'a'", TokenKind::StringLiteral)]
#[case::second(1, 4..7, "'b'", TokenKind::StringLiteral)]
#[case::third(2, 8..13, "rb'c'", TokenKind::BytesLiteral)]
fn adjacent_token_spans(
    #[case] index: usize,
    #[case] span: Range<usize>,
    #[case] spelling: &str,
    #[case] kind: TokenKind,
    #[with("'a' 'b' rb'c'")] tokens: TokensFixture<'_>,
) {
    let tokens = tokens.tokens;

    assert_eq!(tokens.len(), 3);
    assert_eq!(tokens[index].kind, kind);
    assert_eq!(tokens[index].span, span);
    assert_eq!(tokens[index].lexeme, spelling);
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
fn lexes_bytes_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::BytesLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_f_double("f\"hello {name}\"")]
#[case::lowercase_f_single("f'hello {name}'")]
#[case::raw_format_rf("rf\"raw fmt {x}\"")]
#[case::raw_format_fr("fr\"raw fmt {x}\"")]
fn lexes_format_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::FmtStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("b\"\"\"hi\"\"\"")]
#[case::triple_single("b'''hi'''")]
#[case::raw_bytes_rb_triple("rb\"\"\"raw multi\"\"\"")]
#[case::raw_bytes_br_triple("br\"\"\"raw multi\"\"\"")]
fn lexes_multiline_bytes_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::MultilineBytesLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("f\"\"\"hi {x}\"\"\"")]
#[case::triple_single("f'''hi {x}'''")]
#[case::raw_format_rf_triple("rf\"\"\"raw multi {x}\"\"\"")]
#[case::raw_format_fr_triple("fr\"\"\"raw multi {x}\"\"\"")]
fn lexes_multiline_format_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::MultilineFmtStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("\"\"\"hello\"\"\"")]
#[case::triple_single("'''hello'''")]
#[case::raw_triple(r#"r"""a\n""""#)]
#[case::embedded_quotes(r#""""one"two""three""""#)]
#[case::with_newlines("\"\"\"line1\nline2\"\"\"")]
fn lexes_multiline_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::MultilineStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::triple_double("t\"\"\"hi {x}\"\"\"")]
#[case::triple_single("t'''hi {x}'''")]
#[case::raw_template_rt_triple("rt\"\"\"raw multi {x}\"\"\"")]
#[case::raw_template_tr_triple("tr\"\"\"raw multi {x}\"\"\"")]
fn lexes_multiline_template_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::MultilineTmplStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_r_double("r\"raw\\nstring\"")]
#[case::lowercase_r_single("r'raw\\nstring'")]
#[case::uppercase_r("R\"raw\"")]
fn lexes_raw_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::RawStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::double_quoted("\"hello\"")]
#[case::single_quoted("'hello'")]
#[case::empty_double("\"\"")]
#[case::empty_single("''")]
#[case::with_escape("\"hi\\nthere\"")]
fn lexes_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::StringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::lowercase_t_double("t\"hello {name}\"")]
#[case::lowercase_t_single("t'hello {name}'")]
#[case::raw_template_rt("rt\"raw tmpl {x}\"")]
#[case::raw_template_tr("tr\"raw tmpl {x}\"")]
fn lexes_template_string_literal(#[case] source: &str, #[with(source)] token: Token<'_>) {
    assert_eq!(token.kind, TokenKind::TmplStringLiteral, "{source:?}");
    assert_eq!(token.lexeme, source);
}

#[rstest::rstest]
#[case::odd_backslash(r"r'odd\'")]
#[case::unclosed_triple("b\"\"\"unfinished")]
fn rejects_unterminated_literals(#[case] text: &str, #[with(text)] mut lexer: Lexer<'_>) {
    assert!(lexer.next().is_none(), "{text:?}");
    assert_eq!(lexer.take_errors().len(), 1);
}

#[rstest::rstest]
#[case::raw_bytes(r"Br'\x21'", r"\x21")]
#[case::raw_format(r"rf'\n{x}'", r"\n{x}")]
#[case::raw_template(r"tr'\n{x}'", r"\n{x}")]
#[case::raw_triple("rb\"\"\"abc\"\"\"", "abc")]
#[case::escaped_quote(r"r'it\'s'", r"it\'s")]
fn unquotes_the_complete_prefix(
    #[case] text: &str,
    #[case] body: &str,
    #[with(text)] token: Token<'_>,
) {
    assert_eq!(token.lexeme, text);
    assert_eq!(token.lexeme_unquote(), body);
    assert_eq!(rules::extract_string_content(&token), body);
}
