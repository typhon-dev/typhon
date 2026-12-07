//! Tests for statement parsing.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("pass\n", |data: &AnyNode| matches!(data, AnyNode::PassStmt(_)))]
#[case("break\n", |data: &AnyNode| matches!(data, AnyNode::BreakStmt(_)))]
#[case("continue\n", |data: &AnyNode| matches!(data, AnyNode::ContinueStmt(_)))]
#[case("x = 42\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case("a, b = 1, 2\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case("arr[0] = value\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case("schema['key'] = 'value'\n", |data: &AnyNode| matches!(data, AnyNode::AssignmentStmt(_)))]
#[case("x += 5\n", |data: &AnyNode| matches!(data, AnyNode::AugmentedAssignmentStmt(_)))]
#[case("if x > 0:\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case("if x > 0:\n    pass\nelse:\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case("if x > 0:\n    pass\nelif x < 0:\n    pass\nelse:\n    pass\n", |data: &AnyNode| matches!(data, AnyNode::IfStmt(_)))]
#[case("while x > 0:\n    x -= 1\n", |data: &AnyNode| matches!(data, AnyNode::WhileStmt(_)))]
#[case("for item in items:\n    process(item)\n", |data: &AnyNode| matches!(data, AnyNode::ForStmt(_)))]
#[case("async for item in async_items:\n    await process(item)\n", |data: &AnyNode| matches!(data, AnyNode::AsyncForStmt(_)))]
#[case("return\n", |data: &AnyNode| matches!(data, AnyNode::ReturnStmt(_)))]
#[case("return 42\n", |data: &AnyNode| matches!(data, AnyNode::ReturnStmt(_)))]
#[case("raise ValueError()\n", |data: &AnyNode| matches!(data, AnyNode::RaiseStmt(_)))]
#[case("raise ValueError() from err\n", |data: &AnyNode| matches!(data, AnyNode::RaiseStmt(_)))]
#[case("with open(path) as file:\n    read(file)\n", |data: &AnyNode| matches!(data, AnyNode::WithStmt(_)))]
#[case("async with session.get(url) as response:\n    await response.text()\n", |data: &AnyNode| matches!(data, AnyNode::AsyncWithStmt(_)))]
fn parses_statement(
    #[case] source: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[with(source)] mut parser: Parser<'static>,
) {
    let stmt_id = parser
        .parse_statement()
        .unwrap_or_else(|error| panic!("statement should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(stmt_id).expect("statement node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(expected(&node.data), "unexpected node for {source:?}");
}

#[rstest]
#[case("try:\n    risky()\nexcept Exception:\n    handle()\n")]
#[case("try:\n    risky()\nexcept Exception as e:\n    handle(e)\n")]
#[case("try:\n    risky()\nexcept Exception:\n    handle()\nfinally:\n    cleanup()\n")]
#[case(
    "try:\n    risky()\nexcept Exception:\n    handle()\nelse:\n    success()\nfinally:\n    cleanup()\n"
)]
#[case(
    "try:\n    risky()\nexcept ValueError:\n    handle_value()\nexcept TypeError:\n    handle_type()\n"
)]
fn parses_try_statement(#[case] source: &'static str, #[with(source)] mut parser: Parser<'static>) {
    let stmt_id = parser
        .parse_statement()
        .unwrap_or_else(|error| panic!("try statement should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(stmt_id).expect("try node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(matches!(node.data, AnyNode::TryStmt(_)), "unexpected node for {source:?}");
}
