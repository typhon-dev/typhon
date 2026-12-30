//! Module lowering directly from arena nodes.

#[path = "fixtures/module.rs"]
pub mod fixtures;

use fixtures::ast;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::PassStmt;
use typhon_mir_builder::context::LoweringContext;
use typhon_mir_builder::error::LoweringError;
use typhon_source::types::Span;

#[rstest::rstest]
fn lowers_functions_in_statement_order(mut ast: Ast) {
    let span = Span::default();
    let [first, second] = ["alpha", "beta"].map(|name| {
        let function = FunctionDecl::new(ast.intern(name), vec![], vec![]);

        ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), span)
    });
    let module = Module::new(ast.intern("example"), vec![second, first]);
    let root = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);
    let mut context = LoweringContext::new(&ast, "example".to_string());

    context.lower_as::<Module>(root).expect("valid module");

    let mir = context.build();
    let names: Vec<_> = mir.functions.iter().map(|function| function.name.as_str()).collect();

    assert_eq!(names, ["beta", "alpha"]);
}

#[rstest::rstest]
fn rejects_top_level_pass_at_its_own_span(mut ast: Ast) {
    let span = Span::new(7, 11);
    let pass = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt::new()), span);
    let module = Module::new(ast.intern("example"), vec![pass]);
    let root = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), Span::new(0, 12));
    let mut context = LoweringContext::new(&ast, "example".to_string());
    let error = context.lower_as::<Module>(root).expect_err("unsupported statement");

    assert!(matches!(error, LoweringError::UnsupportedNode { .. }));
    assert_eq!(error.span(), span);
}

#[rstest::rstest]
fn reports_missing_statement_as_internal_error(mut ast: Ast) {
    let module = Module::new(ast.intern("example"), vec![NodeId::new(42, 0)]);
    let root = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), Span::default());
    let mut context = LoweringContext::new(&ast, "example".to_string());

    assert!(matches!(context.lower_as::<Module>(root), Err(LoweringError::InternalError { .. })));
}
