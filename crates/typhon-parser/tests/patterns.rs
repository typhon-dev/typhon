//! Tests for pattern parsing through match statements.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;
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
