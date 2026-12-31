//! Tests for statement parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_ast::statements::{DeleteStmt, IfStmt, PassStmt};
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

#[rstest::rstest]
fn deletion_preserves_valid_targets_and_trailing_comma(
    #[from(parser_source)]
    #[with("statements", "delete_targets")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_statement().unwrap();
    let ast = parser.ast();
    let delete = ast.get_as::<DeleteStmt>(root).unwrap();
    let [name, attr, item, nested] = delete.targets[..] else { panic!("expected four targets") };

    assert!(matches!(ast.get_node(name).unwrap().data, AnyNode::VariableExpr(_)));
    assert!(matches!(ast.get_node(attr).unwrap().data, AnyNode::AttributeExpr(_)));
    assert!(matches!(ast.get_node(item).unwrap().data, AnyNode::SubscriptionExpr(_)));
    assert!(matches!(ast.get_node(nested).unwrap().data, AnyNode::ListExpr(_)));
    assert!(delete.targets.iter().all(|&id| ast.get_parent(id) == Some(root)));
    assert_eq!(parser.get_node_span(root).unwrap().end, source.text.trim_end().len());
    assert!(parser.diagnostics().is_empty());
}

// Each suite consumes one dedent. The next clause belongs to the matching indentation level.
#[rstest::rstest]
#[case::inner_if("outer_else_after_if", 0, false, 0)]
#[case::inner_elif("outer_else_after_elif", 1, false, 0)]
#[case::inner_else("outer_else_after_else", 0, true, 0)]
#[case::outer_elif("outer_elif_after_if", 0, false, 1)]
fn nested_clauses_follow_indentation(
    #[case] name: &'static str,
    #[case] inner_elifs: usize,
    #[case] inner_else: bool,
    #[case] outer_elifs: usize,
    #[from(parser_source)]
    #[with("statements", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_module().unwrap_or_else(|error| panic!("{name} should parse: {error}"));
    let ast = parser.ast();
    let module = ast.get_as::<Module>(root).unwrap();

    assert!(!parser.diagnostics().has_errors());
    assert_eq!(module.statements.len(), 2);
    assert!(ast.get_as::<PassStmt>(module.statements[1]).is_ok());

    let outer_id = module.statements[0];
    let outer = ast.get_as::<IfStmt>(outer_id).unwrap();

    assert_eq!(outer.body.len(), 1);
    assert_eq!(outer.elif_branches.len(), outer_elifs);

    let outer_else = outer.else_body.as_deref().expect("missing outer else");
    let inner_id = outer.body[0];
    let inner = ast.get_as::<IfStmt>(inner_id).unwrap();

    assert_eq!(outer_else.len(), 1);
    assert_eq!(ast.get_parent(outer_else[0]), Some(outer_id));
    assert_eq!(ast.get_parent(inner_id), Some(outer_id));
    assert_eq!(inner.elif_branches.len(), inner_elifs);
    assert_eq!(inner.else_body.is_some(), inner_else);
    assert!(ast.get_node(inner_id).unwrap().span.end <= source.text.rfind("else:").unwrap());
}

#[rstest::rstest]
#[case::async_for_else("outer_else_after_async_for_else", |node: &AnyNode| matches!(node, AnyNode::AsyncForStmt(stmt) if stmt.else_body.is_some()))]
#[case::async_function("outer_else_after_async_function", |node: &AnyNode| matches!(node, AnyNode::AsyncFunctionDecl(_)))]
#[case::class("outer_else_after_class", |node: &AnyNode| matches!(node, AnyNode::ClassDecl(_)))]
#[case::decorated_function("outer_else_after_decorated_function", |node: &AnyNode| matches!(node, AnyNode::FunctionDecl(_)))]
#[case::except("outer_else_after_except", |node: &AnyNode| matches!(node, AnyNode::TryStmt(stmt) if stmt.else_body.is_none()))]
#[case::finally("outer_else_after_finally", |node: &AnyNode| matches!(node, AnyNode::TryStmt(stmt) if stmt.finally_body.is_some()))]
#[case::for_else("outer_else_after_for_else", |node: &AnyNode| matches!(node, AnyNode::ForStmt(stmt) if stmt.else_body.is_some()))]
#[case::function("outer_else_after_function", |node: &AnyNode| matches!(node, AnyNode::FunctionDecl(_)))]
#[case::try_else("outer_else_after_try_else", |node: &AnyNode| matches!(node, AnyNode::TryStmt(stmt) if stmt.else_body.is_some()))]
#[case::while_else("outer_else_after_while_else", |node: &AnyNode| matches!(node, AnyNode::WhileStmt(stmt) if stmt.else_body.is_some()))]
fn nested_statements_preserve_outer_else(
    #[case] name: &'static str,
    #[case] expected: fn(&AnyNode) -> bool,
    #[from(parser_source)]
    #[with("statements", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_module().unwrap_or_else(|error| panic!("{name} should parse: {error}"));
    let ast = parser.ast();
    let module = ast.get_as::<Module>(root).unwrap();

    assert!(!parser.diagnostics().has_errors());
    assert_eq!(module.statements.len(), 2);
    assert!(ast.get_as::<PassStmt>(module.statements[1]).is_ok());

    let outer = ast.get_as::<IfStmt>(module.statements[0]).unwrap();

    assert_eq!(outer.body.len(), 1);

    let nested = ast.get_node(outer.body[0]).unwrap();

    assert!(expected(&nested.data));
    assert!(nested.span.end <= source.text.rfind("else:").unwrap());
    assert_eq!(outer.else_body.as_ref().unwrap().len(), 1);
}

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

#[rstest::rstest]
#[case::call("delete_call", "f()")]
#[case::grouped_call("delete_grouped_call", "f()")]
#[case::nested_call("delete_nested_call", "f()")]
#[case::starred("delete_starred", "*b")]
#[case::literal("delete_literal", "1")]
#[case::operation("delete_operation", "a + b")]
fn rejects_invalid_delete_targets(
    #[case] name: &'static str,
    #[case] target: &str,
    #[from(parser_source)]
    #[with("statements", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let error = Diagnostic::from(parser.parse_statement().expect_err(name));

    assert_eq!(&source.text[error.span.byte_range()], target);
    assert!(error.message.contains("delete"), "{error:?}");
}

#[rstest::rstest]
fn reports_unsupported_exception_groups_at_the_star(
    #[from(parser_source)]
    #[with("statements", "exception_group")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let diagnostic = Diagnostic::from(parser.parse_statement().expect_err(source.text));

    assert!(diagnostic.message.contains("except*"));
    assert_eq!(&source.text[diagnostic.span.byte_range()], "*");
}
