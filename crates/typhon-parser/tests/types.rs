//! Tests for type annotation parsing.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("x: int\n")]
#[case("name: str\n")]
#[case("items: list[int]\n")]
#[case("mapping: dict[str, int]\n")]
#[case("matrix: list[list[float]]\n")]
#[case("value: int | str\n")]
#[case("value: int | None\n")]
#[case("value: int | str | float | None\n")]
#[case("coord: tuple[int, int]\n")]
#[case("values: tuple[int, ...]\n")]
#[case("func: Callable[[int, str], bool]\n")]
#[case("func: Callable[[], None]\n")]
#[case("mode: Literal[\"read\", \"write\"]\n")]
#[case("value: list[int | str]\n")]
#[case("factory: Callable[[], Callable[[int], str]]\n")]
fn parses_variable_type_annotations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let decl_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("typed variable declaration should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(matches!(node.data, AnyNode::VariableDecl(_)), "unexpected node for {source:?}");
}

#[rstest]
#[case("def add(a: int, b: int) -> int:\n    return a + b\n")]
#[case("def print_msg(msg: str) -> None:\n    print(msg)\n")]
#[case("def process(data: list[dict[str, int]]) -> tuple[int, str]:\n    pass\n")]
fn parses_function_type_annotations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    let decl_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!("typed function declaration should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(matches!(node.data, AnyNode::FunctionDecl(_)), "unexpected node for {source:?}");
}
