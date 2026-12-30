//! Tests for identifier parsing in expression, statement, and declaration contexts.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;
// Grammar: identifiers naming function parameters and declarations.
#[rstest::rstest]
#[case::class_name("declaration_class_name", |data: &AnyNode| matches!(data, AnyNode::ClassDecl(_)))]
#[case::function_parameter("declaration_function_parameter", |data: &AnyNode| matches!(data, AnyNode::FunctionDecl(_)))]
fn parses_identifier_declaration_contexts(
    #[case] fixture_name: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[from(parser_source)]
    #[with("identifiers", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let node_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!(
            "identifier declaration fixture {fixture_name:?} should parse for {:?}: {error}",
            source.text
        )
    });
    let node = parser.ast().get_node(node_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(expected(&node.data), "unexpected node for {fixture_name:?}");
}

// Grammar: lexical `identifier` used as an expression atom.
#[rstest::rstest]
#[case::camel_case("expression_camel_case")]
#[case::dunder_name("expression_dunder_name")]
#[case::leading_underscore("expression_leading_underscore")]
#[case::mangled_name("expression_mangled_name")]
#[case::private_name("expression_private_name")]
#[case::single_letter("expression_single_letter")]
#[case::snake_case("expression_snake_case")]
#[case::trailing_digits("expression_trailing_digits")]
fn parses_identifier_expressions(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("identifiers", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let expr_id = parser.parse_expression().unwrap_or_else(|error| {
        panic!(
            "identifier expression fixture {fixture_name:?} should parse for {:?}: {error}",
            source.text
        )
    });
    let node = parser.ast().get_node(expr_id).expect("identifier node should exist");

    assert_eq!(node.kind, NodeKind::Expression);
    assert!(matches!(node.data, AnyNode::VariableExpr(_)), "unexpected node for {fixture_name:?}");
}

// Grammar: identifiers in statement targets and compound statement binders.
#[rstest::rstest]
#[case::assignment("statement_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)), NodeKind::Statement)]
#[case::constant_assignment("statement_constant_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)), NodeKind::Statement)]
#[case::for_target("statement_for_target", |data: &AnyNode| matches!(data, AnyNode::ForStmt(_)), NodeKind::Statement)]
fn parses_identifier_statement_contexts(
    #[case] fixture_name: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[case] kind: NodeKind,
    #[from(parser_source)]
    #[with("identifiers", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let node_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!(
            "identifier statement fixture {fixture_name:?} should parse for {:?}: {error}",
            source.text
        )
    });
    let node = parser.ast().get_node(node_id).expect("statement node should exist");

    assert_eq!(node.kind, kind);
    assert!(expected(&node.data), "unexpected node for {fixture_name:?}");
}
