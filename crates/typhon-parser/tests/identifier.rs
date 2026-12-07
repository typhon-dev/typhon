//! Tests for identifier parsing in expression, statement, and declaration contexts.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("x\n")]
#[case("_value\n")]
#[case("myVariable\n")]
#[case("my_variable\n")]
#[case("var123\n")]
#[case("__init__\n")]
#[case("_private\n")]
#[case("__mangled\n")]
fn parses_identifier_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser.parse_expression().unwrap_or_else(|error| {
        panic!("identifier expression should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(expr_id).expect("identifier node should exist");

    assert_eq!(node.kind, NodeKind::Expression);
    assert!(matches!(node.data, AnyNode::VariableExpr(_)), "unexpected node for {source:?}");
}

#[rstest]
#[case("x = 42\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)), NodeKind::Statement)]
#[case("for item in items:\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::ForStmt(_)), NodeKind::Statement)]
#[case("MAX_SIZE = 100\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)), NodeKind::Statement)]
fn parses_identifier_statement_contexts(
    #[case] source: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[case] kind: NodeKind,
    #[with(source)] mut parser: Parser<'static>,
) {
    let node_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("identifier statement context should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(node_id).expect("statement node should exist");

    assert_eq!(node.kind, kind);
    assert!(expected(&node.data), "unexpected node for {source:?}");
}

#[rstest]
#[case("def foo(param):\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::FunctionDecl(_)))]
#[case("class MyClass:\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::ClassDecl(_)))]
fn parses_identifier_declaration_contexts(
    #[case] source: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[with(source)] mut parser: Parser<'static>,
) {
    let node_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!("identifier declaration context should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(node_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(expected(&node.data), "unexpected node for {source:?}");
}
