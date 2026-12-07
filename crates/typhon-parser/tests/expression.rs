//! Tests for expression parsing.

use rstest::rstest;
use typhon_ast::nodes::{
    AnyNode,
    BinaryOpExpr,
    BinaryOpKind,
    LambdaExpr,
    LiteralExpr,
    LiteralValue,
    NodeKind,
    ParameterIdent,
    VariableExpr,
};
use typhon_lexer::TokenKind;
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

// Grammar: `lambda_expr` keeps the body colon separate from its unannotated parameters.
#[rstest]
#[case::no_parameters("lambda: 42", &[])]
#[case::single_parameter("lambda value: 42", &["value"])]
#[case::multiple_parameters("lambda left, right: 42", &["left", "right"])]
#[case::underscore_parameter("lambda value, _: 42", &["value", "_"])]
#[case::trailing_comma("lambda value,: 42", &["value"])]
fn parses_lambda_parameter_lists(
    #[case] source: &'static str,
    #[case] expected_names: &[&str],
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("lambda should parse for {source:?}: {error}"));
    let lambda = parser.ast().get_as::<LambdaExpr>(expr_id).expect("expression should be a lambda");

    assert_eq!(lambda.parameters.len(), expected_names.len());

    for (&parameter_id, &expected_name) in lambda.parameters.iter().zip(expected_names) {
        let parameter = parser
            .ast()
            .get_as::<ParameterIdent>(parameter_id)
            .expect("lambda parameter should be a ParameterIdent");

        assert_eq!(parser.ast().resolve(parameter.name), Some(expected_name));
        assert!(parameter.type_annotation.is_none());
        assert!(parameter.default_value.is_none());
    }

    let body = parser
        .ast()
        .get_as::<LiteralExpr>(lambda.body)
        .expect("body should remain an integer literal");

    assert!(matches!(body.kind, LiteralValue::Int(42)));
    assert!(parser.check(TokenKind::EndOfFile));
}

// Defaults belong to parameters; the following colon still starts the lambda body.
#[rstest]
#[case::single_default("lambda value=42: value", &[("value", "42")])]
#[case::multiple_defaults(
    "lambda first=1, value=2: value",
    &[("first", "1"), ("value", "2")]
)]
#[case::expression_default("lambda value=1 + 2: value", &[("value", "1 + 2")])]
fn parses_lambda_parameter_defaults(
    #[case] source: &'static str,
    #[case] expected_parameters: &[(&str, &str)],
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("lambda should parse for {source:?}: {error}"));
    let lambda = parser.ast().get_as::<LambdaExpr>(expr_id).expect("expression should be a lambda");

    assert_eq!(lambda.parameters.len(), expected_parameters.len());

    for (&parameter_id, &(expected_name, expected_default)) in
        lambda.parameters.iter().zip(expected_parameters)
    {
        let parameter = parser
            .ast()
            .get_as::<ParameterIdent>(parameter_id)
            .expect("lambda parameter should be a ParameterIdent");
        let default_id = parameter.default_value.expect("parameter should have a default");
        let default_node = parser.ast().get_node(default_id).expect("default should exist");

        assert_eq!(parser.ast().resolve(parameter.name), Some(expected_name));
        assert!(parameter.type_annotation.is_none());
        assert_eq!(&source[default_node.span.start..default_node.span.end], expected_default);
        assert!(matches!(default_node.data, AnyNode::LiteralExpr(_) | AnyNode::BinaryOpExpr(_)));
    }

    let body = parser
        .ast()
        .get_as::<VariableExpr>(lambda.body)
        .expect("body should remain a variable reference");

    assert_eq!(parser.ast().resolve(body.name), Some("value"));
    assert!(parser.check(TokenKind::EndOfFile));
}

#[rstest]
#[case::single_parameter("lambda value: value + 1", "value", "1")]
#[case::multiple_parameters("lambda left, right: left + right", "left", "right")]
fn preserves_lambda_binary_body(
    #[case] source: &'static str,
    #[case] expected_left: &str,
    #[case] expected_right: &str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("lambda should parse for {source:?}: {error}"));
    let lambda = parser.ast().get_as::<LambdaExpr>(expr_id).expect("expression should be a lambda");
    let body = parser
        .ast()
        .get_as::<BinaryOpExpr>(lambda.body)
        .expect("lambda body should contain the complete binary expression");
    let left = parser.ast().get_node(body.left).expect("left operand should exist");
    let right = parser.ast().get_node(body.right).expect("right operand should exist");

    assert_eq!(body.op, BinaryOpKind::Add);
    assert_eq!(&source[left.span.start..left.span.end], expected_left);
    assert_eq!(&source[right.span.start..right.span.end], expected_right);
    assert!(parser.check(TokenKind::EndOfFile));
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
