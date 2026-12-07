//! Tests for expression parsing.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("42")]
#[case("3.14")]
#[case("\"hello world\"")]
#[case("True")]
#[case("False")]
#[case("None")]
fn parses_literal_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_expression_matches(source, &mut parser, |data| matches!(data, AnyNode::LiteralExpr(_)));
}

#[rstest]
#[case("1 + 2")]
#[case("5 - 3")]
#[case("4 * 6")]
#[case("10 / 2")]
#[case("10 // 3")]
#[case("10 % 3")]
#[case("2 ** 8")]
#[case("a == b")]
#[case("a != b")]
#[case("a < b")]
#[case("a > b")]
#[case("a <= b")]
#[case("a >= b")]
#[case("x + y")]
fn parses_binary_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_expression_matches(source, &mut parser, |data| matches!(data, AnyNode::BinaryOpExpr(_)));
}

#[rstest]
#[case("-42")]
#[case("+42")]
#[case("not True")]
#[case("~42")]
fn parses_unary_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_expression_matches(source, &mut parser, |data| matches!(data, AnyNode::UnaryOpExpr(_)));
}

#[rstest]
#[case("x")]
#[case("_value")]
#[case("myVariable")]
#[case("my_variable")]
#[case("var123")]
#[case("__init__")]
#[case("_private")]
#[case("__mangled")]
fn parses_variable_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_expression_matches(source, &mut parser, |data| matches!(data, AnyNode::VariableExpr(_)));
}

#[rstest]
#[case("func()", |data: &AnyNode| matches!(data, AnyNode::CallExpr(_)))]
#[case("obj.attr", |data: &AnyNode| matches!(data, AnyNode::AttributeExpr(_)))]
#[case("arr[0]", |data: &AnyNode| matches!(data, AnyNode::SubscriptionExpr(_)))]
fn parses_postfix_expressions(
    #[case] source: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_expression_matches(source, &mut parser, expected);
}

fn assert_expression_matches(
    source: &'static str,
    parser: &mut Parser<'static>,
    expected: fn(&AnyNode) -> bool,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("expression should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(expr_id).expect("expression node should exist");

    assert_eq!(node.kind, NodeKind::Expression);
    assert!(expected(&node.data), "unexpected expression node for {source:?}");
}
