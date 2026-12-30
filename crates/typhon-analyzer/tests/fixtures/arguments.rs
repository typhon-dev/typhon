//! Direct AST inputs for function argument modes and the variadic boundary.

use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::{
    ArgumentExpr,
    CallExpr,
    DictExpr,
    LiteralExpr,
    LiteralValue,
    StarredExpr,
    TupleExpr,
    VariableExpr,
};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::PassStmt;
use typhon_source::types::Span;

#[derive(Clone, Copy, Debug)]
pub(crate) enum ArgumentExpansion {
    Dict(usize),
    Tuple(usize),
}

pub(crate) enum FirstParameter {
    PositionalOnly,
    PositionalOrKeyword,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TrailingParameter {
    Absent,
    KeywordOnly,
    Ordinary,
    Variadic,
    VariadicKeyword,
}

pub(crate) struct ArgumentCallFixture {
    ast: Ast,
    module: NodeId,
}

impl ArgumentCallFixture {
    pub(crate) fn check(&self) -> Result<(), Vec<SemanticError>> {
        let Self { ast, module } = self;
        let mut context = AnalysisContext::new();

        context
            .collect_symbols(ast, *module)
            .expect("argument-mode fixtures should have valid symbol definitions");
        context
            .resolve_names(ast, *module)
            .expect("argument-mode fixtures should have valid name references");

        context.check_types(ast, *module)
    }
}

#[rstest::fixture]
pub(crate) fn argument_call(
    #[default(TrailingParameter::Absent)] trailing: TrailingParameter,
    #[default(FirstParameter::PositionalOrKeyword)] first_mode: FirstParameter,
    #[default(1)] positional_count: usize,
    #[default(&[])] keyword_names: &[&str],
    #[default(None)] expansion: Option<ArgumentExpansion>,
) -> ArgumentCallFixture {
    let mut ast = Ast::new();
    let int_name = ast.intern("int");
    let int_type = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::BasicIdent(BasicIdent::new(int_name)),
        Span::default(),
    );
    let first_name = ast.intern("first");
    let mut first = ParameterIdent::new(first_name).with_type(int_type);

    if matches!(first_mode, FirstParameter::PositionalOnly) {
        first = first.as_positional_only();
    }

    let first_id =
        ast.alloc_node(NodeKind::Identifier, AnyNode::ParameterIdent(first), Span::default());
    let mut parameters = vec![first_id];

    if matches!(trailing, TrailingParameter::Ordinary | TrailingParameter::Variadic) {
        let args_name = ast.intern("args");
        let mut args = ParameterIdent::new(args_name).with_type(int_type);

        args.var_positional = matches!(trailing, TrailingParameter::Variadic);
        parameters.push(ast.alloc_node(
            NodeKind::Identifier,
            AnyNode::ParameterIdent(args),
            Span::default(),
        ));
    }

    let bool_name = ast.intern("bool");
    let bool_type = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::BasicIdent(BasicIdent::new(bool_name)),
        Span::default(),
    );
    let false_raw = ast.intern("False");
    let default_value = ast.alloc_node(
        NodeKind::Expression,
        AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Bool(false), false_raw)),
        Span::default(),
    );
    let flag_name = ast.intern("flag");
    let flag = ParameterIdent::new(flag_name)
        .as_keyword_only()
        .with_type(bool_type)
        .with_default(default_value);

    parameters.push(ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::ParameterIdent(flag),
        Span::default(),
    ));

    if matches!(trailing, TrailingParameter::KeywordOnly | TrailingParameter::VariadicKeyword) {
        let options_name = ast.intern("options");
        let mut options = ParameterIdent::new(options_name).with_type(int_type);

        options.var_keyword = matches!(trailing, TrailingParameter::VariadicKeyword);

        if !options.var_keyword {
            options = options.as_keyword_only();
        }

        parameters.push(ast.alloc_node(
            NodeKind::Identifier,
            AnyNode::ParameterIdent(options),
            Span::default(),
        ));
    }

    let pass =
        ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt::new()), Span::default());
    let none_name = ast.intern("None");
    let return_type = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::BasicIdent(BasicIdent::new(none_name)),
        Span::default(),
    );
    let function_name = ast.intern("collect");
    let function =
        FunctionDecl::new(function_name, parameters, vec![pass]).with_return_type(return_type);
    let function_id =
        ast.alloc_node(NodeKind::Declaration, AnyNode::FunctionDecl(function), Span::default());
    let function_expr = ast.alloc_node(
        NodeKind::Expression,
        AnyNode::VariableExpr(VariableExpr::new(function_name)),
        Span::default(),
    );
    let int_raw = ast.intern("1");
    let mut args = (0..positional_count)
        .map(|index| {
            ast.alloc_node(
                NodeKind::Expression,
                AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(1), int_raw)),
                Span::new(100 + index * 2, 101 + index * 2),
            )
        })
        .collect::<Vec<_>>();

    if let Some(expansion) = expansion {
        let (index, value) = match expansion {
            ArgumentExpansion::Dict(index) => (index, AnyNode::DictExpr(DictExpr::new(vec![]))),
            ArgumentExpansion::Tuple(index) => (index, AnyNode::TupleExpr(TupleExpr::new(vec![]))),
        };
        let value = ast.alloc_node(NodeKind::Expression, value, Span::default());
        let starred = ast.alloc_node(
            NodeKind::Expression,
            AnyNode::StarredExpr(StarredExpr::new(value)),
            Span::new(300, 305),
        );

        args.insert(index, starred);
    }

    let keywords = keyword_names
        .iter()
        .map(|&name| {
            let value = if name == "first" {
                ast.alloc_node(
                    NodeKind::Expression,
                    AnyNode::LiteralExpr(LiteralExpr::new(LiteralValue::Int(1), int_raw)),
                    Span::default(),
                )
            } else {
                default_value
            };
            let name = ast.intern(name);

            ast.alloc_node(
                NodeKind::Expression,
                AnyNode::ArgumentExpr(ArgumentExpr::new(name, value)),
                Span::new(200, 210),
            )
        })
        .collect();
    let call = ast.alloc_node(
        NodeKind::Expression,
        AnyNode::CallExpr(CallExpr::new(function_expr, args, keywords)),
        Span::default(),
    );
    let module_name = ast.intern("argument_modes");
    let module = ast.alloc_node(
        NodeKind::Module,
        AnyNode::Module(Module::new(module_name, vec![function_id, call])),
        Span::default(),
    );

    ast.set_root(module);

    ArgumentCallFixture { ast, module }
}
