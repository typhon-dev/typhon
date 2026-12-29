//! Lowering without semantic analysis for expression and symbol queries.

use typhon_ast::ast::AST;
use typhon_ast::node::NodeID;
use typhon_mir_builder::context::LoweringContext;

static EMPTY_AST: AST = AST::new();

/// Identify an expression by its arena index in generation zero.
#[rstest::fixture]
pub fn node_id(#[default(0)] index: u32) -> NodeID {
    NodeID::new(index, 0)
}

/// Share only the immutable arena; each context owns its own type cache and locals.
#[rstest::fixture]
pub fn untyped_context() -> LoweringContext<'static, 'static> {
    LoweringContext::new(&EMPTY_AST, "test_module".to_string())
}
