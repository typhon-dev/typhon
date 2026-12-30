//! Tests for module-level parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;
// Grammar: `module ::= {statement}` admits an empty source.
#[rstest::rstest]
fn parses_empty_module(#[with("")] mut parser: Parser<'static>) {
    let module_id = parser.parse_module().expect("empty module should parse");
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module);
    assert!(matches!(node.data, AnyNode::Module(_)));
}

// Grammar: module-level statement and declaration sequences.
#[rstest::rstest]
#[case::class_declaration("class")]
#[case::comprehensions_before_with("comprehensions_before_with")]
#[case::decorated_declarations("decorated_declarations")]
#[case::dict_comprehension_before_with("dict_comprehension_before_with")]
#[case::dunder_main_guard("dunder_main_guard")]
#[case::function_declaration("function")]
#[case::import_statements("imports")]
#[case::list_comprehension_before_with("list_comprehension_before_with")]
#[case::mixed_declarations("mixed_declarations")]
#[case::nested_blocks("nested")]
#[case::nested_declarations("nested_declarations")]
#[case::nested_with_call_args("nested_with_call_args")]
#[case::nested_with_call("nested_with_call")]
#[case::nested_with("nested_with")]
#[case::simple_statements("simple_statements")]
#[case::top_level_declarations("top_level_declarations")]
fn parses_module(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("modules", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let module_id = parser.parse_module().unwrap_or_else(|error| {
        panic!("module fixture {fixture_name:?} at {} should parse: {error}", source.file_path)
    });
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module, "unexpected node kind for {fixture_name:?}");
    assert!(matches!(node.data, AnyNode::Module(_)), "unexpected node for {fixture_name:?}");
}
