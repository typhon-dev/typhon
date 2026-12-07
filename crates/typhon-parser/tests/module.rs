//! Tests for module-level parsing.

use rstest::rstest;
use typhon_ast::nodes::{AnyNode, NodeKind};
use typhon_parser::parser::Parser;

mod fixtures;

use fixtures::parser;

#[rstest]
fn parses_empty_module(#[with("")] mut parser: Parser<'static>) {
    let module_id = parser.parse_module().expect("empty module should parse");
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module);
    assert!(matches!(node.data, AnyNode::Module(_)));
}

#[rstest]
#[case("\n\n\n")]
#[case("import os\n")]
#[case("from os import path\n")]
#[case("import os\nimport sys\nfrom pathlib import Path\n")]
#[case("def hello():\n    print('Hello, world!')\n")]
#[case("def foo():\n    pass\n\ndef bar():\n    pass\n")]
#[case("class MyClass:\n    pass\n")]
#[case("class Foo:\n    pass\n\nclass Bar:\n    pass\n")]
#[case("x = 42\n")]
#[case("x: int = 42\n")]
#[case("MAX_SIZE = 100\nMIN_SIZE = 10\n")]
#[case("type Vector = list[float]\n")]
#[case("import os\n\nMAX_SIZE = 100\n\ndef process():\n    pass\n\nclass Handler:\n    pass\n")]
#[case("\"\"\"Module docstring.\"\"\"\n\ndef foo():\n    pass\n")]
#[case("class Outer:\n    class Inner:\n        def method(self):\n            pass\n")]
#[case("@decorator\ndef foo():\n    pass\n\n@dataclass\nclass Bar:\n    pass\n")]
#[case("def main():\n    pass\n\nif __name__ == '__main__':\n    main()\n")]
fn parses_module(#[case] source: &'static str, #[with(source)] mut parser: Parser<'static>) {
    let module_id = parser
        .parse_module()
        .unwrap_or_else(|error| panic!("module should parse for {source:?}: {error}"));
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module);
    assert!(matches!(node.data, AnyNode::Module(_)), "unexpected node for {source:?}");
}
