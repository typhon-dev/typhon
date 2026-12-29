//! Direct AST fixtures for analyzer integration tests.

use core::mem;

use typhon_ast::ast::AST;
use typhon_ast::declarations::{ClassDecl, FunctionDecl};
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    ComprehensionFor,
    LambdaExpr,
    ListComprehensionExpr,
    LiteralExpr,
    LiteralValue,
    VariableExpr,
};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::statements::{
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

#[derive(Debug)]
pub struct AnalyzerAST {
    pub ast: AST,
    pub module_id: NodeID,
}

#[derive(Debug)]
pub struct ASTFixtureBuilder {
    ast: AST,
    statements: Vec<NodeID>,
}

impl ASTFixtureBuilder {
    #[must_use]
    pub const fn new() -> Self {
        Self { ast: AST::new(), statements: Vec::new() }
    }

    #[must_use]
    pub fn finish(mut self) -> AnalyzerAST {
        let module_name = self.ast.intern("test");
        let statements = mem::take(&mut self.statements);
        let module = Module::new(module_name, statements);
        let module_id = self.alloc(NodeKind::Module, AnyNode::Module(module));

        self.ast.set_root(module_id);

        AnalyzerAST { ast: self.ast, module_id }
    }

    pub fn push_statement(&mut self, statement: NodeID) {
        self.statements.push(statement);
    }

    #[must_use]
    pub fn assignment_int(&mut self, name: &str, value: i64) -> NodeID {
        let target = self.variable(name);
        let value = self.int_literal(value);

        self.assignment(target, value)
    }

    #[must_use]
    pub fn assignment_node(&mut self, name: &str, value: NodeID) -> NodeID {
        let target = self.variable(name);

        self.assignment(target, value)
    }

    #[must_use]
    pub fn assignment_var(&mut self, name: &str, value_name: &str) -> NodeID {
        let value = self.variable(value_name);

        self.assignment_node(name, value)
    }

    #[must_use]
    pub fn binary_add(&mut self, left: NodeID, right: NodeID) -> NodeID {
        self.alloc(
            NodeKind::Expression,
            AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::Add, left, right)),
        )
    }

    #[must_use]
    pub fn bool_literal(&mut self, value: bool) -> NodeID {
        let raw = self.ast.intern(if value { "True" } else { "False" });
        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(value), raw)),
        )
    }

    #[must_use]
    pub fn break_statement(&mut self) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::BreakStmt(BreakStmt::new()))
    }

    #[must_use]
    pub fn class_decl(&mut self, name: &str, body: Vec<NodeID>) -> NodeID {
        let name = self.ast.intern(name);
        let class = ClassDecl::new(name, Vec::new(), body);

        self.alloc(NodeKind::Declaration, AnyNode::ClassDecl(class))
    }

    #[must_use]
    pub fn continue_statement(&mut self) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::ContinueStmt(ContinueStmt::new()))
    }

    #[must_use]
    pub fn for_loop(&mut self, target_name: &str, iter_name: &str, body: Vec<NodeID>) -> NodeID {
        let target = self.variable(target_name);
        let iter = self.variable(iter_name);

        self.alloc(NodeKind::Statement, AnyNode::ForStmt(ForStmt::new(target, iter, body)))
    }

    #[must_use]
    pub fn from_import(&mut self, module: &str, name: &str) -> NodeID {
        let module = self.ast.intern(module);
        let name = self.ast.intern(name);

        self.alloc(
            NodeKind::Statement,
            AnyNode::FromImportStmt(FromImportStmt::new(vec![module], vec![(name, None)], 0)),
        )
    }

    #[must_use]
    pub fn function_decl(
        &mut self,
        name: &str,
        parameter_names: &[&str],
        return_type: &str,
        body: Vec<NodeID>,
    ) -> NodeID {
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
    pub fn if_else(&mut self, body: Vec<NodeID>, else_body: Vec<NodeID>) -> NodeID {
        let condition = self.bool_literal(true);
        let statement = IfStmt::new(condition, body, Vec::new(), Some(else_body));

        self.alloc(NodeKind::Statement, AnyNode::IfStmt(statement))
    }

    #[must_use]
    pub fn import(&mut self, module: &str) -> NodeID {
        let module = self.ast.intern(module);

        self.alloc(NodeKind::Statement, AnyNode::ImportStmt(ImportStmt::new(vec![module], None)))
    }

    #[must_use]
    pub fn int_literal(&mut self, value: i64) -> NodeID {
        let raw = self.ast.intern(value.to_string());
        self.alloc(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(value), raw)),
        )
    }

    #[must_use]
    pub fn lambda(&mut self, parameter_names: &[&str], body: NodeID) -> NodeID {
        let parameters = parameter_names
            .iter()
            .map(|parameter_name| self.parameter(parameter_name, "int"))
            .collect();
        let lambda = LambdaExpr::new(parameters, body);

        self.alloc(NodeKind::Expression, AnyNode::LambdaExpr(lambda))
    }

    #[must_use]
    pub fn list_comprehension(
        &mut self,
        element_name: &str,
        target_name: &str,
        iter_name: &str,
    ) -> NodeID {
        let element = self.variable(element_name);
        let target = self.variable(target_name);
        let iter = self.variable(iter_name);
        let generator = ComprehensionFor::new(target, iter, Vec::new());
        let comprehension = ListComprehensionExpr::new(element, vec![generator]);

        self.alloc(NodeKind::Expression, AnyNode::ListComprehensionExpr(comprehension))
    }

    #[must_use]
    pub fn pass_statement(&mut self) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::PassStmt(PassStmt::new()))
    }

    #[must_use]
    pub fn return_node(&mut self, value: NodeID) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::ReturnStmt(ReturnStmt::new(Some(value))))
    }

    #[must_use]
    pub fn return_var(&mut self, name: &str) -> NodeID {
        let value = self.variable(name);

        self.return_node(value)
    }

    #[must_use]
    pub fn try_except(
        &mut self,
        exception_type: NodeID,
        alias: NodeID,
        body: Vec<NodeID>,
        handler_body: Vec<NodeID>,
    ) -> NodeID {
        let handler =
            ExceptHandler::new(handler_body).with_exception_type(exception_type).with_name(alias);
        let handler_id = self.alloc(NodeKind::Statement, AnyNode::ExceptHandler(handler));

        self.alloc(NodeKind::Statement, AnyNode::TryStmt(TryStmt::new(body, vec![handler_id])))
    }

    #[must_use]
    pub fn variable(&mut self, name: &str) -> NodeID {
        let name = self.ast.intern(name);

        self.alloc(NodeKind::Expression, AnyNode::VariableExpr(VariableExpr::new(name)))
    }

    #[must_use]
    pub fn while_loop(&mut self, body: Vec<NodeID>) -> NodeID {
        let test = self.bool_literal(true);

        self.alloc(NodeKind::Statement, AnyNode::WhileStmt(WhileStmt::new(test, body)))
    }

    #[must_use]
    pub fn with_statement(
        &mut self,
        items: Vec<(NodeID, Option<NodeID>)>,
        body: Vec<NodeID>,
    ) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::WithStmt(WithStmt::new(items, body)))
    }

    fn alloc(&mut self, kind: NodeKind, node: AnyNode) -> NodeID {
        self.ast.alloc_node(kind, node, Span::default())
    }

    fn assignment(&mut self, target: NodeID, value: NodeID) -> NodeID {
        self.alloc(NodeKind::Statement, AnyNode::AssignmentStmt(AssignmentStmt::new(target, value)))
    }

    fn parameter(&mut self, name: &str, type_name: &str) -> NodeID {
        let name = self.ast.intern(name);
        let type_annotation = self.type_identifier(type_name);
        let parameter = ParameterIdent::new(name).with_type(type_annotation);

        self.alloc(NodeKind::Identifier, AnyNode::ParameterIdent(parameter))
    }

    fn type_identifier(&mut self, name: &str) -> NodeID {
        let name = self.ast.intern(name);

        self.alloc(NodeKind::Identifier, AnyNode::BasicIdent(BasicIdent::new(name)))
    }
}

impl Default for ASTFixtureBuilder {
    fn default() -> Self {
        Self::new()
    }
}
