//! Literal spellings, decoded payloads and diagnostic spans.

#[path = "fixtures/parsers.rs"]
pub mod fixtures;

use std::ops::Range;

use fixtures::parser;
use typhon_ast::expressions::{
    FmtStringExpr,
    FmtStringPart,
    GroupingExpr,
    LiteralExpr,
    LiteralValue,
};
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::{Diagnostic, DiagnosticLevel};
use typhon_parser::parser::Parser;

#[rstest::rstest]
#[case::plain("b'hi'", b"hi")]
#[case::escaped(r#"b"\xff\000\n""#, b"\xff\0\n")]
#[case::raw(r"rb'\xff'", br"\xff")]
#[case::reversed_prefix(r"Br'\x41'", br"\x41")]
#[case::triple("b'''a\r\nb'''", b"a\nb")]
#[case::raw_triple(r#"rb"""\t""""#, br"\t")]
#[case::adjacent(r"b'\x41' rb'\n' b'B'", br"A\nB")]
fn bytes_preserve_spelling_and_value(
    #[case] text: &'static str,
    #[case] expected: &[u8],
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();
    let LiteralValue::Bytes(value) = &node.kind else { panic!("expected bytes: {node:?}") };

    assert_eq!(value, expected);
    assert_eq!(parser.ast().resolve(node.raw_value), Some(text));
    assert_eq!(Range::from(parser.get_node_span(id).unwrap()), 0..text.len());
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn comments_inside_parentheses_keep_adjacent_text_on_one_logical_line(
    #[with("('a' # gap\n 'b')")] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let group = ast.get_as::<GroupingExpr>(root).unwrap();
    let node = ast.get_as::<LiteralExpr>(group.expression).unwrap();
    let LiteralValue::String(value) = node.kind else { panic!("expected text") };

    assert_eq!(ast.resolve(value), Some("ab"));
    assert_eq!(ast.resolve(node.raw_value), Some("'a' # gap\n 'b'"));
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::all_zero("00", 0)]
#[case::ordinary("10", 10)]
fn decimal_integers_allow_zero_padding_only_for_zero(
    #[case] text: &'static str,
    #[case] expected: i64,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();

    assert!(matches!(node.kind, LiteralValue::Int(value) if value == expected));
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
#[case::escaped(r"f'\n{x}\x21'", "\n", "!")]
#[case::raw(r"rf'\n{x}\x21'", r"\n", r"\x21")]
fn formatted_segments_keep_original_field_offsets(
    #[case] text: &'static str,
    #[case] before: &str,
    #[case] after: &str,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let node = parser.ast().get_as::<FmtStringExpr>(id).unwrap();
    let [
        FmtStringPart::Literal(left),
        FmtStringPart::Expression(field),
        FmtStringPart::Literal(right),
    ] = node.parts.as_slice()
    else {
        panic!("unexpected parts")
    };

    assert_eq!(left, before);
    assert_eq!(right, after);
    assert_eq!(&text[Range::from(parser.get_node_span(*field).unwrap())], "x");
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn logical_newline_preserves_separate_literals(#[with("'a'\n'b'")] mut parser: Parser<'static>) {
    let id = parser.parse_expression().unwrap();
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();

    assert_eq!(parser.ast().resolve(node.raw_value), Some("'a'"));
    assert!(parser.check(TokenKind::Newline));
    assert_eq!(parser.peek_token().lexeme, "'b'");
}

#[rstest::rstest]
#[case::text(r"'\400'", 1)]
#[case::bytes(r"b'\400'", 2)]
fn oversized_octal_escape_warns_without_confusing_bytes_and_text(
    #[case] text: &'static str,
    #[case] offset: usize,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();
    let [warning] = parser.diagnostics().diagnostics() else { panic!("expected one warning") };

    match &node.kind {
        LiteralValue::String(value) if offset == 1 => {
            assert_eq!(parser.ast().resolve(*value), Some("Ā"));
        }
        LiteralValue::Bytes(bytes) if offset == 2 => assert_eq!(bytes, &[0]),
        other => panic!("unexpected octal literal: {other:?}"),
    }

    assert_eq!(warning.level, DiagnosticLevel::Warning);
    assert_eq!(warning.span.byte_range(), offset..offset + 4);
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest::rstest]
#[case::leading_zero("01", 0..2, "leading zero")]
#[case::several_zeroes("0002", 0..4, "leading zero")]
#[case::non_ascii_bytes("b'é'", 2..4, "ASCII")]
#[case::raw_non_ascii_bytes("rb'é'", 3..5, "ASCII")]
#[case::mixed("'x' b'y'", 4..8, "mix")]
#[case::reversed_mix("b'x' 'y'", 5..8, "mix")]
#[case::short_newline("'a\nb'", 2..3, "newline")]
#[case::short_crlf("b'a\r\nb'", 3..5, "newline")]
#[case::short_raw("r'a\rb'", 3..4, "newline")]
#[case::hex_digit(r"'\xZ1'", 1..4, "hex")]
#[case::truncated_hex(r"b'\x1'", 2..5, "hex")]
#[case::after_unicode(r"'é\xZ1'", 3..6, "hex")]
#[case::truncated_unicode(r"'\u123'", 1..6, "hex")]
#[case::out_of_range(r"'\U00110000'", 1..11, "Unicode")]
#[case::surrogate(r"'\ud800'", 1..7, "Unicode")]
#[case::named(r"'\N{SNOWMAN}'", 1..3, "named")]
#[case::formatted(r"f'{a}\xZ1'", 5..8, "hex")]
#[case::template(r"t'\xZ1{a}'", 2..5, "hex")]
fn rejects_invalid_or_unsupported_literals(
    #[case] text: &'static str,
    #[case] invalid: Range<usize>,
    #[case] message: &str,
    #[with(text)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(text));

    assert_eq!(diagnostic.span.byte_range(), invalid);
    assert!(diagnostic.message.contains(message), "{diagnostic:?}");
}

#[rstest::rstest]
#[case::escaped(r#""\n\t\r\\\'\"""#, "\n\t\r\\'\"")]
#[case::hex_and_octal(r"'\xE9\101'", "éA")]
#[case::unicode(r"'\u03bb\U0001F600'", "λ😀")]
#[case::raw(r"r'\n\xZ1'", r"\n\xZ1")]
#[case::raw_quote(r"r'it\'s'", r"it\'s")]
#[case::raw_triple(r#"r"""a\n""""#, r"a\n")]
#[case::multiline("'''a\r\nb\rc'''", "a\nb\nc")]
#[case::continuation("'a\\\nb'", "ab")]
#[case::raw_continuation("r'a\\\nb'", "a\\\nb")]
#[case::adjacent(r"'a' 'b'", "ab")]
#[case::different_prefixes(r"r'\t' '\t'", "\\t\t")]
#[case::once(r"'\\x41'", r"\x41")]
fn text_preserves_spelling_and_value(
    #[case] text: &'static str,
    #[case] expected: &str,
    #[with(text)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().expect(text);
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();
    let LiteralValue::String(value) = node.kind else { panic!("expected text: {node:?}") };

    assert_eq!(parser.ast().resolve(value), Some(expected));
    assert_eq!(parser.ast().resolve(node.raw_value), Some(text));
    assert_eq!(Range::from(parser.get_node_span(id).unwrap()), 0..text.len());
    assert!(parser.check(TokenKind::EndOfFile));
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn unknown_escape_preserves_characters_with_warning(#[with(r"'\q'")] mut parser: Parser<'static>) {
    let id = parser.parse_expression().unwrap();
    let node = parser.ast().get_as::<LiteralExpr>(id).unwrap();
    let LiteralValue::String(value) = node.kind else { panic!("expected text") };
    let [warning] = parser.diagnostics().diagnostics() else { panic!("expected one warning") };

    assert_eq!(parser.ast().resolve(value), Some(r"\q"));
    assert_eq!(warning.level, DiagnosticLevel::Warning);
    assert_eq!(warning.span.byte_range(), 1..3);
    assert!(parser.check(TokenKind::EndOfFile));
}
