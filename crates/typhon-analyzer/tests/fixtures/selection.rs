//! Direct ASTs for operand selection inside a typed function.

use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::Type;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    GroupingExpr,
    LiteralExpr,
    LiteralValue,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{IfStmt, ReturnStmt, WhileStmt};
use typhon_source::types::Span;

pub(crate) struct SelectionFixture {
    pub(crate) ast: Ast,
    body: Vec<NodeId>,
    context: AnalysisContext,
    declarations: Vec<NodeId>,
    pub(crate) parameter: NodeId,
    pub(crate) parameter_type: NodeId,
}

impl SelectionFixture {
    pub(crate) fn add_conditions(&mut self, first: NodeId, second: NodeId, third: NodeId) {
        let branch = IfStmt::new(first, vec![], vec![(second, vec![])], None);
        let repeat = WhileStmt::new(third, vec![]);

        self.body.push(self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::IfStmt(branch),
            Span::default(),
        ));
        self.body.push(self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::WhileStmt(repeat),
            Span::default(),
        ));
    }

    pub(crate) fn binary(&mut self, op: BinaryOpKind, left: NodeId, right: NodeId) -> NodeId {
        self.ast.alloc_node(
            NodeKind::Expression,
            AnyNode::BinaryOpExpr(BinaryOpExpr::new(op, left, right)),
            Span::default(),
        )
    }

    pub(crate) fn check(
        &mut self,
        value: NodeId,
        annotation: NodeId,
    ) -> Result<(), Vec<SemanticError>> {
        let stmt = self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::ReturnStmt(ReturnStmt::new(Some(value))),
            Span::default(),
        );

        self.body.push(stmt);

        let name = self.ast.intern("choose");
        let function = FunctionDecl::new(name, vec![self.parameter], self.body.clone())
            .with_return_type(annotation);
        let decl = self.ast.alloc_node(
            NodeKind::Declaration,
            AnyNode::FunctionDecl(function),
            Span::default(),
        );

        self.declarations.push(decl);

        let module_name = self.ast.intern("selection");
        let module = self.ast.alloc_node(
            NodeKind::Module,
            AnyNode::Module(Module::new(module_name, self.declarations.clone())),
            Span::default(),
        );

        self.ast.set_root(module);
        self.context.collect_symbols(&self.ast, module).expect("valid declarations");
        self.context.resolve_names(&self.ast, module).expect("valid references");

        self.context.check_types(&self.ast, module)
    }

    pub(crate) fn group(&mut self, value: NodeId) -> NodeId {
        self.ast.alloc_node(
            NodeKind::Expression,
            AnyNode::GroupingExpr(GroupingExpr::new(value)),
            Span::default(),
        )
    }

    pub(crate) fn literal(&mut self, value: LiteralValue) -> NodeId {
        let raw = self.ast.intern(format!("{value:?}"));

        self.ast.alloc_node(
            NodeKind::Expression,
            AnyNode::LiteralExpr(LiteralExpr::new(value, raw)),
            Span::default(),
        )
    }

    pub(crate) fn node_type(&self, id: NodeId) -> Option<&Type> {
        let env = &self.context.type_env;

        env.get_type(env.get_node_type(id)?)
    }

    pub(crate) fn probe_call(&mut self) -> NodeId {
        let name = self.ast.intern("probe");
        let annotation = self.variable("int");
        let value = self.literal(LiteralValue::Int(42));
        let stmt = self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::ReturnStmt(ReturnStmt::new(Some(value))),
            Span::default(),
        );
        let probe = FunctionDecl::new(name, vec![], vec![stmt]).with_return_type(annotation);
        let callee = self.variable("probe");

        self.declarations.push(self.ast.alloc_node(
            NodeKind::Declaration,
            AnyNode::FunctionDecl(probe),
            Span::default(),
        ));

        self.ast.alloc_node(
            NodeKind::Expression,
            AnyNode::CallExpr(CallExpr::new(callee, vec![], vec![])),
            Span::default(),
        )
    }

    pub(crate) fn variable(&mut self, name: &str) -> NodeId {
        let symbol = self.ast.intern(name);

        self.ast.alloc_node(
            NodeKind::Expression,
            AnyNode::VariableExpr(VariableExpr::new(symbol)),
            Span::default(),
        )
    }
}

#[rstest::fixture]
pub(crate) fn selection(#[default("bool")] annotation: &str) -> SelectionFixture {
    let mut ast = Ast::new();
    let name = ast.intern("flag");
    let ty = ast.intern(annotation);
    let parameter_type = ast.alloc_node(
        NodeKind::Expression,
        AnyNode::VariableExpr(VariableExpr::new(ty)),
        Span::default(),
    );
    let parameter = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::ParameterIdent(ParameterIdent::new(name).with_type(parameter_type)),
        Span::default(),
    );

    SelectionFixture {
        ast,
        body: vec![],
        declarations: vec![],
        context: AnalysisContext::new(),
        parameter,
        parameter_type,
    }
}
