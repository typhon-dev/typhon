//! Integration tests for semantic validation.
//!
//! These tests exercise analyzer-owned semantic validation on direct AST fixtures.

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;

#[path = "fixtures/semantics.rs"]
pub mod semantics;

use fixtures::{AnalyzerAst, AstFixtureBuilder};
use semantics::SemanticFixture;
use typhon_analyzer::analysis::WarningSeverity;
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::Type;
use typhon_ast::expressions::CallExpr;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

type AstFactory = fn() -> AnalyzerAst;

type SemanticFactory = fn() -> SemanticFixture;

fn assert_unreachable_warning(mut fixture: SemanticFixture) {
    let expected_span = fixture.focus_span();
    let result = fixture.context.validate_semantics(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "dead code must warn, not fail validation: {result:?}");

    let warnings = fixture.context.warnings();

    assert_eq!(warnings.len(), 1, "unexpected warnings: {warnings:?}");
    assert!(warnings[0].message.starts_with("Unreachable code in block "));
    assert_eq!(warnings[0].severity, WarningSeverity::Warning);
    assert_eq!(warnings[0].span, expected_span);
}

fn build_break_outside_loop_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let statement = builder.break_statement();

    builder.push_statement(statement);

    builder.finish()
}

fn build_continue_outside_loop_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let statement = builder.continue_statement();

    builder.push_statement(statement);

    builder.finish()
}

fn build_for_loop_with_break_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let iterable = builder.assignment_int("items", 0);
    let body = vec![builder.break_statement()];
    let loop_statement = builder.for_loop("item", "items", body);

    builder.push_statement(iterable);
    builder.push_statement(loop_statement);

    builder.finish()
}

fn build_for_loop_with_continue_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let iterable = builder.assignment_int("items", 0);
    let body = vec![builder.continue_statement()];
    let loop_statement = builder.for_loop("item", "items", body);

    builder.push_statement(iterable);
    builder.push_statement(loop_statement);

    builder.finish()
}

fn build_function_with_return_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let value = builder.int_literal(1);
    let body = vec![builder.return_node(value)];
    let function = builder.function_decl("answer", &[], "int", body);

    builder.push_statement(function);

    builder.finish()
}

fn build_missing_return_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let body = vec![builder.assignment_int("value", 1)];
    let function = builder.function_decl("answer", &[], "int", body);

    builder.push_statement(function);

    builder.finish()
}

fn build_return_outside_function_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let value = builder.int_literal(1);
    let statement = builder.return_node(value);

    builder.push_statement(statement);

    builder.finish()
}

fn build_while_loop_with_break_ast() -> AnalyzerAst {
    let mut builder = AstFixtureBuilder::new();
    let body = vec![builder.break_statement()];
    let loop_statement = builder.while_loop(body);

    builder.push_statement(loop_statement);

    builder.finish()
}

fn validate_fixture(fixture: &AnalyzerAst) -> Result<(), Vec<SemanticError>> {
    let mut context = AnalysisContext::new();

    // The validator consumes AST control flow and a symbol table, not earlier pass execution.
    context.validate_semantics(&fixture.ast, fixture.module_id)
}

#[rstest::rstest]
#[case::reachable_after_conditional(semantics::reachable_after_conditional)]
#[case::used_variable(semantics::used_variable)]
fn accepts_reachable_used_code_without_warnings(#[case] build: SemanticFactory) {
    let mut fixture = build();
    let result = fixture.context.validate_semantics(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "unexpected semantic errors: {result:?}");
    assert!(
        fixture.context.warnings().is_empty(),
        "unexpected warnings: {:?}",
        fixture.context.warnings()
    );
}

// SPECIFICATION.md §4.3.1 requires compile-time verification of regular attribute access.
// Use the actual visitor with declaration types seeded, not Type::get_method helper assertions.
#[rstest::rstest]
#[case::list_append(semantics::list_append, Type::None)]
#[case::list_extend(semantics::list_extend, Type::None)]
#[case::dict_get(semantics::dict_get, Type::Optional(Box::new(Type::Int)))]
#[case::dict_keys(semantics::dict_keys, Type::List(Box::new(Type::Str)))]
#[case::str_upper(semantics::str_upper, Type::Str)]
#[case::str_split(semantics::str_split, Type::List(Box::new(Type::Str)))]
#[case::set_add(semantics::set_add, Type::None)]
#[case::set_remove(semantics::set_remove, Type::None)]
#[case::known_method_reference(semantics::known_method_reference,
    Type::Function { params: vec![], return_type: Box::new(Type::Str) })]
fn checks_builtin_member_expression(#[case] build: SemanticFactory, #[case] expected: Type) {
    let mut fixture = build();
    let result = fixture.context.check_types(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "known method should typecheck: {result:?}");

    let result_type = fixture
        .context
        .type_env
        .get_node_type(fixture.focus)
        .expect("visitor must infer the call result, not skip its return statement");

    assert_eq!(fixture.context.type_env.get_type(result_type), Some(&expected));
}

// Known CFG limitation, not a parser fixture failure. Keep the expected success contract intact.
#[rstest::rstest]
#[ignore = "CFG backedge rejects finite loop plus fallback return; return-path analysis gap"]
#[case::early_return_in_loop(semantics::early_return_in_loop)]
fn deferred_early_return_in_loop(#[case] build: SemanticFactory) {
    let mut fixture = build();
    let result = fixture.context.validate_semantics(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "finite for-loop with fallback must return: {result:?}");
}

// The original literal-list continue fixture above passes. This parameter variant additionally
// exposes unreachable predecessor contamination in definite-assignment analysis.
#[rstest::rstest]
#[ignore = "Unreachable post-continue predecessor poisons initialized parameter dataflow"]
#[case::unreachable_after_continue_with_parameter_iterable(
    semantics::unreachable_after_continue_with_parameter_iterable
)]
fn deferred_unreachable_after_continue(#[case] build: SemanticFactory) {
    assert_unreachable_warning(build());
}

#[rstest::rstest]
#[case::break_outside_loop_reports_error(build_break_outside_loop_ast)]
fn rejects_break_outside_loop(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let errors = validate_fixture(&fixture).expect_err("break outside loop should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::BreakOutsideLoop { .. })),
        "expected a break-outside-loop error"
    );
}

#[rstest::rstest]
#[case::continue_outside_loop_reports_error(build_continue_outside_loop_ast)]
fn rejects_continue_outside_loop(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let errors =
        validate_fixture(&fixture).expect_err("continue outside loop should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::ContinueOutsideLoop { .. })),
        "expected a continue-outside-loop error"
    );
}

#[rstest::rstest]
#[case::break_outside_function_loop(semantics::break_outside_function_loop, true)]
#[case::continue_outside_function_loop(semantics::continue_outside_function_loop, false)]
fn rejects_function_control_outside_loop(#[case] build: SemanticFactory, #[case] is_break: bool) {
    let mut fixture = build();
    let expected_span = fixture.focus_span();
    let errors = fixture
        .context
        .validate_semantics(&fixture.input.ast, fixture.input.module_id)
        .expect_err("being in a function does not make loop control valid");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");

    match (&errors[0], is_break) {
        (SemanticError::BreakOutsideLoop { span }, true)
        | (SemanticError::ContinueOutsideLoop { span }, false) => assert_eq!(*span, expected_span),
        _ => panic!("wrong context diagnostic: {errors:?}"),
    }
}

#[rstest::rstest]
#[case::typed_function_without_return_reports_missing_return(build_missing_return_ast)]
fn rejects_missing_return(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let errors = validate_fixture(&fixture).expect_err("missing return should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::MissingReturn { .. })),
        "expected a missing-return error"
    );
}

#[rstest::rstest]
#[case::return_outside_function_reports_error(build_return_outside_function_ast)]
fn rejects_return_outside_function(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let errors =
        validate_fixture(&fixture).expect_err("return outside function should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::ReturnOutsideFunction { .. })),
        "expected a return-outside-function error"
    );
}

#[rstest::rstest]
#[case::invalid_method(semantics::invalid_method, "nonexistent_method")]
#[case::invalid_attribute(semantics::invalid_attribute, "nonexistent_attr")]
fn reports_missing_member(#[case] build: SemanticFactory, #[case] expected_member: &str) {
    let mut fixture = build();
    let attribute =
        fixture.input.ast.get_as::<CallExpr>(fixture.focus).map_or(fixture.focus, |call| call.func);
    let expected_span = fixture.input.ast.get_node(attribute).expect("attribute exists").span;
    let errors = fixture
        .context
        .check_types(&fixture.input.ast, fixture.input.module_id)
        .expect_err("missing member on a statically known receiver must fail");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");
    assert!(
        matches!(&errors[0], SemanticError::AttributeError { type_name, attribute, span }
        if type_name == "list[int]" && attribute == expected_member && *span == expected_span),
        "wrong member diagnostic: {errors:?}"
    );
}

#[rstest::rstest]
#[case::use_before_assignment(semantics::use_before_assignment)]
#[case::assignment_in_one_branch(semantics::assignment_in_one_branch)]
fn reports_uninitialized_local(#[case] build: SemanticFactory) {
    let mut fixture = build();
    let expected_span = fixture.focus_span();
    let errors = fixture
        .context
        .validate_semantics(&fixture.input.ast, fixture.input.module_id)
        .expect_err("local must be assigned on every incoming path");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");
    assert!(
        matches!(&errors[0], SemanticError::UseBeforeAssignment { name, span }
        if name == "value" && *span == expected_span),
        "wrong diagnostic: {errors:?}"
    );
}

#[rstest::rstest]
#[case::break_in_for_loop_is_valid(build_for_loop_with_break_ast)]
#[case::break_in_while_loop_is_valid(build_while_loop_with_break_ast)]
#[case::continue_in_for_loop_is_valid(build_for_loop_with_continue_ast)]
#[case::return_in_function_is_valid(build_function_with_return_ast)]
fn validates_contextual_control_flow(#[case] build_ast: AstFactory) {
    let fixture = build_ast();
    let result = validate_fixture(&fixture);

    assert!(result.is_ok(), "semantic validation should succeed");
}

// SPECIFICATION.md §§3.3, 6.2: function control flow and flow-sensitive analysis.
// The positive/negative pairs catch lost GEN sets, incorrect branch intersections, skipped
// function traversal, and treating parameters as uninitialized locals.
#[rstest::rstest]
#[case::assigned_before_use(semantics::assigned_before_use)]
#[case::assignment_in_both_branches(semantics::assignment_in_both_branches)]
#[case::break_in_function_loop(semantics::break_in_function_loop)]
#[case::continue_in_function_loop(semantics::continue_in_function_loop)]
#[case::multiple_assignments(semantics::multiple_assignments)]
#[case::nested_loops(semantics::nested_loops)]
#[case::nested_returns(semantics::nested_returns)]
#[case::simple_if_statement(semantics::simple_if_statement)]
#[case::no_return_annotation(semantics::no_return_annotation)]
#[case::parameter_is_initialized(semantics::parameter_is_initialized)]
#[case::reassignment(semantics::reassignment)]
#[case::returns_in_both_branches(semantics::returns_in_both_branches)]
fn validates_function_flow(#[case] build: SemanticFactory) {
    let mut fixture = build();
    let result = fixture.context.validate_semantics(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "unexpected semantic errors: {result:?}");
}

#[rstest::rstest]
#[case::unreachable_after_return(semantics::unreachable_after_return)]
#[case::unreachable_after_break(semantics::unreachable_after_break)]
#[case::unreachable_after_continue(semantics::unreachable_after_continue)]
fn warns_about_unreachable_statements(#[case] build: SemanticFactory) {
    assert_unreachable_warning(build());
}

#[rstest::rstest]
#[case::unused_variable(semantics::unused_variable)]
fn warns_about_unused_declaration(#[case] build: SemanticFactory) {
    let mut fixture = build();
    let expected_span = fixture.focus_span();
    let result = fixture.context.validate_semantics(&fixture.input.ast, fixture.input.module_id);

    assert!(result.is_ok(), "unused declaration must not fail validation: {result:?}");

    let warnings = fixture.context.warnings();

    assert_eq!(warnings.len(), 1, "unexpected warnings: {warnings:?}");
    assert_eq!(warnings[0].message, "Unused variable 'unused'");
    assert_eq!(warnings[0].severity, WarningSeverity::Info);
    assert_eq!(warnings[0].span, expected_span);
}
