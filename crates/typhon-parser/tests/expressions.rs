//! Tests for expression parsing.

#[path = "fixtures/parsers.rs"]
pub mod fixtures;

use fixtures::parser;
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    FmtStringExpr,
    FmtStringPart,
    LambdaExpr,
    LiteralExpr,
    LiteralValue,
    TemplateStringExpr,
    TemplateStringPart,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

trait ExpressionAssertions {
    fn assert_expression_matches(&mut self, source: &'static str, expected: fn(&AnyNode) -> bool);
}

impl ExpressionAssertions for Parser<'static> {
    fn assert_expression_matches(&mut self, source: &'static str, expected: fn(&AnyNode) -> bool) {
        let expr_id = self
            .parse_expression()
            .unwrap_or_else(|error| panic!("expression should parse for {source:?}: {error}"));
        let node = self.ast().get_node(expr_id).expect("expression node should exist");

        assert_eq!(node.kind, NodeKind::Expression);
        assert!(expected(&node.data), "unexpected expression node for {source:?}");
    }
}

#[rstest::rstest]
fn field_lex_error_uses_file_coordinates(
    #[with("f\"\"\"first line\n{a $}\"\"\"")] mut parser: Parser<'static>,
) {
    let error = parser.parse_expression().expect_err("invalid interpolation token");
    let diagnostic = Diagnostic::from(error);

    assert_eq!(diagnostic.span.start.line, 2);
    assert_eq!(diagnostic.span.start.column, 4);
    assert!(diagnostic.message.contains('$'));
    assert!(!diagnostic.message.contains("line 1"), "{diagnostic:?}");
}

#[rstest::rstest]
fn nested_interpolation_preserves_the_outer_cursor(
    #[with(r#"t"before {f'{name}'} after" + other"#)] mut parser: Parser<'static>,
) {
    let root = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let sum = ast.get_as::<BinaryOpExpr>(root).unwrap();
    let outer = ast.get_as::<TemplateStringExpr>(sum.left).unwrap();
    let [
        TemplateStringPart::Literal(before),
        TemplateStringPart::Expression(child),
        TemplateStringPart::Literal(after),
    ] = outer.parts.as_slice()
    else {
        panic!("unexpected template parts: {:?}", outer.parts);
    };
    let inner = ast.get_as::<FmtStringExpr>(*child).unwrap();
    let [FmtStringPart::Expression(field)] = inner.parts.as_slice() else {
        panic!("unexpected formatted parts: {:?}", inner.parts);
    };
    let name = ast.get_as::<VariableExpr>(*field).unwrap();
    let other = ast.get_as::<VariableExpr>(sum.right).unwrap();

    assert_eq!(before, "before ");
    assert_eq!(after, " after");
    assert_eq!(ast.get_parent(*child), Some(sum.left));
    assert_eq!(ast.get_parent(*field), Some(*child));
    assert_eq!(ast.resolve(name.name), Some("name"));
    assert_eq!(ast.resolve(other.name), Some("other"));
    assert_eq!(ast.get_node(*field).unwrap().span.start, 13);
    assert!(parser.check(TokenKind::EndOfFile));
}

// Grammar: expression precedence productions from comparison through power.
#[rstest::rstest]
#[case::addition("1 + 2")]
#[case::division("10 / 2")]
#[case::equal_comparison("a == b")]
#[case::floor_division("10 // 3")]
#[case::greater_equal_comparison("a >= b")]
#[case::greater_than_comparison("a > b")]
#[case::identifier_operands("x + y")]
#[case::less_equal_comparison("a <= b")]
#[case::less_than_comparison("a < b")]
#[case::modulo("10 % 3")]
#[case::multiplication("4 * 6")]
#[case::not_equal_comparison("a != b")]
#[case::power("2 ** 8")]
#[case::subtraction("5 - 3")]
fn parses_binary_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    parser.assert_expression_matches(source, |data| matches!(data, AnyNode::BinaryOpExpr(_)));
}

// Defaults belong to parameters; the following colon still starts the lambda body.
#[rstest::rstest]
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

// Grammar: `lambda_expr` keeps the body colon separate from its unannotated parameters.
#[rstest::rstest]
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
        assert!(!parameter.keyword_only);
        assert!(!parameter.positional_only);
    }

    let body = parser
        .ast()
        .get_as::<LiteralExpr>(lambda.body)
        .expect("body should remain an integer literal");

    assert!(matches!(body.kind, LiteralValue::Int(42)));
    assert!(parser.check(TokenKind::EndOfFile));
}

// Grammar: `literal` and atom productions in section 6.
#[rstest::rstest]
#[case::false_literal("False")]
#[case::float_literal("3.14")]
#[case::integer_literal("42")]
#[case::none_literal("None")]
#[case::string_literal("\"hello world\"")]
#[case::true_literal("True")]
fn parses_literal_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    parser.assert_expression_matches(source, |data| matches!(data, AnyNode::LiteralExpr(_)));
}

// Grammar: `attributeref`, `subscription`, and `call` primary expressions.
#[rstest::rstest]
#[case::attribute_expression("obj.attr", |data: &AnyNode| matches!(data, AnyNode::AttributeExpr(_)))]
#[case::call_expression("func()", |data: &AnyNode| matches!(data, AnyNode::CallExpr(_)))]
#[case::subscription_expression("arr[0]", |data: &AnyNode| matches!(data, AnyNode::SubscriptionExpr(_)))]
fn parses_postfix_expressions(
    #[case] source: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[with(source)] mut parser: Parser<'static>,
) {
    parser.assert_expression_matches(source, expected);
}

// Grammar: `factor` unary operator alternatives.
#[rstest::rstest]
#[case::bitwise_invert("~42")]
#[case::logical_not("not True")]
#[case::negative_number("-42")]
#[case::positive_number("+42")]
fn parses_unary_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    parser.assert_expression_matches(source, |data| matches!(data, AnyNode::UnaryOpExpr(_)));
}

// Grammar: identifier atoms through `variable_expression` parser behavior.
#[rstest::rstest]
#[case::camel_case("myVariable")]
#[case::dunder_name("__init__")]
#[case::leading_underscore("_value")]
#[case::mangled_name("__mangled")]
#[case::private_name("_private")]
#[case::single_letter("x")]
#[case::snake_case("my_variable")]
#[case::trailing_digits("var123")]
fn parses_variable_expressions(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    parser.assert_expression_matches(source, |data| matches!(data, AnyNode::VariableExpr(_)));
}

// A call ends at its own closing delimiter, not at the next token's end.
#[rstest::rstest]
#[case::empty_arguments("func()\n", 6)]
#[case::positional_argument("func(42)\n", 8)]
#[case::keyword_argument("func(value=42)\n", 14)]
#[case::multiline_trailing_comma("func(\n    42,\n)\n", 15)]
#[case::nested_call("outer(inner())\n", 14)]
#[case::chained_call("func()()\n", 8)]
fn preserves_call_closing_delimiter_spans(
    #[case] source: &'static str,
    #[case] expected_end: usize,
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("call should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(expr_id).expect("call expression node should exist");

    assert!(matches!(node.data, AnyNode::CallExpr(_)));
    assert_eq!(node.span.start, 0);
    assert_eq!(node.span.end, expected_end);
    assert!(parser.check(TokenKind::Newline));
}

// Span axis: structural expression checks stay separate from node span checks.
#[rstest::rstest]
#[case::binary_operator_node_span("1 + 2", 0, 5)]
#[case::literal_node_span("42", 0, 2)]
#[case::subscription_delimiter_node_span("arr[0]", 0, 6)]
fn preserves_expression_node_spans(
    #[case] source: &'static str,
    #[case] expected_start: usize,
    #[case] expected_end: usize,
    #[with(source)] mut parser: Parser<'static>,
) {
    let expr_id = parser
        .parse_expression()
        .unwrap_or_else(|error| panic!("expression should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(expr_id).expect("expression node should exist");

    assert_eq!(node.span.start, expected_start);
    assert_eq!(node.span.end, expected_end);
}

#[rstest::rstest]
#[case::raw_multiline("rF\"\"\"é {{x}} { a }!\"\"\"")]
#[case::raw_single_line("Fr'é {{x}} { a }!'")]
fn preserves_interpolated_literals(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let id = parser.parse_expression().unwrap();
    let ast = parser.ast();
    let string = ast.get_as::<FmtStringExpr>(id).unwrap();
    let [
        FmtStringPart::Literal(before),
        FmtStringPart::Expression(field),
        FmtStringPart::Literal(after),
    ] = string.parts.as_slice()
    else {
        panic!("unexpected parts: {:?}", string.parts);
    };
    let span = ast.get_node(*field).unwrap().span;

    assert!(string.is_raw);
    assert_eq!(before, "é {x} ");
    assert_eq!(after, "!");
    assert_eq!(&source[span.start..span.end], "a");
    assert_eq!(ast.get_parent(*field), Some(id));
}

#[rstest::rstest]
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

// The string nodes have no representation for conversions or format specifications.
#[rstest::rstest]
#[case::conversion_and_nested_width(r#"f"{a!r:>{w}}""#, 4)]
#[case::format_specification(r#"t"{a + b:04}""#, 8)]
#[case::trailing_token(r#"f"{a b}""#, 5)]
#[case::missing_operand(r#"t"{a +}""#, 6)]
#[case::template_conversion(r#"t"{a!r:>{w}}""#, 4)]
#[case::debug_conversion(r#"f"{a=!:}""#, 4)]
#[case::empty_field(r#"f"{}""#, 3)]
#[case::invalid_character(r#"f"{a $}""#, 5)]
#[case::missing_closing_brace(r#"t"{a""#, 2)]
#[case::unmatched_closing_brace(r#"f"é}""#, 4)]
fn rejects_invalid_interpolations(
    #[case] source: &'static str,
    #[case] offset: usize,
    #[with(source)] mut parser: Parser<'static>,
) {
    let error = parser.parse_expression().expect_err(source);
    let diagnostic = Diagnostic::from(error);

    assert_eq!(diagnostic.span.start.offset, offset, "{source}: {diagnostic:?}");
    assert!(diagnostic.span.end.offset <= source.len());
}

#[rstest::rstest]
#[case::mapping_comprehension("{**m for m in maps}", "**")]
#[case::mapping_list("[**d for d in ds]", "**")]
#[case::starred_key("{*k: v for k in ks}", "*")]
#[case::starred_value("{k: *v for k in ks}", "*")]
#[case::second_key("{a: b, *k: v}", "*")]
#[case::second_value("{a: b, k: *v}", "*")]
fn rejects_unrepresentable_spreads(
    #[case] source: &'static str,
    #[case] marker: &str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_expression().expect_err(source));

    assert_eq!(&source[diagnostic.span.byte_range()], marker);
}
