//! Direct AST construction for nested integer functions.

use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    ListExpr,
    LiteralExpr,
    LiteralValue,
    SubscriptionExpr,
    TupleExpr,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::ReturnStmt;
use typhon_mir::module::MirModule;
use typhon_mir_builder::context::LoweringContext;
use typhon_source::types::Span;

/// Independent arena for a nested function tree.
pub(crate) struct ClosureAstFixture {
    ast: Ast,
}

impl ClosureAstFixture {
    /// Construct a left-associative sum.
    pub(crate) fn add(&mut self, left: NodeId, right: NodeId) -> NodeId {
        self.expression(AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::Add, left, right)))
    }

    /// Call a nested function with one positional argument.
    pub(crate) fn call(&mut self, name: &str, argument: NodeId) -> NodeId {
        let callee = self.variable(name);

        self.expression(AnyNode::CallExpr(CallExpr::new(callee, vec![argument], vec![])))
    }

    /// Return annotations use subscription expressions, including the parameter list and result.
    pub(crate) fn callable(&mut self, arity: usize, result: NodeId) -> NodeId {
        let base = self.variable("Callable");
        let types = (0..arity).map(|_| self.variable("int")).collect();
        let parameters = self.expression(AnyNode::ListExpr(ListExpr::new(types)));
        let index = self.expression(AnyNode::TupleExpr(TupleExpr::new(vec![parameters, result])));

        self.expression(AnyNode::SubscriptionExpr(SubscriptionExpr::new(base, index)))
    }

    fn expression(&mut self, node: AnyNode) -> NodeId {
        self.ast.alloc_node(NodeKind::Expression, node, Span::default())
    }

    /// Append a return statement after the optional nested declaration.
    pub(crate) fn function(
        &mut self,
        name: &str,
        parameters: &[&str],
        result: NodeId,
        nested: Option<NodeId>,
        value: NodeId,
    ) -> NodeId {
        let parameters = parameters
            .iter()
            .map(|name| {
                let annotation = self.variable("int");
                let parameter = ParameterIdent::new(self.ast.intern(name)).with_type(annotation);

                self.ast.alloc_node(
                    NodeKind::Identifier,
                    AnyNode::ParameterIdent(parameter),
                    Span::default(),
                )
            })
            .collect();
        let statement = AnyNode::ReturnStmt(ReturnStmt::new(Some(value)));
        let ret = self.ast.alloc_node(NodeKind::Statement, statement, Span::default());
        let body = nested.into_iter().chain([ret]).collect();
        let function =
            FunctionDecl::new(self.ast.intern(name), parameters, body).with_return_type(result);

        self.ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), Span::default())
    }

    /// Allocate an integer literal with its original decimal spelling.
    pub(crate) fn integer(&mut self, value: i64) -> NodeId {
        let raw = self.ast.intern(value.to_string());

        self.expression(AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(value), raw)))
    }

    /// Lower only the outer declaration so lowering must discover the nested functions.
    pub(crate) fn lower(&self, outer: NodeId) -> MirModule {
        let mut context = LoweringContext::new(&self.ast, "test_module".to_string());

        context.lower_function(outer).expect("nested function lowering should succeed");

        context.build()
    }

    /// Construct the shared `x + y + z` expression.
    pub(crate) fn sum_xyz(&mut self) -> NodeId {
        let [x, y, z] = ["x", "y", "z"].map(|name| self.variable(name));
        let xy = self.add(x, y);

        self.add(xy, z)
    }

    /// Allocate a name reference for an expression or annotation.
    pub(crate) fn variable(&mut self, name: &str) -> NodeId {
        let variable = VariableExpr::new(self.ast.intern(name));

        self.expression(AnyNode::VariableExpr(variable))
    }
}

/// Start a fresh nested function tree.
#[rstest::fixture]
pub(crate) fn closure_ast() -> ClosureAstFixture {
    ClosureAstFixture { ast: Ast::new() }
}
