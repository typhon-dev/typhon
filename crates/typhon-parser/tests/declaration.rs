//! Tests for declaration parsing.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
#[case("def foo():\n    pass\n")]
#[case("def add(a, b):\n    return a + b\n")]
#[case("def greet(name, greeting='Hello'):\n    pass\n")]
#[case("def add(a: int, b: int) -> int:\n    return a + b\n")]
#[case("def func(*args, **kwargs):\n    pass\n")]
#[case("def func(a, *, b, c=None):\n    pass\n")]
#[case("@decorator\ndef foo():\n    pass\n")]
#[case("@decorator1\n@decorator2\ndef foo():\n    pass\n")]
fn parses_function_declarations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_declaration_matches(source, &mut parser, |data| {
        matches!(data, AnyNode::FunctionDecl(_))
    });
}

#[rstest]
#[case("async def fetch():\n    pass\n")]
#[case("async def fetch():\n    result = await get_data()\n    return result\n")]
fn parses_async_function_declarations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_statement_declaration_matches(source, &mut parser, |data| {
        matches!(data, AnyNode::AsyncFunctionDecl(_))
    });
}

#[rstest]
#[case("class MyClass:\n    pass\n")]
#[case("class MyClass(BaseClass):\n    pass\n")]
#[case("class MyClass(Base1, Base2):\n    pass\n")]
#[case("class MyClass:\n    def method(self):\n        pass\n")]
#[case("class MyClass:\n    def __init__(self, value):\n        self.value = value\n")]
#[case("@dataclass\nclass MyClass:\n    pass\n")]
fn parses_class_declarations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_declaration_matches(source, &mut parser, |data| matches!(data, AnyNode::ClassDecl(_)));
}

#[rstest]
#[case("type Vector = list[float]\n")]
fn parses_type_declarations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_statement_declaration_matches(source, &mut parser, |data| {
        matches!(data, AnyNode::TypeDecl(_))
    });
}

#[rstest]
#[case("x: int = 42\n")]
#[case("x: int\n")]
fn parses_variable_declarations(
    #[case] source: &'static str,
    #[with(source)] mut parser: Parser<'static>,
) {
    assert_statement_declaration_matches(source, &mut parser, |data| {
        matches!(data, AnyNode::VariableDecl(_))
    });
}

fn assert_declaration_matches(
    source: &'static str,
    parser: &mut Parser<'static>,
    expected: fn(&AnyNode) -> bool,
) {
    let decl_id = parser
        .parse_declaration()
        .unwrap_or_else(|error| panic!("declaration should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(expected(&node.data), "unexpected node for {source:?}");
}

fn assert_statement_declaration_matches(
    source: &'static str,
    parser: &mut Parser<'static>,
    expected: fn(&AnyNode) -> bool,
) {
    let decl_id = parser.parse_statement().unwrap_or_else(|error| {
        panic!("statement declaration should parse for {source:?}: {error}")
    });
    let node = parser.ast().get_node(decl_id).expect("declaration node should exist");

    assert_eq!(node.kind, NodeKind::Declaration);
    assert!(expected(&node.data), "unexpected node for {source:?}");
}
