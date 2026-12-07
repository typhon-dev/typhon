//! Tests for pattern parsing through match statements.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("match x:\n    case 42:\n        pass\n")]
#[case("match x:\n    case \"hello\":\n        pass\n")]
#[case("match x:\n    case value:\n        pass\n")]
#[case("match x:\n    case _:\n        pass\n")]
#[case("match x:\n    case [a, b, c]:\n        pass\n")]
#[case("match x:\n    case [a, *rest, b]:\n        pass\n")]
#[case("match x:\n    case (a, b):\n        pass\n")]
#[case("match x:\n    case {\"key\": value}:\n        pass\n")]
#[case("match x:\n    case {\"key\": value, **rest}:\n        pass\n")]
#[case("match x:\n    case Point(x=0, y=0):\n        pass\n")]
#[case("match x:\n    case Point(0, 0):\n        pass\n")]
#[case("match x:\n    case 1 | 2 | 3:\n        pass\n")]
#[case("match x:\n    case [1, 2] as pair:\n        pass\n")]
#[case("match x:\n    case [[a, b], [c, d]]:\n        pass\n")]
#[case(
    "match x:\n    case 1:\n        pass\n    case 2:\n        pass\n    case _:\n        pass\n"
)]
#[case("match x:\n    case n if n > 0:\n        pass\n")]
fn parses_match_pattern(#[case] source: &'static str, #[with(source)] mut parser: Parser<'static>) {
    let stmt_id = parser
        .parse_statement()
        .unwrap_or_else(|error| panic!("match statement should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(stmt_id).expect("match node should exist");

    assert_eq!(node.kind, NodeKind::Statement);
    assert!(matches!(node.data, AnyNode::MatchStmt(_)), "unexpected node for {source:?}");
}
