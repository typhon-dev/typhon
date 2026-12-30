//! Lowering without semantic analysis for expression and symbol queries.

use typhon_ast::ast::Ast;
use typhon_ast::node::NodeId;
use typhon_mir_builder::context::LoweringContext;

static EMPTY_AST: Ast = Ast::new();

/// Share only the immutable arena; each context owns its own type cache and locals.
#[rstest::fixture]
pub fn lowering_context() -> LoweringContext<'static, 'static> {
    LoweringContext::new(&EMPTY_AST, "test_module".to_string())
}

/// Identify an expression by its arena index in generation zero.
#[rstest::fixture]
pub fn node_id(#[default(0)] index: u32) -> NodeId {
    NodeId::new(index, 0)
}
