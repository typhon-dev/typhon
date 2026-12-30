//! An arena with two generations of the same statement slot.

use typhon_ast::ast::Ast;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::PassStmt;
use typhon_source::types::Span;

use crate::visitors::{ModuleArenaFixture, module_arena};

pub(crate) struct ReusedSlotFixture {
    pub(crate) ast: Ast,
    pub(crate) module_id: NodeId,
    pub(crate) replacement: NodeId,
    pub(crate) stale: NodeId,
}

#[rstest::fixture]
pub(super) fn reused_slot(module_arena: ModuleArenaFixture) -> ReusedSlotFixture {
    let ModuleArenaFixture { mut ast, module_id } = module_arena;
    let span = Span::new(1, 5);
    let stale = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt), span);

    assert!(ast.remove(stale));

    let replacement = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt), span);

    assert_eq!(stale.index(), replacement.index());
    assert_ne!(stale.generation(), replacement.generation());

    ReusedSlotFixture { ast, module_id, replacement, stale }
}
