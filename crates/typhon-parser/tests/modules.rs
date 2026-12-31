//! Tests for module-level parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::expressions::{BinaryOpExpr, BinaryOpKind, VariableExpr};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, AstNode, NodeKind};
use typhon_ast::statements::{AssignmentStmt, ExpressionStmt, IfStmt};
use typhon_parser::parser::Parser;

#[rstest::rstest]
fn ambiguous_indent_preserves_source_location(
    #[from(parser_source)]
    #[with("modules", "ambiguous_suite")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    drop(parser.parse_module());

    let diagnostics = parser.diagnostics().diagnostics();
    let [error] = diagnostics else { panic!("expected one diagnostic: {diagnostics:?}") };

    assert!(parser.diagnostics().has_errors());
    assert!(error.message.contains("indentation"));
    assert_eq!(error.span.start.line, 3);
    assert_eq!(&source.text[error.span.start.offset..error.span.end.offset], "        ");
}

// Check ownership before recursive traversal: a foreign ID can alias an ancestor or a sibling.
#[rstest::rstest]
#[case::formatted_sum("formatted_field", 0, &["a", "b"], 7)]
#[case::template_name("template_field", 0, &["a"], 7)]
#[case::formatted_after_assignment("repeated_fields", 1, &["a", "b"], 32)]
#[case::template_after_fields("repeated_fields", 2, &["c"], 47)]
fn interpolation_owns_field_nodes(
    #[case] name: &'static str,
    #[case] statement: usize,
    #[case] names: &[&str],
    #[case] offset: usize,
    #[from(parser_source)]
    #[with("modules", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_module().expect("valid fields");
    let ast = parser.ast();
    let module = ast.get_as::<Module>(root).unwrap();
    let assignment = ast.get_as::<AssignmentStmt>(module.statements[statement]).unwrap();
    let string = ast.get_node(assignment.value).unwrap();
    let fields = string.data.children();

    assert!(!parser.diagnostics().has_errors());
    assert_eq!(ast.get_node(fields[0]).unwrap().span.start, offset, "{name}");
    assert!(fields.iter().all(|&id| ast.get_parent(id) == Some(assignment.value)));

    let variables = if name == "formatted_field" {
        let sum = ast.get_as::<BinaryOpExpr>(fields[0]).unwrap();

        assert_eq!(sum.op, BinaryOpKind::Add);
        assert_eq!(ast.get_node(fields[0]).unwrap().span.end, 12);
        assert_eq!(ast.get_parent(sum.left), Some(fields[0]));
        assert_eq!(ast.get_parent(sum.right), Some(fields[0]));

        vec![sum.left, sum.right]
    } else {
        fields
    };
    let resolved: Vec<_> = variables
        .iter()
        .map(|&id| {
            let variable = ast.get_as::<VariableExpr>(id).unwrap();
            let span = ast.get_node(id).unwrap().span;
            let spelling = ast.resolve(variable.name).unwrap();

            assert_eq!(spelling, &source.text[span.start..span.end]);

            spelling
        })
        .collect();

    assert_eq!(resolved, names);

    let mut pending = vec![root];
    let mut seen = vec![];

    while let Some(id) = pending.pop() {
        assert!(!seen.contains(&id), "repeated node {id} in {name}");

        seen.push(id);
        pending.extend(ast.get_node(id).unwrap().data.children());
    }

    assert_eq!(ast.collect_nodes_pre_order(root).len(), seen.len());
}

// Grammar: `module ::= {statement}` admits an empty source.
#[rstest::rstest]
fn parses_empty_module(#[with("")] mut parser: Parser<'static>) {
    let module_id = parser.parse_module().expect("empty module should parse");
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module);
    assert!(matches!(node.data, AnyNode::Module(_)));
}

// Grammar: module-level statement and declaration sequences.
#[rstest::rstest]
#[case::class_declaration("class")]
#[case::comprehensions_before_with("comprehensions_before_with")]
#[case::decorated_declarations("decorated_declarations")]
#[case::dict_comprehension_before_with("dict_comprehension_before_with")]
#[case::dunder_main_guard("dunder_main_guard")]
#[case::function_declaration("function")]
#[case::import_statements("imports")]
#[case::list_comprehension_before_with("list_comprehension_before_with")]
#[case::mixed_declarations("mixed_declarations")]
#[case::nested_blocks("nested")]
#[case::nested_declarations("nested_declarations")]
#[case::nested_with_call_args("nested_with_call_args")]
#[case::nested_with_call("nested_with_call")]
#[case::nested_with("nested_with")]
#[case::simple_statements("simple_statements")]
#[case::top_level_declarations("top_level_declarations")]
fn parses_module(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("modules", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let module_id = parser.parse_module().unwrap_or_else(|error| {
        panic!("module fixture {fixture_name:?} at {} should parse: {error}", source.file_path)
    });
    let node = parser.ast().get_node(module_id).expect("module node should exist");

    assert_eq!(node.kind, NodeKind::Module, "unexpected node kind for {fixture_name:?}");
    assert!(matches!(node.data, AnyNode::Module(_)), "unexpected node for {fixture_name:?}");
}

#[rstest::rstest]
#[case::tab_indent("tab_suite")]
#[case::space_indent("short_suite")]
fn short_suite_keeps_following_assignment_outside(
    #[case] name: &'static str,
    #[from(parser_source)]
    #[with("modules", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_module().expect(name);
    let ast = parser.ast();
    let module = ast.get_as::<Module>(root).unwrap();

    assert!(parser.diagnostics().is_empty(), "{}", source.file_path);
    assert_eq!(module.statements.len(), 2);

    let branch = ast.get_as::<IfStmt>(module.statements[0]).unwrap();

    assert_eq!(branch.body.len(), 1);
    assert!(ast.get_as::<ExpressionStmt>(branch.body[0]).is_ok());
    assert!(ast.get_as::<AssignmentStmt>(module.statements[1]).is_ok());
}
