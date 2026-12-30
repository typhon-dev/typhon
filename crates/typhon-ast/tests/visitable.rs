//! Tests for the typed [`AstVisitor`] and [`VisitNode`] traits.

#[path = "fixtures/visitors.rs"]
pub mod fixtures;

use std::{any, ptr};

use fixtures::{ArenaFixture, ModuleArenaFixture, arena, module_arena};
use typhon_ast::ast::Ast;
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    LiteralExpr,
    LiteralValue,
    UnaryOpExpr,
    UnaryOpKind,
};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::symbols::SymbolId;
use typhon_ast::visitor::{AstVisitor, VisitNode, VisitorResult};

struct RecordingVisitor<'ast> {
    ast: &'ast Ast,
    visited_kinds: Vec<&'static str>,
}

impl<'ast> RecordingVisitor<'ast> {
    const fn new(ast: &'ast Ast) -> Self {
        Self { ast, visited_kinds: vec![] }
    }
}

impl AstVisitor for RecordingVisitor<'_> {
    type Output = ();

    fn ast(&self) -> &Ast {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeId) -> Option<Self::Output> {
        self.visit_as::<Module>(node_id)
            .or_else(|_| self.visit_as::<BinaryOpExpr>(node_id))
            .or_else(|_| self.visit_as::<UnaryOpExpr>(node_id))
            .or_else(|_| self.visit_as::<LiteralExpr>(node_id))
            .ok()
    }
}

impl VisitNode<BinaryOpExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeId, _binary: &BinaryOpExpr) -> VisitorResult<()> {
        self.visited_kinds.push("binary_op");

        Ok(())
    }
}

impl VisitNode<LiteralExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeId, _literal: &LiteralExpr) -> VisitorResult<()> {
        self.visited_kinds.push("literal");

        Ok(())
    }
}

impl VisitNode<Module> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeId, _module: &Module) -> VisitorResult<()> {
        self.visited_kinds.push("module");

        Ok(())
    }
}

impl VisitNode<UnaryOpExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeId, _unary: &UnaryOpExpr) -> VisitorResult<()> {
        self.visited_kinds.push("unary_op");

        Ok(())
    }
}

#[test]
fn get_as_preserves_the_concrete_payload_reference() {
    let node = AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(42), SymbolId::new(0)));
    let AnyNode::LiteralExpr(payload) = &node else {
        unreachable!("the test constructs a literal expression");
    };
    let actual = node.get_as::<LiteralExpr>().expect("the payload type matches");

    assert!(ptr::eq(actual, payload));
}

#[test]
fn get_as_rejects_a_different_payload_type() {
    let node = AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(42), SymbolId::new(0)));
    let error = node.get_as::<BinaryOpExpr>().expect_err("the payload is not a binary operation");

    assert_eq!(
        error,
        format!("Type mismatch: expected {}, got Expression", any::type_name::<BinaryOpExpr>())
    );
}

#[rstest::rstest]
fn visit_any_dispatches_to_module_handler(module_arena: ModuleArenaFixture) {
    let ModuleArenaFixture { ast, module_id } = module_arena;
    let mut visitor = RecordingVisitor::new(&ast);

    visitor.visit_any(module_id);

    assert_eq!(visitor.visited_kinds, vec!["module"]);
}

#[rstest::rstest]
fn visit_any_dispatches_to_typed_handlers_by_node_type(arena: ArenaFixture) {
    let ArenaFixture { mut ast, span } = arena;
    let left = NodeId::new(0, 0);
    let right = NodeId::new(1, 0);
    let symbol = SymbolId::new(0);
    let binary = BinaryOpExpr::new(BinaryOpKind::Add, left, right);
    let binary_id = ast.alloc_node(NodeKind::Expression, AnyNode::BinaryOpExpr(binary), span);
    let unary = UnaryOpExpr::new(UnaryOpKind::Neg, left);
    let unary_id = ast.alloc_node(NodeKind::Expression, AnyNode::UnaryOpExpr(unary), span);
    let literal = LiteralExpr::new(LiteralValue::Int(0), symbol);
    let literal_id = ast.alloc_node(NodeKind::Expression, AnyNode::LiteralExpr(literal), span);
    let mut visitor = RecordingVisitor::new(&ast);

    for node_id in [binary_id, unary_id, literal_id] {
        visitor.visit_any(node_id);
    }

    assert_eq!(visitor.visited_kinds, vec!["binary_op", "unary_op", "literal"]);
}

#[rstest::rstest]
fn visit_as_returns_type_mismatch_for_wrong_type(module_arena: ModuleArenaFixture) {
    let ModuleArenaFixture { ast, module_id } = module_arena;
    let mut visitor = RecordingVisitor::new(&ast);

    // Attempting to visit the Module as a BinaryOpExpr should fail with a type mismatch.
    let result = visitor.visit_as::<BinaryOpExpr>(module_id);

    assert!(result.is_err(), "expected a type mismatch error");
    assert_eq!(visitor.visited_kinds.len(), 0);
}
