//! Tests for the Visitable trait implementation.

use typhon_ast::ast::AST;
use typhon_ast::nodes::{
    AnyNode,
    BasicIdent,
    BinaryOpExpr,
    BinaryOpKind,
    BreakStmt,
    CallableType,
    ContinueStmt,
    DictExpr,
    FromImportStmt,
    GenericType,
    ImportStmt,
    LiteralExpr,
    LiteralValue,
    Module,
    NodeID,
    NodeKind,
    PassStmt,
    TupleExpr,
    UnaryOpExpr,
    UnaryOpKind,
    UnionType,
};
use typhon_ast::symbols::SymbolID;
use typhon_ast::visitor::{Visitable, Visitor, VisitorResult};
use typhon_source::types::Span;

struct TestVisitor {
    visited_nodes: Vec<&'static str>,
}

impl TestVisitor {
    const fn new() -> Self {
        Self { visited_nodes: Vec::new() }
    }
}

impl Visitor<()> for TestVisitor {
    fn visit(&mut self, _node_id: NodeID) -> Option<()> {
        self.visited_nodes.push("visit");

        None
    }

    fn visit_basic_ident(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_basic_ident");

        Ok(())
    }

    fn visit_binary_op_expr(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_binary_op_expr");

        Ok(())
    }

    fn visit_break_stmt(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_break_stmt");

        Ok(())
    }

    fn visit_callable_type(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_callable_type");

        Ok(())
    }

    fn visit_continue_stmt(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_continue_stmt");

        Ok(())
    }

    fn visit_dict_expr(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_dict_expr");

        Ok(())
    }

    fn visit_from_import_stmt(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_from_import_stmt");

        Ok(())
    }

    fn visit_generic_type(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_generic_type");

        Ok(())
    }

    fn visit_import_stmt(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_import_stmt");

        Ok(())
    }

    fn visit_literal_expr(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_literal_expr");

        Ok(())
    }

    fn visit_module(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_module");

        Ok(())
    }

    fn visit_pass_stmt(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_pass_stmt");

        Ok(())
    }

    fn visit_tuple_expr(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_tuple_expr");

        Ok(())
    }

    fn visit_unary_op_expr(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_unary_op_expr");

        Ok(())
    }

    fn visit_union_type(&mut self, _node_id: NodeID) -> VisitorResult<()> {
        self.visited_nodes.push("visit_union_type");

        Ok(())
    }
}

#[test]
fn any_node_dispatches_to_expression_visitors() {
    let mut ast = AST::new();
    let span = Span::new(0, 5);
    let left = NodeID::new(0, 0);
    let right = NodeID::new(1, 0);
    let raw = SymbolID::new(0);
    let binary = BinaryOpExpr::new(BinaryOpKind::Add, left, right);
    let binary_id = ast.alloc_node(NodeKind::Expression, AnyNode::BinaryOpExpr(binary), span);
    let unary = UnaryOpExpr::new(UnaryOpKind::Neg, left);
    let unary_id = ast.alloc_node(NodeKind::Expression, AnyNode::UnaryOpExpr(unary), span);
    let literal = LiteralExpr::new(LiteralValue::Int(0), raw);
    let literal_id = ast.alloc_node(NodeKind::Expression, AnyNode::LiteralExpr(literal), span);
    let mut visitor = TestVisitor::new();

    for node_id in [binary_id, unary_id, literal_id] {
        if let Some(node) = ast.get_node(node_id) {
            drop(node.data.accept(&mut visitor, node_id));
        }
    }

    assert_eq!(visitor.visited_nodes, vec![
        "visit_binary_op_expr",
        "visit_unary_op_expr",
        "visit_literal_expr"
    ]);
}

#[test]
fn any_node_dispatches_to_module_visitor() {
    let mut ast = AST::new();
    let span = Span::new(0, 5);
    let module = Module::new(SymbolID::new(0), vec![]);
    let module_id = ast.alloc_node(NodeKind::Module, AnyNode::Module(module), span);
    let mut visitor = TestVisitor::new();

    if let Some(node) = ast.get_node(module_id) {
        drop(node.data.accept(&mut visitor, module_id));
    }

    assert_eq!(visitor.visited_nodes, vec!["visit_module"]);
}

#[test]
fn concrete_expression_nodes_are_visitable() {
    let node_id = NodeID::new(1, 1);
    let binary = BinaryOpExpr::new(BinaryOpKind::Add, node_id, node_id);
    let mut visitor = TestVisitor::new();

    drop(binary.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec!["visit_binary_op_expr"]);
}

#[test]
fn concrete_statement_nodes_are_visitable() {
    let node_id = NodeID::placeholder();
    let pass = PassStmt::new();
    let break_stmt = BreakStmt::new();
    let continue_stmt = ContinueStmt::new();
    let mut visitor = TestVisitor::new();

    drop(pass.accept(&mut visitor, node_id));
    drop(break_stmt.accept(&mut visitor, node_id));
    drop(continue_stmt.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec![
        "visit_pass_stmt",
        "visit_break_stmt",
        "visit_continue_stmt"
    ]);
}

#[test]
fn concrete_collection_nodes_are_visitable() {
    let node_id = NodeID::new(1, 1);
    let dict = DictExpr::new(vec![(node_id, node_id)]);
    let tuple = TupleExpr::new(vec![node_id]);
    let mut visitor = TestVisitor::new();

    drop(dict.accept(&mut visitor, node_id));
    drop(tuple.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec!["visit_dict_expr", "visit_tuple_expr"]);
}

#[test]
fn concrete_module_nodes_are_visitable() {
    let node_id = NodeID::new(1, 1);
    let import = ImportStmt::new(vec![SymbolID::new(0)], None);
    let from_import =
        FromImportStmt::new(vec![SymbolID::new(0)], vec![(SymbolID::new(1), None)], 0);
    let mut visitor = TestVisitor::new();

    drop(import.accept(&mut visitor, node_id));
    drop(from_import.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec!["visit_import_stmt", "visit_from_import_stmt"]);
}

#[test]
fn concrete_identifier_nodes_are_visitable() {
    let node_id = NodeID::new(1, 1);
    let basic = BasicIdent::new(SymbolID::new(0));
    let mut visitor = TestVisitor::new();

    drop(basic.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec!["visit_basic_ident"]);
}

#[test]
fn concrete_type_nodes_are_visitable() {
    let node_id = NodeID::new(1, 1);
    let generic = GenericType::new(node_id, vec![node_id]);
    let callable = CallableType::new(vec![node_id], node_id);
    let union = UnionType::new(vec![node_id]);
    let mut visitor = TestVisitor::new();

    drop(generic.accept(&mut visitor, node_id));
    drop(callable.accept(&mut visitor, node_id));
    drop(union.accept(&mut visitor, node_id));

    assert_eq!(visitor.visited_nodes, vec![
        "visit_generic_type",
        "visit_callable_type",
        "visit_union_type"
    ]);
}
