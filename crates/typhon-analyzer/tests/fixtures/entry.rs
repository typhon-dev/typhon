//! Standalone entry declarations constructed without invoking the parser.

use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{CallExpr, LiteralExpr, LiteralValue, VariableExpr, YieldExpr};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{PassStmt, ReturnStmt, WhileStmt};
use typhon_source::types::Span;

pub(crate) const DECLARATION: Span = Span::new(5, 40);
pub(crate) const MODULE: Span = Span::new(0, 50);
pub(crate) const STATEMENT: Span = Span::new(41, 45);

#[derive(Clone, Copy, Debug)]
pub(crate) enum Form {
    Async,
    Boolean,
    Call,
    DecoratedHelper,
    DefaultHelper,
    Duplicate,
    Generator,
    Missing,
    NoneResult,
    Parameter,
    Trailing,
    Unannotated,
    Valid,
    While,
}

pub(crate) struct EntryFixture {
    pub(crate) ast: Ast,
    pub(crate) declaration: NodeId,
    pub(crate) module: NodeId,
}

#[rstest::fixture]
pub(crate) fn entry(#[default(Form::Valid)] form: Form) -> EntryFixture {
    let mut ast = Ast::new();
    let name = ast.intern(
        if matches!(form, Form::Missing | Form::DecoratedHelper | Form::DefaultHelper) {
            "helper"
        } else {
            "main"
        },
    );
    let (type_name, literal, spelling) = if matches!(form, Form::Boolean) {
        ("bool", LiteralValue::Bool(true), "True")
    } else if matches!(form, Form::NoneResult) {
        ("None", LiteralValue::None, "None")
    } else {
        ("int", LiteralValue::Int(42), "42")
    };
    let type_symbol = ast.intern(type_name);
    let annotation = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::BasicIdent(BasicIdent::new(type_symbol)),
        DECLARATION,
    );
    let raw = ast.intern(spelling);
    let value = ast.alloc_node(
        NodeKind::Expression,
        AnyNode::LiteralExpr(LiteralExpr::new(literal, raw)),
        DECLARATION,
    );
    let result = ast.alloc_node(
        NodeKind::Statement,
        AnyNode::ReturnStmt(ReturnStmt::new(Some(value))),
        DECLARATION,
    );
    let mut function = FunctionDecl::new(name, vec![], vec![result]).with_return_type(annotation);

    match form {
        Form::Async => function.is_async = true,
        Form::DecoratedHelper => function.decorators.push(value),
        Form::DefaultHelper | Form::Parameter => {
            let mut parameter = ParameterIdent::new(ast.intern("arg")).with_type(annotation);

            parameter.default_value = matches!(form, Form::DefaultHelper).then_some(value);
            function.parameters.push(ast.alloc_node(
                NodeKind::Identifier,
                AnyNode::ParameterIdent(parameter),
                DECLARATION,
            ));
        }
        Form::Generator => function.body.insert(
            0,
            ast.alloc_node(
                NodeKind::Expression,
                AnyNode::YieldExpr(YieldExpr::new(None)),
                DECLARATION,
            ),
        ),
        Form::Unannotated => function.return_type = None,
        Form::While => {
            let body =
                ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt::new()), STATEMENT);
            let statement = WhileStmt::new(value, vec![body]);

            function.body.insert(
                0,
                ast.alloc_node(NodeKind::Statement, AnyNode::WhileStmt(statement), STATEMENT),
            );
        }
        _ => {}
    }

    let declaration =
        ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), DECLARATION);
    let mut statements = vec![declaration];

    if matches!(form, Form::Call) {
        let callee = ast.alloc_node(
            NodeKind::Expression,
            AnyNode::VariableExpr(VariableExpr::new(name)),
            STATEMENT,
        );

        statements.push(ast.alloc_node(
            NodeKind::Expression,
            AnyNode::CallExpr(CallExpr::new(callee, vec![], vec![])),
            STATEMENT,
        ));
    }

    if matches!(form, Form::Duplicate) {
        let duplicate = FunctionDecl::new(name, vec![], vec![]).with_return_type(annotation);

        statements.push(ast.alloc_node(
            NodeKind::Declaration,
            AnyNode::FunctionDecl(duplicate),
            STATEMENT,
        ));
    }

    if matches!(form, Form::Trailing) {
        statements.push(ast.alloc_node(
            NodeKind::Statement,
            AnyNode::PassStmt(PassStmt::new()),
            STATEMENT,
        ));
    }

    let module_name = ast.intern("example");
    let module = ast.alloc_node(
        NodeKind::Module,
        AnyNode::Module(Module::new(module_name, statements)),
        MODULE,
    );

    EntryFixture { ast, declaration, module }
}
