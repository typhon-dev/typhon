//! Tests for statement parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;
// Grammar: simple and compound `statement` alternatives in sections 4 and 5.
#[rstest::rstest]
#[case::async_for_statement("async_for_statement", |data: &AnyNode| matches!(data, AnyNode::AsyncForStmt(_)))]
#[case::async_with_statement("async_with_statement", |data: &AnyNode| matches!(data, AnyNode::AsyncWithStmt(_)))]
#[case::augmented_assignment("augmented_assignment", |data: &AnyNode| matches!(data, AnyNode::AugmentedAssignmentStmt(_)))]
#[case::break_statement("break_statement", |data: &AnyNode| matches!(data, AnyNode::BreakStmt(_)))]
#[case::continue_statement("continue_statement", |data: &AnyNode| matches!(data, AnyNode::ContinueStmt(_)))]
#[case::for_statement("for_statement", |data: &AnyNode| matches!(data, AnyNode::ForStmt(_)))]
#[case::if_elif_else_statement("if_elif_else_statement", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case::if_else_statement("if_else_statement", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case::if_statement("if_statement", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case::pass_statement("pass_statement", |data: &AnyNode| matches!(data, AnyNode::PassStmt(_)))]
#[case::raise_from_statement("raise_from_statement", |data: &AnyNode| matches!(data, AnyNode::RaiseStmt(_)))]
#[case::raise_statement("raise_statement", |data: &AnyNode| matches!(data, AnyNode::RaiseStmt(_)))]
#[case::return_with_value("return_with_value", |data: &AnyNode| matches!(data, AnyNode::ReturnStmt(_)))]
#[case::return_without_value("return_without_value", |data: &AnyNode| matches!(data, AnyNode::ReturnStmt(_)))]
#[case::simple_assignment("simple_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case::string_key_assignment("string_key_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case::subscription_assignment("subscription_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case::tuple_assignment("tuple_assignment", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case::while_statement("while_statement", |data: &AnyNode| matches!(data, AnyNode::WhileStmt(_)))]
#[case::with_statement("with_statement", |data: &AnyNode| matches!(data, AnyNode::WithStmt(_)))]
fn parses_statement(
    #[case] fixture_name: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[from(parser_source)]
    #[with("statements", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let stmt_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("statement fixture {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let node = parser.ast().get_node(stmt_id).expect("statement node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(expected(&node.data), "unexpected node for {fixture_name:?}");
}

// Grammar: `try_statement` and `except_clause` alternatives.
#[rstest::rstest]
#[case::except_alias("try_except_alias")]
#[case::except_else_finally("try_except_else_finally")]
#[case::except_finally("try_except_finally")]
#[case::multiple_except("try_multiple_except")]
#[case::single_except("try_single_except")]
fn parses_try_statement(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("statements", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let stmt_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("try statement fixture {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let node = parser.ast().get_node(stmt_id).expect("try node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(matches!(node.data, AnyNode::TryStmt(_)), "unexpected node for {fixture_name:?}");
}

// Span axis: statement spans are asserted independently from structural statement shape.
#[rstest::rstest]
#[case::assignment_target_and_value_span("simple_assignment", 0, 6)]
#[case::pass_keyword_span("pass_statement", 0, 4)]
fn preserves_statement_node_spans(
    #[case] fixture_name: &'static str,
    #[case] expected_start: usize,
    #[case] expected_end: usize,
    #[from(parser_source)]
    #[with("statements", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let stmt_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("statement fixture {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let node = parser.ast().get_node(stmt_id).expect("statement node should exist");

    assert_eq!(node.span.start, expected_start);
    assert_eq!(node.span.end, expected_end);
}
