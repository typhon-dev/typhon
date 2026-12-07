//! Tests for the typed [`ASTVisitor`] and [`VisitNode`] traits.

use typhon_ast::ast::AST;
use typhon_ast::nodes::{
    AnyNode,
    BinaryOpExpr,
    BinaryOpKind,
    LiteralExpr,
    LiteralValue,
    Module,
    NodeID,
    NodeKind,
    UnaryOpExpr,
    UnaryOpKind,
};
use typhon_ast::symbols::SymbolID;
use typhon_ast::visitor::{ASTVisitor, VisitNode, VisitorResult};
use typhon_source::types::Span;

struct RecordingVisitor<'ast> {
    ast: &'ast AST,
    visited_kinds: Vec<&'static str>,
}

impl<'ast> RecordingVisitor<'ast> {
    const fn new(ast: &'ast AST) -> Self {
        Self { ast, visited_kinds: Vec::new() }
    }
}

impl ASTVisitor for RecordingVisitor<'_> {
    type Output = ();

    fn ast(&self) -> &AST {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeID) -> Option<Self::Output> {
        self.visit_as::<Module>(node_id)
            .or_else(|_| self.visit_as::<BinaryOpExpr>(node_id))
            .or_else(|_| self.visit_as::<UnaryOpExpr>(node_id))
            .or_else(|_| self.visit_as::<LiteralExpr>(node_id))
            .ok()
    }
}

impl VisitNode<Module> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _module: &Module) -> VisitorResult<()> {
        self.visited_kinds.push("module");

        Ok(())
    }
}

impl VisitNode<BinaryOpExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _binary: &BinaryOpExpr) -> VisitorResult<()> {
        self.visited_kinds.push("binary_op");

        Ok(())
    }
}

impl VisitNode<UnaryOpExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _unary: &UnaryOpExpr) -> VisitorResult<()> {
        self.visited_kinds.push("unary_op");

        Ok(())
    }
}

impl VisitNode<LiteralExpr> for RecordingVisitor<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _literal: &LiteralExpr) -> VisitorResult<()> {
        self.visited_kinds.push("literal");

        Ok(())
    }
}

#[test]
fn visit_any_dispatches_to_typed_handlers_by_node_type() {
    let mut ast = AST::new();
    let span = Span::new(0, 5);
    let left = NodeID::new(0, 0);
    let right = NodeID::new(1, 0);
    let symbol = SymbolID::new(0);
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

#[test]
fn visit_any_dispatches_to_module_handler() {
    let mut ast = AST::new();
    let span = Span::new(0, 5);
    let module = Module::new(SymbolID::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);

    let mut visitor = RecordingVisitor::new(&ast);

    visitor.visit_any(module_id);

    assert_eq!(visitor.visited_kinds, vec!["module"]);
}

#[test]
fn visit_as_returns_type_mismatch_for_wrong_type() {
    let mut ast = AST::new();
    let span = Span::new(0, 5);
    let module = Module::new(SymbolID::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);
    let mut visitor = RecordingVisitor::new(&ast);

    // Attempting to visit the Module as a BinaryOpExpr should fail with a type mismatch.
    let result = visitor.visit_as::<BinaryOpExpr>(module_id);

    assert!(result.is_err(), "expected a type mismatch error");
    assert!(visitor.visited_kinds.is_empty());
}
