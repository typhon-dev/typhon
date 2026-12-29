//! Small arenas for exercising typed visitor dispatch.

use typhon_ast::ast::Ast;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::symbols::SymbolId;
use typhon_source::types::Span;

#[rstest::fixture]
pub(super) fn arena() -> (Ast, Span) {
    (Ast::new(), Span::new(0, 5))
}

#[rstest::fixture]
pub(super) fn module_arena(arena: (Ast, Span)) -> (Ast, NodeId) {
    let (mut ast, span) = arena;
    let module = Module::new(SymbolId::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);

    (ast, module_id)
}
