//! Small arenas for exercising typed visitor dispatch.

use typhon_ast::ast::Ast;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::symbols::SymbolId;
use typhon_source::types::Span;

pub(crate) struct ArenaFixture {
    pub(crate) ast: Ast,
    pub(crate) span: Span,
}

pub(crate) struct ModuleArenaFixture {
    pub(crate) ast: Ast,
    pub(crate) module_id: NodeId,
}

#[rstest::fixture]
pub(super) fn arena() -> ArenaFixture {
    ArenaFixture { ast: Ast::new(), span: Span::new(0, 5) }
}

#[rstest::fixture]
pub(super) fn module_arena(arena: ArenaFixture) -> ModuleArenaFixture {
    let ArenaFixture { mut ast, span } = arena;
    let module = Module::new(SymbolId::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);

    ModuleArenaFixture { ast, module_id }
}
