//! Annotated assignment targets, traversal and source locations.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use std::ops::Range;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::declarations::{ClassDecl, FunctionDecl, VariableDecl};
use typhon_ast::modules::Module;
use typhon_ast::node::AstNode;
use typhon_ast::statements::{AnnotatedAssignmentStmt, AssignmentStmt};
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

#[rstest::rstest]
#[case::attribute("annotated_attribute", "obj.value", "int", Some("42"))]
#[case::item("annotated_subscription", "items[index]", "int", Some("value"))]
#[case::no_attribute_write("annotation_without_store", "obj.value", "int", None)]
#[case::no_item_write("subscription_without_store", "items[index]", "int", None)]
#[case::slice_colon("annotated_slice", "items[1:3]", "list[int]", Some("values"))]
#[case::parenthesized_name("annotated_group", "(x)", "int", Some("1"))]
#[case::long_target("annotated_chain", "get().a.b.c.d.e.f.value", "int", Some("1"))]
fn annotated_assignment_owns_its_syntax(
    #[case] name: &'static str,
    #[case] target: &str,
    #[case] annotation: &str,
    #[case] value: Option<&str>,
    #[from(parser_source)]
    #[with("statements", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let id = parser.parse_statement().expect(name);
    let ast = parser.ast();
    let stmt = ast.get_as::<AnnotatedAssignmentStmt>(id).unwrap();
    let children = stmt.children();

    assert_eq!(children[..2], [stmt.target, stmt.type_annotation]);
    assert_eq!(children.get(2).copied(), stmt.value);

    let parts: Vec<_> = children
        .iter()
        .map(|&child| &source.text[Range::from(parser.get_node_span(child).unwrap())])
        .collect();
    let expected: Vec<_> = [target, annotation].into_iter().chain(value).collect();

    assert_eq!(parts, expected);
    assert!(children.iter().all(|&child| ast.get_parent(child) == Some(id)));
    assert_eq!(ast.collect_nodes_pre_order(id).len(), ast.node_count());
    assert_eq!(Range::from(parser.get_node_span(id).unwrap()), 0..source.text.trim_end().len());
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn class_fields_preserve_their_source_forms(
    #[from(parser_source)]
    #[with("declarations", "class_fields")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let id = parser.parse_statement().expect(source.text);
    let ast = parser.ast();
    let class = ast.get_as::<ClassDecl>(id).unwrap();
    let [field, init] = class.body[..] else { panic!("expected a field and constructor") };
    let declaration = ast.get_as::<VariableDecl>(field).unwrap();
    let constructor = ast.get_as::<FunctionDecl>(init).unwrap();
    let [explicit, annotated, inferred] = constructor.body[..] else {
        panic!("expected three field initializers")
    };

    assert!(declaration.type_annotation.is_some());
    assert!(declaration.value.is_none());
    assert!(ast.get_as::<AssignmentStmt>(explicit).is_ok());
    assert!(ast.get_as::<AnnotatedAssignmentStmt>(annotated).unwrap().value.is_some());
    assert!(ast.get_as::<AssignmentStmt>(inferred).is_ok());
    assert!(parser.diagnostics().is_empty());
}

#[rstest::rstest]
fn declarations_and_ordinary_assignments_keep_their_own_nodes(
    #[from(parser_source)]
    #[with("statements", "assignment_kinds")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_module().expect(source.text);
    let ast = parser.ast();
    let module = ast.get_as::<Module>(root).unwrap();
    let [decl, store, annotated] = module.statements[..] else {
        panic!("expected three statements")
    };

    assert!(ast.get_as::<VariableDecl>(decl).is_ok());
    assert!(ast.get_as::<AssignmentStmt>(store).is_ok());
    assert!(ast.get_as::<AnnotatedAssignmentStmt>(annotated).is_ok());
    assert!(!parser.diagnostics().has_errors());
}

#[rstest::rstest]
fn parses_annotated_assignment_directly(
    #[from(parser_source)]
    #[with("statements", "annotated_attribute")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let id = parser.parse::<AnnotatedAssignmentStmt>().expect(source.text);

    assert!(parser.ast().get_as::<AnnotatedAssignmentStmt>(id).unwrap().value.is_some());
}

#[rstest::rstest]
#[case::call("invalid_annotated_call", "get()")]
#[case::tuple("invalid_annotated_tuple", "(x, y)")]
#[case::sum("invalid_annotated_expression", "a + b")]
fn rejects_non_assignable_annotations(
    #[case] name: &'static str,
    #[case] target: &str,
    #[from(parser_source)]
    #[with("statements", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let error = Diagnostic::from(parser.parse_statement().expect_err(name));

    assert!(error.message.contains("annotation"), "{error:?}");
    assert_eq!(&source.text[error.span.byte_range()], target);
}
