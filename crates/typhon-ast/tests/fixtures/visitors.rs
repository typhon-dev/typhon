//! Small arenas for exercising typed visitor dispatch.

use typhon_ast::ast::AST;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::symbols::SymbolID;
use typhon_source::types::Span;

#[rstest::fixture]
pub(super) fn arena() -> (AST, Span) {
    (AST::new(), Span::new(0, 5))
}

#[rstest::fixture]
pub(super) fn module_arena(arena: (AST, Span)) -> (AST, NodeID) {
    let (mut ast, span) = arena;
    let module = Module::new(SymbolID::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);

    (ast, module_id)
}
