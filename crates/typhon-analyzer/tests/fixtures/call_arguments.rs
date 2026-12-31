//! Direct ASTs for calls on a short-circuited path.

use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{
    ArgumentExpr,
    BinaryOpExpr,
    BinaryOpKind,
    CallExpr,
    LiteralExpr,
    LiteralValue,
    StarredExpr,
    VariableExpr,
};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::ReturnStmt;
use typhon_source::types::Span;

#[derive(Clone, Copy, Debug)]
pub(crate) enum ArgumentForm {
    Expanded,
    Keyword,
    Mapping,
    Positional,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum ArgumentValue {
    Integer,
    InvalidShift,
    String,
}

pub(crate) struct GuardedCallFixture {
    ast: Ast,
    module: NodeId,
}

impl GuardedCallFixture {
    pub(crate) fn check(&self) -> Result<(), Vec<SemanticError>> {
        let mut context = AnalysisContext::new();

        context.collect_symbols(&self.ast, self.module).expect("valid declarations");
        context.resolve_names(&self.ast, self.module).expect("valid references");

        context.check_types(&self.ast, self.module)
    }
}

#[rstest::fixture]
pub(crate) fn guarded_call(
    #[default(ArgumentForm::Positional)] form: ArgumentForm,
    #[default(ArgumentValue::Integer)] value: ArgumentValue,
) -> GuardedCallFixture {
    let mut ast = Ast::new();
    let span = Span::new(40, 49);
    let name = ast.intern("bad");
    let argument = ast.intern("a");
    let int = ast.intern("int");
    let boolean = ast.intern("bool");
    let true_raw = ast.intern("True");
    let false_raw = ast.intern("False");
    let one = ast.intern("1");
    let none = ast.intern("None");
    let text = ast.intern("abc");
    let mut expression = |node| ast.alloc_node(NodeKind::Expression, node, span);
    let int_type = expression(AnyNode::VariableExpr(VariableExpr::new(int)));
    let return_type = expression(AnyNode::VariableExpr(VariableExpr::new(boolean)));
    let result =
        expression(AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(true), true_raw)));
    let left =
        expression(AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(false), false_raw)));
    let callee = expression(AnyNode::VariableExpr(VariableExpr::new(name)));
    let value = match value {
        ArgumentValue::Integer => AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(1), one)),
        ArgumentValue::InvalidShift => {
            let number =
                expression(AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(1), one)));
            let count =
                expression(AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::None, none)));

            AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::LShift, number, count))
        }
        ArgumentValue::String => {
            AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::String(text), text))
        }
    };
    let value = expression(value);
    let (args, keywords) = match form {
        ArgumentForm::Expanded => {
            (vec![expression(AnyNode::StarredExpr(StarredExpr::new(value)))], vec![])
        }
        ArgumentForm::Keyword => {
            (vec![], vec![expression(AnyNode::ArgumentExpr(ArgumentExpr::new(argument, value)))])
        }
        ArgumentForm::Mapping => {
            (vec![], vec![expression(AnyNode::StarredExpr(StarredExpr::new(value)))])
        }
        ArgumentForm::Positional => (vec![value], vec![]),
    };
    let call = expression(AnyNode::CallExpr(CallExpr::new(callee, args, keywords)));
    let guard = expression(AnyNode::BinaryOpExpr(BinaryOpExpr::new(BinaryOpKind::And, left, call)));
    let parameter = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::ParameterIdent(ParameterIdent::new(argument).with_type(int_type)),
        Span::default(),
    );
    let stmt = ast.alloc_node(
        NodeKind::Statement,
        AnyNode::ReturnStmt(ReturnStmt::new(Some(result))),
        Span::default(),
    );
    let function =
        FunctionDecl::new(name, vec![parameter], vec![stmt]).with_return_type(return_type);
    let decl =
        ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), Span::default());
    let module_name = ast.intern("guarded");
    let module = ast.alloc_node(
        NodeKind::Module,
        AnyNode::Module(Module::new(module_name, vec![decl, guard])),
        Span::default(),
    );

    ast.set_root(module);

    GuardedCallFixture { ast, module }
}
