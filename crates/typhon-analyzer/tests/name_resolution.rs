//! Tests for name resolution and closure analysis.

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;
#[expect(dead_code, reason = "Shared AST scenarios are used selectively by each test target.")]
#[path = "fixtures/scenarios.rs"]
pub mod scenarios;

use fixtures::AnalyzerAstFixture;
use scenarios::{AstScenario, analyzer_ast};
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::single_undefined_variable_reports_error(AstScenario::UndefinedVariable, 1)]
#[case::two_undefined_variables_report_errors(AstScenario::MultipleUndefinedVariables, 2)]
fn reports_undefined_names(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] minimum_error_count: usize,
) {
    let _ = scenario;
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&input.ast, input.module_id)
        .expect("symbol collection should succeed before name resolution");

    let errors = context
        .resolve_names(&input.ast, input.module_id)
        .expect_err("undefined names should fail name resolution");

    assert!(
        errors.iter().all(|error| matches!(error, SemanticError::UndefinedName { .. })),
        "all reported errors should be undefined-name errors"
    );
    assert!(
        errors.len() >= minimum_error_count,
        "expected at least {minimum_error_count} undefined-name errors"
    );
}

#[rstest::rstest]
#[case::assignment_reuses_existing_variable(AstScenario::AssignmentToVariable)]
#[case::function_parameter_reference_resolves(AstScenario::FunctionParameterReference)]
#[case::function_reference_resolves(AstScenario::FunctionReference)]
#[case::lambda_parameter_reference_resolves(AstScenario::LambdaParameterReference)]
#[case::scope_shadowing_resolves_inner_binding(AstScenario::ScopeShadowing)]
#[case::simple_variable_reference_resolves(AstScenario::SimpleVariableReference)]
fn resolves_defined_names(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&input.ast, input.module_id)
        .expect("symbol collection should succeed before name resolution");

    let result = context.resolve_names(&input.ast, input.module_id);

    assert!(result.is_ok(), "name resolution should succeed");
}

#[rstest::rstest]
#[case::nested_function_resolution_preserves_scope_table(AstScenario::NestedFunctionReference, 3)]
fn resolves_nested_function_scope_graph(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] minimum_scope_count: usize,
) {
    let _ = scenario;
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&input.ast, input.module_id)
        .expect("symbol collection should succeed before name resolution");
    context.resolve_names(&input.ast, input.module_id).expect("name resolution should succeed");

    let scope_count = context.symbol_table().scopes().count();

    assert!(
        scope_count >= minimum_scope_count,
        "nested functions should preserve their collected scopes"
    );
}
