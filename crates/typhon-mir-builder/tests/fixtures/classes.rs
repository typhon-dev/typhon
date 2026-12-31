//! Typed class declarations constructed directly in an AST arena.

use std::iter;

use typhon_ast::ast::Ast;
use typhon_ast::declarations::{ClassDecl, FunctionDecl};
use typhon_ast::expressions::{
    AttributeExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    LiteralExpr,
    LiteralValue,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{AnnotatedAssignmentStmt, AssignmentStmt, PassStmt, ReturnStmt};
use typhon_mir::module::MirModule;
use typhon_mir_builder::context::LoweringContext;
use typhon_mir_builder::error::LoweringResult;
use typhon_source::types::Span;

/// Arena for one class and its methods.
pub(crate) struct ClassAstFixture {
    ast: Ast,
}

impl ClassAstFixture {
    /// Annotate the same field twice, with only the second annotation carrying an initializer.
    pub(crate) fn annotated_field(&mut self) -> LoweringResult<MirModule> {
        let value = self.variable("initial");
        let body = [None, Some(value)].map(|initializer| {
            let target = self.attribute("value");
            let ty = self.variable("int");
            let stmt = AnnotatedAssignmentStmt::new(target, ty, initializer);

            self.ast.alloc_node(
                NodeKind::Statement,
                AnyNode::AnnotatedAssignmentStmt(stmt),
                Span::default(),
            )
        });
        let init = self.method("Counter", "__init__", &[("initial", "int")], None, body.to_vec());

        self.lower("Counter", vec![init])
    }

    fn assign(&mut self, field: &str, value: NodeId) -> NodeId {
        let target = self.attribute(field);
        let assignment = AssignmentStmt::new(target, value);

        self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::AssignmentStmt(assignment),
            Span::default(),
        )
    }

    fn attribute(&mut self, field: &str) -> NodeId {
        let receiver = self.variable("self");
        let attribute = AttributeExpr::new(receiver, self.ast.intern(field));

        self.expression(AnyNode::AttributeExpr(attribute))
    }

    /// Lower an initializer and two arithmetic methods that update the same field.
    pub(crate) fn calculator(&mut self) -> LoweringResult<MirModule> {
        let initial = self.variable("initial");
        let assignment = self.assign("value", initial);
        let init =
            self.method("Calculator", "__init__", &[("initial", "int")], None, vec![assignment]);
        let [add, multiply] =
            [("add", BinaryOpKind::Add), ("multiply", BinaryOpKind::Mul)].map(|(name, op)| {
                let left = self.attribute("value");
                let right = self.variable("x");
                let value =
                    self.expression(AnyNode::BinaryOpExpr(BinaryOpExpr::new(op, left, right)));
                let update = self.assign("value", value);
                let field = self.attribute("value");
                let result = self.return_value(field);

                self.method("Calculator", name, &[("x", "int")], Some("int"), vec![update, result])
            });

        self.lower("Calculator", vec![init, add, multiply])
    }

    /// Lower a class whose only statement is `pass`.
    pub(crate) fn empty(&mut self) -> LoweringResult<MirModule> {
        let pass = self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::PassStmt(PassStmt::new()),
            Span::default(),
        );

        self.lower("Empty", vec![pass])
    }

    fn expression(&mut self, expression: AnyNode) -> NodeId {
        self.ast.alloc_node(NodeKind::Expression, expression, Span::default())
    }

    fn lower(&mut self, name: &str, body: Vec<NodeId>) -> LoweringResult<MirModule> {
        let class = ClassDecl::new(self.ast.intern(name), vec![], body);
        let root =
            self.ast.alloc_node(NodeKind::Declaration, AnyNode::ClassDecl(class), Span::default());
        let mut context = LoweringContext::new(&self.ast, "test_module".to_string());

        context.lower_class(root)?;

        Ok(context.build())
    }

    fn method(
        &mut self,
        class: &str,
        name: &str,
        args: &[(&str, &str)],
        returns: Option<&str>,
        body: Vec<NodeId>,
    ) -> NodeId {
        let parameters = iter::once(("self", class))
            .chain(args.iter().copied())
            .map(|(arg, ty)| {
                let annotation = self.variable(ty);
                let parameter = ParameterIdent::new(self.ast.intern(arg)).with_type(annotation);

                self.ast.alloc_node(
                    NodeKind::Identifier,
                    AnyNode::ParameterIdent(parameter),
                    Span::default(),
                )
            })
            .collect();
        let annotation = if let Some(ty) = returns {
            self.variable(ty)
        } else {
            let literal = LiteralExpr::new(LiteralValue::None, self.ast.intern("None"));

            self.expression(AnyNode::LiteralExpr(literal))
        };
        let method =
            FunctionDecl::new(self.ast.intern(name), parameters, body).with_return_type(annotation);

        self.ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(method), Span::default())
    }

    /// Lower two ordered field assignments in the initializer.
    pub(crate) fn point(&mut self) -> LoweringResult<MirModule> {
        let [x, y] = ["x", "y"].map(|name| {
            let value = self.variable(name);

            self.assign(name, value)
        });
        let init =
            self.method("Point", "__init__", &[("x", "int"), ("y", "int")], None, vec![x, y]);

        self.lower("Point", vec![init])
    }

    fn return_value(&mut self, value: NodeId) -> NodeId {
        let statement = ReturnStmt::new(Some(value));

        self.ast.alloc_node(NodeKind::Statement, AnyNode::ReturnStmt(statement), Span::default())
    }

    /// Lower a public method that calls a private getter.
    pub(crate) fn secret_keeper(&mut self) -> LoweringResult<MirModule> {
        let secret = self.variable("secret");
        let assignment = self.assign("secret", secret);
        let init =
            self.method("SecretKeeper", "__init__", &[("secret", "str")], None, vec![assignment]);
        let field = self.attribute("secret");
        let read = self.return_value(field);
        let getter = self.method("SecretKeeper", "_get_secret", &[], Some("str"), vec![read]);
        let callee = self.attribute("_get_secret");
        let call = self.expression(AnyNode::CallExpr(CallExpr::new(callee, vec![], vec![])));
        let result = self.return_value(call);
        let reveal = self.method("SecretKeeper", "reveal", &[], Some("str"), vec![result]);

        self.lower("SecretKeeper", vec![init, getter, reveal])
    }

    fn variable(&mut self, name: &str) -> NodeId {
        let variable = VariableExpr::new(self.ast.intern(name));

        self.expression(AnyNode::VariableExpr(variable))
    }
}

/// Provide a fresh arena for each lowering case.
#[rstest::fixture]
pub(crate) fn class_ast() -> ClassAstFixture {
    ClassAstFixture { ast: Ast::new() }
}
