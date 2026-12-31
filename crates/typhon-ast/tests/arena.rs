//! Generation checks for AST handles and concrete payload access.

#[path = "fixtures/slots.rs"]
pub mod slots;
#[path = "fixtures/visitors.rs"]
pub mod visitors;

use std::any;

use slots::{ReusedSlotFixture, reused_slot};
use typhon_ast::expressions::{
    FmtStringExpr,
    FmtStringPart,
    TemplateStringExpr,
    TemplateStringPart,
    VariableExpr,
};
use typhon_ast::modules::Module as AstModule;
use typhon_ast::node::{AnyNode, AstNode, NodeId, NodeKind};
use typhon_ast::statements::PassStmt;
use typhon_ast::visitor::VisitorError;
use typhon_source::types::Span;
use visitors::{ArenaFixture, ModuleArenaFixture, arena, module_arena};

#[rstest::rstest]
fn get_as_rejects_unrelated_types_with_the_same_name(module_arena: ModuleArenaFixture) {
    #[derive(Debug)]
    struct Module;

    let ModuleArenaFixture { ast, module_id } = module_arena;
    let node = ast.get_node(module_id).expect("the module is live");

    assert!(node.data.get_as::<AstModule>().is_ok());
    assert!(node.data.get_as::<Module>().is_err());
    assert_eq!(ast.get_as::<Module>(module_id).unwrap_err(), VisitorError::TypeMismatch {
        actual: String::from("Module"),
        expected: any::type_name::<Module>().to_owned(),
        node_id: module_id,
    });
}

#[rstest::rstest]
fn interpolations_visit_only_their_fields_in_source_order(arena: ArenaFixture) {
    let ArenaFixture { mut ast, span } = arena;
    let [first, second] = ["a", "b"].map(|name| {
        let variable = VariableExpr::new(ast.intern(name));

        ast.alloc_node(NodeKind::Expression, AnyNode::VariableExpr(variable), span)
    });
    let template = TemplateStringExpr::new(vec![
        TemplateStringPart::Literal("prefix".to_owned()),
        TemplateStringPart::Expression(first),
    ]);
    let inner = ast.alloc_node(NodeKind::Expression, AnyNode::TemplateStringExpr(template), span);
    let formatted = FmtStringExpr::new(
        vec![
            FmtStringPart::Expression(inner),
            FmtStringPart::Literal("separator".to_owned()),
            FmtStringPart::Expression(second),
        ],
        false,
    );

    assert_eq!(formatted.children(), [inner, second]);

    let root = ast.alloc_node(NodeKind::Expression, AnyNode::FmtStringExpr(formatted), span);

    assert_eq!(ast.collect_nodes_pre_order(root), [root, inner, first, second]);
}

#[rstest::rstest]
fn parent_lookup_hides_removed_parents_even_after_reuse(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, .. } = reused_slot;

    assert!(ast.set_parent(replacement, module_id));
    assert_eq!(ast.get_parent(replacement), Some(module_id));
    assert!(ast.remove(module_id));
    assert_eq!(ast.get_parent(replacement), None);

    let next = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt), Span::new(0, 5));

    assert_eq!(next.index(), module_id.index());
    assert_eq!(ast.get_parent(replacement), None);
}

#[rstest::rstest]
fn parent_lookup_rejects_stale_children(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, stale } = reused_slot;

    assert!(ast.set_parent(replacement, module_id));
    assert_eq!(ast.get_parent(stale), None);
    assert_eq!(ast.get_parent(replacement), Some(module_id));
}

#[rstest::rstest]
fn pre_order_stops_before_visiting_a_stale_child(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, stale, .. } = reused_slot;
    let module = AstModule::new(ast.intern("example"), vec![stale]);
    let root = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), Span::new(0, 5));

    assert_eq!(ast.collect_nodes_pre_order(root), vec![root]);
    assert_eq!(ast.find_node(stale, |_| true), None);
}

#[rstest::rstest]
fn removal_clears_only_the_current_root(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, .. } = reused_slot;

    ast.set_root(module_id);

    assert!(ast.remove(replacement));
    assert_eq!(ast.root(), Some(module_id));
    assert!(ast.remove(module_id));
    assert_eq!(ast.root(), None);
}

#[rstest::rstest]
fn reused_slot_rejects_old_handles(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, stale } = reused_slot;

    assert!(!ast.node_exists(stale));
    assert!(ast.get_node(stale).is_none());
    assert!(ast.get_node_mut(stale).is_none());
    assert_eq!(ast.get_as::<PassStmt>(stale).unwrap_err(), VisitorError::NodeNotFound(stale));
    assert!(!ast.remove(stale));
    assert!(ast.node_exists(module_id));
    assert!(ast.node_exists(replacement));
    assert!(ast.get_as::<PassStmt>(replacement).is_ok());

    let new_span = Span::new(10, 14);

    ast.get_node_mut(replacement).expect("the replacement is live").span = new_span;

    assert_eq!(ast.get_node(replacement).map(|node| node.span), Some(new_span));
}

#[rstest::rstest]
fn set_parent_rejects_invalid_children(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, stale } = reused_slot;
    let missing = NodeId::new(u32::MAX, 1);

    assert!(!ast.set_parent(stale, module_id));
    assert!(!ast.set_parent(missing, module_id));
    assert_eq!(ast.get_parent(replacement), None);
}

#[rstest::rstest]
fn set_parent_rejects_invalid_parents_without_changing_links(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, replacement, stale } = reused_slot;
    let missing = NodeId::new(u32::MAX, 1);

    assert!(ast.set_parent(replacement, module_id));
    assert!(!ast.set_parent(replacement, stale));
    assert!(!ast.set_parent(replacement, missing));
    assert_eq!(ast.get_parent(replacement), Some(module_id));
}

#[rstest::rstest]
fn set_root_ignores_stale_and_missing_handles(reused_slot: ReusedSlotFixture) {
    let ReusedSlotFixture { mut ast, module_id, stale, .. } = reused_slot;

    ast.set_root(stale);

    assert_eq!(ast.root(), None);

    ast.set_root(module_id);
    ast.set_root(NodeId::new(u32::MAX, 1));

    assert_eq!(ast.root(), Some(module_id));
}
