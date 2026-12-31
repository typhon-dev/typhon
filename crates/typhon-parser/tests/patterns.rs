//! Tests for pattern parsing through match statements.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use std::ops::Range;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::expressions::AttributeExpr;
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_ast::patterns::{
    AsPattern,
    LiteralPattern,
    MappingPattern,
    MatchCase,
    MatchStmt,
    OrPattern,
};
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

#[rstest::rstest]
fn dotted_mapping_keys_preserve_the_receiver(
    #[from(parser_source)]
    #[with("patterns", "mapping_dotted_key")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_statement().expect(source.text);
    let ast = parser.ast();
    let statement = ast.get_as::<MatchStmt>(root).unwrap();
    let case = ast.get_as::<MatchCase>(statement.cases[0]).unwrap();
    let mapping = ast.get_as::<MappingPattern>(case.pattern).unwrap();
    let key = mapping.items[0].key;

    assert!(ast.get_as::<AttributeExpr>(key).is_ok());
    assert_eq!(ast.get_parent(key), Some(case.pattern));
    assert_eq!(&source.text[Range::from(parser.get_node_span(key).unwrap())], "pkg.Keys.item");
    assert_eq!(
        &source.text[Range::from(parser.get_node_span(case.pattern).unwrap())],
        "{pkg.Keys.item: x, **rest}"
    );
}

#[rstest::rstest]
fn literal_guard_belongs_to_the_case(
    #[from(parser_source)]
    #[with("patterns", "guarded_literal")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_statement().expect(source.text);
    let ast = parser.ast();
    let statement = ast.get_as::<MatchStmt>(root).unwrap();
    let case = ast.get_as::<MatchCase>(statement.cases[0]).unwrap();

    assert!(ast.get_as::<LiteralPattern>(case.pattern).is_ok());
    assert_eq!(
        &source.text[Range::from(parser.get_node_span(case.guard.unwrap()).unwrap())],
        "ready"
    );
}

#[rstest::rstest]
#[case::capture("or_capture", "1 | 2", false)]
#[case::guard("guarded_alternatives", "1 | 2", true)]
#[case::group("grouped_alternatives", "1 | 2", false)]
#[case::grouped_last("grouped_last", "1 | (2)", false)]
#[case::signed("signed_alternatives", "-1 | +2", false)]
fn or_pattern_binds_before_capture(
    #[case] name: &'static str,
    #[case] alternatives: &str,
    #[case] guarded: bool,
    #[from(parser_source)]
    #[with("patterns", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_statement().expect(name);
    let ast = parser.ast();
    let statement = ast.get_as::<MatchStmt>(root).unwrap();
    let case = ast.get_as::<MatchCase>(statement.cases[0]).unwrap();
    let capture = ast.get_as::<AsPattern>(case.pattern).unwrap();
    let choices = ast.get_as::<OrPattern>(capture.pattern).unwrap();

    assert_eq!(case.guard.is_some(), guarded);
    assert_eq!(choices.patterns.len(), 2);
    assert!(choices.patterns.iter().all(|&id| ast.get_as::<LiteralPattern>(id).is_ok()
        && ast.get_parent(id) == Some(capture.pattern)));
    assert_eq!(ast.get_parent(capture.pattern), Some(case.pattern));
    assert_eq!(
        &source.text[Range::from(parser.get_node_span(capture.pattern).unwrap())],
        alternatives
    );
    assert_eq!(&source.text[Range::from(parser.get_node_span(capture.name).unwrap())], "n");
    assert!(parser.diagnostics().is_empty());
}

// Grammar: match `pattern` alternatives in section 7, exercised through `match_statement`.
#[rstest::rstest]
#[case::as_pattern("as_pattern")]
#[case::class_keywords("class_keywords")]
#[case::class_positionals("class_positionals")]
#[case::guarded_case("guarded_case")]
#[case::identifier_binding("identifier_binding")]
#[case::mapping_key_value("mapping_key_value")]
#[case::mapping_rest("mapping_rest")]
#[case::multiple_cases("multiple_cases")]
#[case::nested_sequence("nested_sequence")]
#[case::numeric_literal("numeric_literal")]
#[case::or_pattern("or_pattern")]
#[case::sequence_list("sequence_list")]
#[case::sequence_starred("sequence_starred")]
#[case::sequence_tuple("sequence_tuple")]
#[case::string_literal("string_literal")]
#[case::wildcard("wildcard")]
fn parses_match_pattern(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("patterns", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let stmt_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("match pattern fixture {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let node = parser.ast().get_node(stmt_id).expect("match node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(matches!(node.data, AnyNode::MatchStmt(_)), "unexpected node for {fixture_name:?}");
}

#[rstest::rstest]
#[case::bare_name("mapping_bare_key")]
#[case::call("mapping_call_key")]
#[case::calculation("mapping_computed_key")]
#[case::rest_before_key("mapping_rest_first")]
#[case::wildcard_rest("mapping_rest_wildcard")]
#[case::arithmetic("arithmetic_pattern")]
#[case::wildcard_capture("wildcard_alias")]
#[case::starred_alternatives("starred_alternatives")]
#[case::starred_literal("starred_literal")]
#[case::trailing_pipe("missing_alternative")]
fn rejects_invalid_patterns(
    #[case] name: &'static str,
    #[from(parser_source)]
    #[with("patterns", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let error = parser.parse_statement().expect_err(source.text);
    let diagnostic = Diagnostic::from(error);

    assert_eq!(diagnostic.span.start.line, 2, "{name}");
}
