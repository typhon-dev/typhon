//! Direct AST regressions for function argument modes and the variadic boundary.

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
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_ast::statements::PassStmt;
use typhon_macros::unused_deps;
use typhon_source::types::Span;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];
#[derive(Clone, Copy, Debug)]
enum ArgumentExpansion {
    Dict(usize),
    Tuple(usize),
}

#[derive(Clone, Copy, Debug)]
enum TrailingParameter {
    Absent,
    KeywordOnly,
    Ordinary,
    Variadic,
    VariadicKeyword,
}

fn check_argument_mode_call(
    trailing: TrailingParameter,
    first_positional_only: bool,
    positional_count: usize,
    keyword_names: &[&str],
    expansion: Option<ArgumentExpansion>,
) -> Result<(), Vec<SemanticError>> {
    let mut ast = Ast::new();
    let int_name = ast.intern("int");
    let int_type = ast.alloc_node(
        NodeKind::Identifier,
        AnyNode::BasicIdent(BasicIdent::new(int_name)),
        Span::default(),
    );
    let first_name = ast.intern("first");
    let mut first = ParameterIdent::new(first_name).with_type(int_type);

    if first_positional_only {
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

    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&ast, module)
        .expect("argument-mode fixtures should have valid symbol definitions");
    context
        .resolve_names(&ast, module)
        .expect("argument-mode fixtures should have valid name references");

    context.check_types(&ast, module)
}

#[test]
fn accepts_positional_only_name_as_independent_variadic_keyword() {
    let result =
        check_argument_mode_call(TrailingParameter::VariadicKeyword, true, 1, &["first"], None);

    assert!(result.is_ok(), "the keyword should be captured by **options: {result:?}");
}

#[test]
fn rejects_positional_only_keyword_without_variadic_keyword_capture() {
    let errors =
        check_argument_mode_call(TrailingParameter::KeywordOnly, true, 1, &["first"], None)
            .expect_err("an ordinary keyword-only parameter is not a keyword capture");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("positional-only") && *span == Span::new(200, 210)));
}

#[rstest::rstest]
#[case::empty_tuple_after_fixed(1, ArgumentExpansion::Tuple(1))]
#[case::empty_dictionary_after_fixed(1, ArgumentExpansion::Dict(1))]
#[case::tuple_before_fixed(1, ArgumentExpansion::Tuple(0))]
#[case::dictionary_before_fixed(1, ArgumentExpansion::Dict(0))]
fn accepts_expansion_without_assuming_one_positional_value(
    #[case] positional_count: usize,
    #[case] expansion: ArgumentExpansion,
) {
    let result = check_argument_mode_call(
        TrailingParameter::Absent,
        false,
        positional_count,
        &[],
        Some(expansion),
    );

    assert!(result.is_ok(), "expansions are not single positional values: {result:?}");
}

#[rstest::rstest]
#[case::zero_extra_uses_keyword_default(1, &[])]
#[case::one_extra_uses_keyword_default(2, &[])]
#[case::two_extra_uses_keyword_default(3, &[])]
#[case::four_extra_uses_keyword_default(5, &[])]
#[case::zero_extra_with_explicit_keyword(1, &["flag"])]
#[case::two_extra_with_explicit_keyword(3, &["flag"])]
fn accepts_varargs_before_defaulted_keyword_only(
    #[case] positional_count: usize,
    #[case] keyword_names: &[&str],
) {
    let result = check_argument_mode_call(
        TrailingParameter::Variadic,
        false,
        positional_count,
        keyword_names,
        None,
    );

    assert!(result.is_ok(), "varargs should absorb extra positional arguments: {result:?}");
}

#[rstest::rstest]
#[case::tuple_after_invalid_prefix(ArgumentExpansion::Tuple(2))]
#[case::dictionary_after_invalid_prefix(ArgumentExpansion::Dict(2))]
fn rejects_known_keyword_only_violation_before_expansion(#[case] expansion: ArgumentExpansion) {
    let errors =
        check_argument_mode_call(TrailingParameter::Absent, false, 2, &[], Some(expansion))
            .expect_err("an expansion must not bypass a preceding fixed-argument violation");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("keyword-only") && *span == Span::new(102, 103)));
}

#[rstest::rstest]
#[case::bare_star(TrailingParameter::Absent, 2, Span::new(102, 103))]
#[case::ordinary_args_before_bare_star(TrailingParameter::Ordinary, 3, Span::new(104, 105))]
fn rejects_positional_argument_for_keyword_only(
    #[case] trailing: TrailingParameter,
    #[case] positional_count: usize,
    #[case] expected_span: Span,
) {
    let errors = check_argument_mode_call(trailing, false, positional_count, &[], None)
        .expect_err("a bare star should not absorb positional arguments");

    assert!(
        matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
            if message.contains("'flag'") && message.contains("keyword-only")
                && *span == expected_span),
        "expected a keyword-only error at the offending positional argument: {errors:?}"
    );
}

#[rstest::rstest]
#[case::tuple_before_keyword(ArgumentExpansion::Tuple(1))]
#[case::dictionary_before_keyword(ArgumentExpansion::Dict(1))]
fn rejects_positional_only_keyword_even_with_expansion(#[case] expansion: ArgumentExpansion) {
    let errors =
        check_argument_mode_call(TrailingParameter::Absent, true, 1, &["first"], Some(expansion))
            .expect_err("deferred positional cardinality must not bypass keyword-mode checks");

    assert!(matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
        if message.contains("positional-only") && *span == Span::new(200, 210)));
}

#[rstest::rstest]
#[case::no_positional_arguments(0)]
#[case::zero_extra_positional_arguments(1)]
#[case::one_extra_positional_argument(2)]
#[case::two_extra_positional_arguments(3)]
#[case::four_extra_positional_arguments(5)]
fn rejects_positional_only_keyword_even_with_varargs(#[case] positional_count: usize) {
    let errors = check_argument_mode_call(
        TrailingParameter::Variadic,
        true,
        positional_count,
        &["first"],
        None,
    )
    .expect_err("varargs must not bypass positional-only keyword checks");

    assert!(
        matches!(errors.as_slice(), [SemanticError::ArgumentError { message, span }]
            if message.contains("'first'") && message.contains("positional-only")
                && *span == Span::new(200, 210)),
        "expected a positional-only error at the keyword argument: {errors:?}"
    );
}
