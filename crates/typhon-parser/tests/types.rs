//! Tests for type annotation parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;
// Grammar: typed function parameters and return annotations.
#[rstest::rstest]
#[case::nested_parameter_and_tuple_return("function_nested_parameter_and_tuple_return")]
#[case::none_return("function_none_return")]
#[case::simple_parameters_and_return("function_simple_parameters_and_return")]
fn parses_function_type_annotations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("types", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let decl_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!(
            "typed function fixture {fixture_name:?} should parse for {:?}: {error}",
            source.text
        )
    });
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(matches!(node.data, AnyNode::FunctionDecl(_)), "unexpected node for {fixture_name:?}");
}

// Grammar: `type_annotation` and `type_expression` alternatives in section 8.
#[rstest::rstest]
#[case::callable_empty_parameters("variable_callable_empty_parameters")]
#[case::callable_parameters("variable_callable_parameters")]
#[case::generic_dict("variable_generic_dict")]
#[case::generic_list("variable_generic_list")]
#[case::generic_union("variable_generic_union")]
#[case::literal_choices("variable_literal_choices")]
#[case::nested_callable("variable_nested_callable")]
#[case::nested_generic_list("variable_nested_generic_list")]
#[case::optional_union("variable_optional_union")]
#[case::simple_int("variable_simple_int")]
#[case::simple_str("variable_simple_str")]
#[case::tuple_pair("variable_tuple_pair")]
#[case::tuple_variadic("variable_tuple_variadic")]
#[case::union_chain("variable_union_chain")]
#[case::union_pair("variable_union_pair")]
fn parses_variable_type_annotations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("types", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let decl_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!(
            "typed variable fixture {fixture_name:?} should parse for {:?}: {error}",
            source.text
        )
    });
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(matches!(node.data, AnyNode::VariableDecl(_)), "unexpected node for {fixture_name:?}");
}
