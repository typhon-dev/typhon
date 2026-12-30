//! Tests for name resolution and closure analysis.

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;

use fixtures::{AnalyzerAstFixture, AstFixtureBuilder};
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

type AstFactory = fn() -> AnalyzerAstFixture;

fn build_assignment_to_variable_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let first = builder.assignment_int("value", 1);
    let second = builder.assignment_int("value", 2);

    builder.push_statement(first);
    builder.push_statement(second);

    builder.finish()
}

fn build_function_parameter_reference_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let left = builder.variable("left");
    let right = builder.variable("right");
    let sum = builder.binary_add(left, right);
    let body = vec![builder.return_node(sum)];
    let function = builder.function_decl("add", &["left", "right"], "int", body);

    builder.push_statement(function);

    builder.finish()
}

fn build_function_reference_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let body = vec![builder.pass_statement()];
    let function = builder.function_decl("compute", &[], "None", body);
    let assignment = builder.assignment_var("alias", "compute");

    builder.push_statement(function);
    builder.push_statement(assignment);

    builder.finish()
}

fn build_lambda_parameter_reference_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let body = builder.variable("value");
    let lambda = builder.lambda(&["value"], body);
    let assignment = builder.assignment_node("identity", lambda);

    builder.push_statement(assignment);

    builder.finish()
}

fn build_multiple_undefined_variables_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let left = builder.variable("missing_left");
    let right = builder.variable("missing_right");
    let sum = builder.binary_add(left, right);
    let assignment = builder.assignment_node("result", sum);

    builder.push_statement(assignment);

    builder.finish()
}

fn build_nested_function_reference_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let inner_body = vec![builder.return_var("value")];
    let inner = builder.function_decl("inner", &[], "int", inner_body);
    let outer_body = vec![builder.assignment_int("value", 1), inner, builder.return_var("inner")];
    let outer = builder.function_decl("outer", &[], "object", outer_body);

    builder.push_statement(outer);

    builder.finish()
}

fn build_scope_shadowing_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let outer_assignment = builder.assignment_int("value", 1);
    let body = vec![builder.assignment_int("value", 2), builder.return_var("value")];
    let function = builder.function_decl("read", &[], "int", body);

    builder.push_statement(outer_assignment);
    builder.push_statement(function);

    builder.finish()
}

fn build_simple_variable_reference_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let first = builder.assignment_int("source", 42);
    let second = builder.assignment_var("target", "source");

    builder.push_statement(first);
    builder.push_statement(second);

    builder.finish()
}

fn build_undefined_variable_ast() -> AnalyzerAstFixture {
    let mut builder = AstFixtureBuilder::new();
    let assignment = builder.assignment_var("target", "missing");

    builder.push_statement(assignment);

    builder.finish()
}

#[rstest::rstest]
#[case::single_undefined_variable_reports_error(build_undefined_variable_ast, 1)]
#[case::two_undefined_variables_report_errors(build_multiple_undefined_variables_ast, 2)]
fn reports_undefined_names(#[case] build_ast: AstFactory, #[case] minimum_error_count: usize) {
    let fixture = build_ast();
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&fixture.ast, fixture.module_id)
        .expect("symbol collection should succeed before name resolution");

    let errors = context
        .resolve_names(&fixture.ast, fixture.module_id)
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
#[case::assignment_reuses_existing_variable(build_assignment_to_variable_ast)]
#[case::function_parameter_reference_resolves(build_function_parameter_reference_ast)]
#[case::function_reference_resolves(build_function_reference_ast)]
#[case::lambda_parameter_reference_resolves(build_lambda_parameter_reference_ast)]
#[case::scope_shadowing_resolves_inner_binding(build_scope_shadowing_ast)]
#[case::simple_variable_reference_resolves(build_simple_variable_reference_ast)]
fn resolves_defined_names(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&fixture.ast, fixture.module_id)
        .expect("symbol collection should succeed before name resolution");

    let result = context.resolve_names(&fixture.ast, fixture.module_id);

    assert!(result.is_ok(), "name resolution should succeed");
}

#[rstest::rstest]
#[case::nested_function_resolution_preserves_scope_table(build_nested_function_reference_ast, 3)]
fn resolves_nested_function_scope_graph(
    #[case] build_ast: AstFactory,
    #[case] minimum_scope_count: usize,
) {
    let fixture = build_ast();
    let mut context = AnalysisContext::new();

    context
        .collect_symbols(&fixture.ast, fixture.module_id)
        .expect("symbol collection should succeed before name resolution");
    context.resolve_names(&fixture.ast, fixture.module_id).expect("name resolution should succeed");

    let scope_count = context.symbol_table().scopes().count();

    assert!(
        scope_count >= minimum_scope_count,
        "nested functions should preserve their collected scopes"
    );
}
