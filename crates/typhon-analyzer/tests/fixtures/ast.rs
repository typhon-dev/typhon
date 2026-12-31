//! Direct AST fixtures for analyzer integration tests.

use core::mem;

use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::{ClassDecl, FunctionDecl};
use typhon_ast::expressions::{
    AttributeExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    ComprehensionFor,
    GroupingExpr,
    LambdaExpr,
    ListComprehensionExpr,
    LiteralExpr,
    LiteralValue,
    VariableExpr,
};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{
    AnnotatedAssignmentStmt,
    AssignmentStmt,
    BreakStmt,
    ContinueStmt,
    ExceptHandler,
    ForStmt,
    IfStmt,
    PassStmt,
    ReturnStmt,
    TryStmt,
    WhileStmt,
    WithStmt,
};
use typhon_source::types::Span;

#[derive(Clone, Copy, Debug)]
pub(crate) enum ReturnAnnotation {
    Identifier(&'static str),
    NoneLiteral,
    Variable(&'static str),
}

#[derive(Debug)]
pub(crate) struct AnalyzerAstFixture {
    pub(crate) ast: Ast,
    pub(crate) module_id: NodeId,
}

impl AnalyzerAstFixture {
    pub(crate) fn fallthrough(annotation: ReturnAnnotation) -> Self {
        let mut builder = AstFixtureBuilder::new();
        let return_type = match annotation {
            ReturnAnnotation::Identifier(name) => builder.type_identifier(name),
            ReturnAnnotation::NoneLiteral => {
                let raw = builder.ast.intern("None");

                builder.alloc(
                    NodeKind::Expression,
                    AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::None, raw)),
                )
            }
            ReturnAnnotation::Variable(name) => builder.variable(name),
        };
        let name = builder.ast.intern("answer");
        let body = vec![builder.pass_statement()];
        let function = FunctionDecl::new(name, vec![], body).with_return_type(return_type);
        let statement = builder.alloc(NodeKind::Declaration, AnyNode::FunctionDecl(function));

        builder.push_statement(statement);

        builder.finish()
    }

    pub(crate) fn validate(&self) -> Result<(), Vec<SemanticError>> {
        let mut context = AnalysisContext::new();

        // The validator consumes AST control flow and a symbol table, not earlier pass execution.
        context.validate_semantics(&self.ast, self.module_id)
    }
}

#[derive(Debug)]
pub(crate) struct AstFixtureBuilder {
    ast: Ast,
    statements: Vec<NodeId>,
}

impl AstFixtureBuilder {
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self { ast: Ast::new(), statements: vec![] }
    }

    fn alloc(&mut self, kind: NodeKind, node: AnyNode) -> NodeId {
        self.ast.alloc_node(kind, node, Span::default())
    }

    pub(crate) fn annotated_attribute(
        &mut self,
        receiver: &str,
        annotation: &str,
        value: NodeId,
    ) -> NodeId {
        let variable = self.variable(receiver);
        let attribute = AttributeExpr::new(variable, self.ast.intern("value"));
        let target = self.alloc(NodeKind::Expression, AnyNode::AttributeExpr(attribute));
        let ty = self.variable(annotation);
        let stmt = AnnotatedAssignmentStmt::new(target, ty, Some(value));

        self.alloc(NodeKind::Statement, AnyNode::AnnotatedAssignmentStmt(stmt))
    }

    pub(crate) fn annotated_name(
        &mut self,
        name: &str,
        annotation: &str,
        value: Option<NodeId>,
    ) -> NodeId {
        let variable = self.variable(name);
        let group = GroupingExpr::new(variable);
        let target = self.alloc(NodeKind::Expression, AnyNode::GroupingExpr(group));
        let ty = self.variable(annotation);
        let stmt = AnnotatedAssignmentStmt::new(target, ty, value);

        self.alloc(NodeKind::Statement, AnyNode::AnnotatedAssignmentStmt(stmt))
    }

    fn assignment(&mut self, target: NodeId, value: NodeId) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::AssignmentStmt(AssignmentStmt::new(target, value)))
    }

    #[must_use]
    pub(crate) fn assignment_int(&mut self, name: &str, value: i64) -> NodeId {
        let target = self.variable(name);
        let value = self.int_literal(value);

        self.assignment(target, value)
    }

    #[must_use]
    pub(crate) fn assignment_node(&mut self, name: &str, value: NodeId) -> NodeId {
        let target = self.variable(name);

        self.assignment(target, value)
    }

    #[must_use]
    pub(crate) fn assignment_var(&mut self, name: &str, value_name: &str) -> NodeId {
        let value = self.variable(value_name);

        self.assignment_node(name, value)
    }

    #[must_use]
    pub(crate) fn binary_add(&mut self, left: NodeId, right: NodeId) -> NodeId {
        self.alloc(
            NodeKind::Expression,
            AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::Add, left, right)),
        )
    }

    #[must_use]
    pub(crate) fn bool_literal(&mut self, value: bool) -> NodeId {
        let raw = self.ast.intern(if value { "True" } else { "False" });

        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(value), raw)),
        )
    }

    #[must_use]
    pub(crate) fn break_statement(&mut self) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::BreakStmt(BreakStmt::new()))
    }

    #[must_use]
    pub(crate) fn call(&mut self, name: &str) -> NodeId {
        let callee = self.variable(name);

        self.alloc(NodeKind::Expression, AnyNode::CallExpr(CallExpr::new(callee, vec![], vec![])))
    }

    #[must_use]
    pub(crate) fn class_decl(&mut self, name: &str, body: Vec<NodeId>) -> NodeId {
        let name = self.ast.intern(name);
        let class = ClassDecl::new(name, vec![], body);

        self.alloc(NodeKind::Declaration, AnyNode::ClassDecl(class))
    }

    #[must_use]
    pub(crate) fn continue_statement(&mut self) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::ContinueStmt(ContinueStmt::new()))
    }

    #[must_use]
    pub(crate) fn finish(mut self) -> AnalyzerAstFixture {
        let module_name = self.ast.intern("test");
        let statements = mem::take(&mut self.statements);
        let module = Module::new(module_name, statements);
        let module_id = self.alloc(NodeKind::Module, AnyNode::Module(module));

        self.ast.set_root(module_id);

        AnalyzerAstFixture { ast: self.ast, module_id }
    }

    #[must_use]
    pub(crate) fn for_loop(
        &mut self,
        target_name: &str,
        iter_name: &str,
        body: Vec<NodeId>,
    ) -> NodeId {
        let target = self.variable(target_name);
        let iter = self.variable(iter_name);

        self.alloc(NodeKind::Statement, AnyNode::ForStmt(ForStmt::new(target, iter, body)))
    }

    #[must_use]
    pub(crate) fn function_decl(
        &mut self,
        name: &str,
        parameter_names: &[&str],
        return_type: &str,
        body: Vec<NodeId>,
    ) -> NodeId {
        let name = self.ast.intern(name);
        let parameters = parameter_names
            .iter()
            .map(|parameter_name| self.parameter(parameter_name, "int"))
            .collect();
        let return_type = self.type_identifier(return_type);
        let function = FunctionDecl::new(name, parameters, body).with_return_type(return_type);

        self.alloc(NodeKind::Declaration, AnyNode::FunctionDecl(function))
    }

    #[must_use]
    pub(crate) fn if_else(&mut self, body: Vec<NodeId>, else_body: Vec<NodeId>) -> NodeId {
        let condition = self.bool_literal(true);
        let statement = IfStmt::new(condition, body, vec![], Some(else_body));

        self.alloc(NodeKind::Statement, AnyNode::IfStmt(statement))
    }

    #[must_use]
    pub(crate) fn import(&mut self, module: &str) -> NodeId {
        let module = self.ast.intern(module);

        self.alloc(NodeKind::Statement, AnyNode::ImportStmt(ImportStmt::new(vec![module], None)))
    }

    #[must_use]
    pub(crate) fn import_from(&mut self, module: &str, name: &str) -> NodeId {
        let module = self.ast.intern(module);
        let name = self.ast.intern(name);

        self.alloc(
            NodeKind::Statement,
            AnyNode::FromImportStmt(FromImportStmt::new(vec![module], vec![(name, None)], 0)),
        )
    }

    #[must_use]
    pub(crate) fn int_literal(&mut self, value: i64) -> NodeId {
        let raw = self.ast.intern(value.to_string());

        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(value), raw)),
        )
    }

    #[must_use]
    pub(crate) fn lambda(&mut self, parameter_names: &[&str], body: NodeId) -> NodeId {
        let parameters = parameter_names
            .iter()
            .map(|parameter_name| self.parameter(parameter_name, "int"))
            .collect();
        let lambda = LambdaExpr::new(parameters, body);

        self.alloc(NodeKind::Expression, AnyNode::LambdaExpr(lambda))
    }

    #[must_use]
    pub(crate) fn list_comprehension(
        &mut self,
        element_name: &str,
        target_name: &str,
        iter_name: &str,
    ) -> NodeId {
        let element = self.variable(element_name);
        let target = self.variable(target_name);
        let iter = self.variable(iter_name);
        let generator = ComprehensionFor::new(target, iter, vec![]);
        let comprehension = ListComprehensionExpr::new(element, vec![generator]);

        self.alloc(NodeKind::Expression, AnyNode::ListComprehensionExpr(comprehension))
    }

    fn parameter(&mut self, name: &str, type_name: &str) -> NodeId {
        let name = self.ast.intern(name);
        let type_annotation = self.type_identifier(type_name);
        let parameter = ParameterIdent::new(name).with_type(type_annotation);

        self.alloc(NodeKind::Identifier, AnyNode::ParameterIdent(parameter))
    }

    #[must_use]
    pub(crate) fn pass_statement(&mut self) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::PassStmt(PassStmt::new()))
    }

    pub(crate) fn push_statement(&mut self, statement: NodeId) {
        self.statements.push(statement);
    }

    #[must_use]
    pub(crate) fn return_node(&mut self, value: NodeId) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::ReturnStmt(ReturnStmt::new(Some(value))))
    }

    #[must_use]
    pub(crate) fn return_var(&mut self, name: &str) -> NodeId {
        let value = self.variable(name);

        self.return_node(value)
    }

    #[must_use]
    pub(crate) fn try_except(
        &mut self,
        exception_type: NodeId,
        alias: NodeId,
        body: Vec<NodeId>,
        handler_body: Vec<NodeId>,
    ) -> NodeId {
        let handler =
            ExceptHandler::new(handler_body).with_exception_type(exception_type).with_name(alias);
        let handler_id = self.alloc(NodeKind::Statement, AnyNode::ExceptHandler(handler));

        self.alloc(NodeKind::Statement, AnyNode::TryStmt(TryStmt::new(body, vec![handler_id])))
    }

    fn type_identifier(&mut self, name: &str) -> NodeId {
        let name = self.ast.intern(name);

        self.alloc(NodeKind::Identifier, AnyNode::BasicIdent(BasicIdent::new(name)))
    }

    #[must_use]
    pub(crate) fn variable(&mut self, name: &str) -> NodeId {
        let name = self.ast.intern(name);

        self.alloc(NodeKind::Expression, AnyNode::VariableExpr(VariableExpr::new(name)))
    }

    #[must_use]
    pub(crate) fn while_loop(&mut self, body: Vec<NodeId>) -> NodeId {
        let test = self.bool_literal(true);

        self.alloc(NodeKind::Statement, AnyNode::WhileStmt(WhileStmt::new(test, body)))
    }

    #[must_use]
    pub(crate) fn with_statement(
        &mut self,
        items: Vec<(NodeId, Option<NodeId>)>,
        body: Vec<NodeId>,
    ) -> NodeId {
        self.alloc(NodeKind::Statement, AnyNode::WithStmt(WithStmt::new(items, body)))
    }
}

impl Default for AstFixtureBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// A caller followed by a second module-level function.
pub(crate) struct FunctionPairFixture {
    pub(crate) builder: AstFixtureBuilder,
    other: NodeId,
}

impl FunctionPairFixture {
    pub(crate) fn finish(mut self, body: Vec<NodeId>) -> AnalyzerAstFixture {
        let caller = self.builder.function_decl("caller", &[], "int", body);

        self.builder.push_statement(caller);
        self.builder.push_statement(self.other);

        self.builder.finish()
    }
}

#[rstest::fixture]
pub(crate) fn function_pair() -> FunctionPairFixture {
    let mut builder = AstFixtureBuilder::new();
    let value = builder.int_literal(42);
    let result = builder.return_node(value);
    let other = builder.function_decl("other", &[], "int", vec![result]);

    FunctionPairFixture { builder, other }
}
