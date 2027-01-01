//! Integration tests for semantic validation.
//!
//! These tests exercise analyzer-owned semantic validation on direct AST fixtures.

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;
#[expect(dead_code, reason = "Shared AST scenarios are used selectively by each test target.")]
#[path = "fixtures/scenarios.rs"]
pub mod scenarios;

#[path = "fixtures/semantics.rs"]
pub mod semantics;

use fixtures::{
    AnalyzerAstFixture,
    AstFixtureBuilder,
    FunctionPairFixture,
    ReturnAnnotation,
    function_pair,
};
use scenarios::{AstScenario, analyzer_ast};
use semantics::{SemanticFixture, SemanticScenario, semantic};
use typhon_analyzer::analysis::{self, WarningSeverity};
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::Type;
use typhon_ast::expressions::CallExpr;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
fn accepts_early_return_in_loop(#[from(semantic)] mut scenario: SemanticFixture) {
    let result = scenario.context.validate_semantics(&scenario.input.ast, scenario.input.module_id);

    assert!(result.is_ok(), "finite for-loop with fallback must return: {result:?}");
}

#[rstest::rstest]
#[case::parsed_none_literal(ReturnAnnotation::NoneLiteral)]
#[case::none_identifier(ReturnAnnotation::Identifier("None"))]
fn accepts_explicit_none_fallthrough(
    #[case] annotation: ReturnAnnotation,
    #[from(analyzer_ast)]
    #[with(AstScenario::Fallthrough(annotation))]
    fallthrough_function: AnalyzerAstFixture,
) {
    let result = fallthrough_function.validate();

    assert!(result.is_ok(), "{annotation:?} must allow fallthrough: {result:?}");
}

#[rstest::rstest]
#[case::recursive("caller")]
#[case::sibling_declared_later("other")]
fn accepts_hoisted_module_calls(mut function_pair: FunctionPairFixture, #[case] name: &str) {
    let call = function_pair.builder.call(name);
    let returned = function_pair.builder.return_node(call);
    let input = function_pair.finish(vec![returned]);
    let result = analysis::analyze_module(&input.ast, input.module_id);

    assert!(result.is_ok(), "hoisted function rejected: {result:?}");
}

#[rstest::rstest]
#[case::reachable_after_conditional(SemanticScenario::ReachableAfterConditional)]
#[case::used_variable(SemanticScenario::UsedVariable)]
fn accepts_reachable_used_code_without_warnings(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
) {
    let _ = scenario;
    let result = subject.context.validate_semantics(&subject.input.ast, subject.input.module_id);

    assert!(result.is_ok(), "unexpected semantic errors: {result:?}");
    assert!(
        subject.context.warnings().is_empty(),
        "unexpected warnings: {:?}",
        subject.context.warnings()
    );
}

// SPECIFICATION.md §4.3.1 requires compile-time verification of regular attribute access.
// Use the actual visitor with declaration types seeded, not Type::get_method helper assertions.
#[rstest::rstest]
#[case::list_append(SemanticScenario::ListAppend, Type::None)]
#[case::list_extend(SemanticScenario::ListExtend, Type::None)]
#[case::dict_get(SemanticScenario::DictGet, Type::Optional(Box::new(Type::Int)))]
#[case::dict_keys(SemanticScenario::DictKeys, Type::List(Box::new(Type::Str)))]
#[case::str_upper(SemanticScenario::StrUpper, Type::Str)]
#[case::str_split(SemanticScenario::StrSplit, Type::List(Box::new(Type::Str)))]
#[case::set_add(SemanticScenario::SetAdd, Type::None)]
#[case::set_remove(SemanticScenario::SetRemove, Type::None)]
#[case::known_method_reference(SemanticScenario::KnownMethodReference,
    Type::Function { params: vec![], return_type: Box::new(Type::Str) })]
fn checks_builtin_member_expression(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
    #[case] expected: Type,
) {
    let _ = scenario;
    let result = subject.context.check_types(&subject.input.ast, subject.input.module_id);

    assert!(result.is_ok(), "known method should typecheck: {result:?}");

    let result_type = subject
        .context
        .type_env
        .get_node_type(subject.focus)
        .expect("visitor must infer the call result, not skip its return statement");

    assert_eq!(subject.context.type_env.get_type(result_type), Some(&expected));
}

#[rstest::rstest]
#[case::matching_integer("int", true)]
#[case::integer_in_string_function("str", false)]
fn checks_resolved_return_annotations(#[case] annotation: &str, #[case] compatible: bool) {
    let mut builder = AstFixtureBuilder::new();
    let value = builder.int_literal(7);
    let body = vec![builder.return_node(value)];
    let function = builder.function_decl("answer", &[], annotation, body);

    builder.push_statement(function);

    let input = builder.finish();
    let result = analysis::analyze_module(&input.ast, input.module_id);

    if compatible {
        assert!(result.is_ok(), "unexpected diagnostics: {result:?}");
    } else {
        let errors = result.expect_err("the declared return type must be checked");
        let [SemanticError::ReturnTypeMismatch { expected, found, span }] = errors.as_slice()
        else {
            panic!("wrong diagnostics: {errors:?}");
        };

        assert_eq!(**expected, Type::Str);
        assert_eq!(**found, Type::Int);
        assert_eq!(*span, input.ast.get_node(value).unwrap().span);
    }
}

#[rstest::rstest]
#[case::break_outside_loop_reports_error(AstScenario::BreakOutsideLoop)]
fn rejects_break_outside_loop(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let errors = input.validate().expect_err("break outside loop should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::BreakOutsideLoop { .. })),
        "expected a break-outside-loop error"
    );
}

#[rstest::rstest]
#[case::continue_outside_loop_reports_error(AstScenario::ContinueOutsideLoop)]
fn rejects_continue_outside_loop(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let errors = input.validate().expect_err("continue outside loop should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::ContinueOutsideLoop { .. })),
        "expected a continue-outside-loop error"
    );
}

#[rstest::rstest]
fn rejects_early_return_in_loop_without_fallback(
    #[with(SemanticScenario::EarlyReturn { with_fallback: false })]
    #[from(semantic)]
    mut scenario: SemanticFixture,
) {
    let errors = scenario
        .context
        .validate_semantics(&scenario.input.ast, scenario.input.module_id)
        .expect_err("loop exhaustion must not fall through a nonvoid function");

    assert!(
        matches!(errors.as_slice(), [SemanticError::MissingReturn { function_name, .. }]
        if function_name == "scenario"),
        "wrong diagnostics: {errors:?}"
    );
}

#[rstest::rstest]
#[case::break_outside_function_loop(SemanticScenario::BreakOutsideFunctionLoop, true)]
#[case::continue_outside_function_loop(SemanticScenario::ContinueOutsideFunctionLoop, false)]
#[case::break_in_for_else(SemanticScenario::ForElseControl { is_break: true }, true)]
#[case::continue_in_for_else(SemanticScenario::ForElseControl { is_break: false }, false)]
#[case::break_in_while_else(SemanticScenario::WhileElseControl { is_break: true }, true)]
#[case::continue_in_while_else(SemanticScenario::WhileElseControl { is_break: false }, false)]
fn rejects_function_control_outside_loop(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
    #[case] is_break: bool,
) {
    let _ = scenario;
    let expected_span = subject.focus_span();
    let errors = subject
        .context
        .validate_semantics(&subject.input.ast, subject.input.module_id)
        .expect_err("being in a function does not make loop control valid");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");

    match (&errors[0], is_break) {
        (SemanticError::BreakOutsideLoop { span }, true)
        | (SemanticError::ContinueOutsideLoop { span }, false) => assert_eq!(*span, expected_span),
        _ => panic!("wrong context diagnostic: {errors:?}"),
    }
}

#[rstest::rstest]
#[case::local_write("other")]
#[case::ordinary_local("item")]
fn rejects_local_reads_before_assignment(
    mut function_pair: FunctionPairFixture,
    #[case] name: &str,
) {
    let read = function_pair.builder.assignment_var("result", name);
    let write = function_pair.builder.assignment_int(name, 1);
    let returned = function_pair.builder.return_var("result");
    let input = function_pair.finish(vec![read, write, returned]);
    let mut context = AnalysisContext::new();

    context.collect_symbols(&input.ast, input.module_id).unwrap();

    let errors = context.validate_semantics(&input.ast, input.module_id).unwrap_err();

    assert!(
        matches!(
        errors.as_slice(),
        [SemanticError::UseBeforeAssignment { name: found, .. }] if found == name
        ),
        "{errors:?}"
    );
}

#[rstest::rstest]
#[case::typed_function_without_return_reports_missing_return(AstScenario::MissingReturn)]
fn rejects_missing_return(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let errors = input.validate().expect_err("missing return should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::MissingReturn { .. })),
        "expected a missing-return error"
    );
}

#[rstest::rstest]
#[case::parsed_int_expression(ReturnAnnotation::Variable("int"))]
#[case::similarly_named_type(ReturnAnnotation::Identifier("NoneType"))]
fn rejects_nonvoid_fallthrough(
    #[case] annotation: ReturnAnnotation,
    #[from(analyzer_ast)]
    #[with(AstScenario::Fallthrough(annotation))]
    fallthrough_function: AnalyzerAstFixture,
) {
    let errors = fallthrough_function.validate().expect_err("nonvoid return required");

    assert!(
        matches!(errors.as_slice(), [SemanticError::MissingReturn { function_name, .. }]
        if function_name == "answer"),
        "wrong diagnostics for {annotation:?}: {errors:?}"
    );
}

#[rstest::rstest]
#[case::return_outside_function_reports_error(AstScenario::ReturnOutsideFunction)]
fn rejects_return_outside_function(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let errors = input.validate().expect_err("return outside function should fail validation");

    assert!(
        errors.iter().any(|error| matches!(error, SemanticError::ReturnOutsideFunction { .. })),
        "expected a return-outside-function error"
    );
}

#[rstest::rstest]
#[case::invalid_method(SemanticScenario::InvalidMethod, "nonexistent_method")]
#[case::invalid_attribute(SemanticScenario::InvalidAttribute, "nonexistent_attr")]
fn reports_missing_member(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
    #[case] expected_member: &str,
) {
    let _ = scenario;
    let attribute =
        subject.input.ast.get_as::<CallExpr>(subject.focus).map_or(subject.focus, |call| call.func);
    let expected_span = subject.input.ast.get_node(attribute).expect("attribute exists").span;
    let errors = subject
        .context
        .check_types(&subject.input.ast, subject.input.module_id)
        .expect_err("missing member on a statically known receiver must fail");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");
    assert!(
        matches!(&errors[0], SemanticError::AttributeError { type_name, attribute, span }
        if type_name == "list[int]" && attribute == expected_member && *span == expected_span),
        "wrong member diagnostic: {errors:?}"
    );
}

#[rstest::rstest]
fn reports_unassigned_read_when_only_assignment_is_after_continue(
    #[from(semantic)]
    #[with(SemanticScenario::AssignmentAfterContinue)]
    mut scenario: SemanticFixture,
) {
    let expected_span = scenario.focus_span();
    let errors = scenario
        .context
        .validate_semantics(&scenario.input.ast, scenario.input.module_id)
        .expect_err("an unreachable assignment cannot initialize a local");

    assert!(
        matches!(errors.as_slice(), [SemanticError::UseBeforeAssignment { name, span }]
        if name == "value" && *span == expected_span),
        "wrong diagnostics: {errors:?}"
    );
}

#[rstest::rstest]
#[case::use_before_assignment(SemanticScenario::UseBeforeAssignment)]
#[case::assignment_in_one_branch(SemanticScenario::AssignmentInOneBranch)]
fn reports_uninitialized_local(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
) {
    let _ = scenario;
    let expected_span = subject.focus_span();
    let errors = subject
        .context
        .validate_semantics(&subject.input.ast, subject.input.module_id)
        .expect_err("local must be assigned on every incoming path");

    assert_eq!(errors.len(), 1, "unexpected diagnostics: {errors:?}");
    assert!(
        matches!(&errors[0], SemanticError::UseBeforeAssignment { name, span }
        if name == "value" && *span == expected_span),
        "wrong diagnostic: {errors:?}"
    );
}

#[rstest::rstest]
#[case::break_in_for_loop_is_valid(AstScenario::ForLoopWithBreak)]
#[case::break_in_while_loop_is_valid(AstScenario::WhileLoopWithBreak)]
#[case::continue_in_for_loop_is_valid(AstScenario::ForLoopWithContinue)]
#[case::return_in_function_is_valid(AstScenario::FunctionWithReturn)]
fn validates_contextual_control_flow(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let result = input.validate();

    assert!(result.is_ok(), "semantic validation should succeed");
}

// SPECIFICATION.md §§3.3, 6.2: function control flow and flow-sensitive analysis.
// The positive/negative pairs catch lost GEN sets, incorrect branch intersections, skipped
// function traversal, and treating parameters as uninitialized locals.
#[rstest::rstest]
#[case::assigned_before_use(SemanticScenario::AssignedBeforeUse)]
#[case::assignment_in_both_branches(SemanticScenario::AssignmentInBothBranches)]
#[case::break_in_function_loop(SemanticScenario::BreakInFunctionLoop)]
#[case::continue_in_function_loop(SemanticScenario::ContinueInFunctionLoop)]
#[case::multiple_assignments(SemanticScenario::MultipleAssignments)]
#[case::nested_loops(SemanticScenario::NestedLoops)]
#[case::nested_returns(SemanticScenario::NestedReturns)]
#[case::simple_if_statement(SemanticScenario::SimpleIfStatement)]
#[case::no_return_annotation(SemanticScenario::NoReturnAnnotation)]
#[case::parameter_is_initialized(SemanticScenario::ParameterIsInitialized)]
#[case::reassignment(SemanticScenario::Reassignment)]
#[case::returns_in_both_branches(SemanticScenario::ReturnsInBothBranches)]
fn validates_function_flow(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
) {
    let _ = scenario;
    let result = subject.context.validate_semantics(&subject.input.ast, subject.input.module_id);

    assert!(result.is_ok(), "unexpected semantic errors: {result:?}");
}

#[rstest::rstest]
#[case::break_bypasses_return(true)]
#[case::continue_preserves_exhaustion_return(false)]
fn validates_loop_else_return(
    #[case] exits_with_break: bool,
    #[from(semantic)]
    #[with(SemanticScenario::ElseReturn { exits_with_break })]
    mut loop_else_return: SemanticFixture,
) {
    let result = loop_else_return
        .context
        .validate_semantics(&loop_else_return.input.ast, loop_else_return.input.module_id);

    if exits_with_break {
        let errors = result.expect_err("break skips the only return");

        assert!(matches!(errors.as_slice(), [SemanticError::MissingReturn { .. }]));
    } else {
        assert!(result.is_ok(), "loop exhaustion reaches the return: {result:?}");
    }
}

#[rstest::rstest]
fn warns_about_unreachable_read_after_continue(
    #[from(semantic)]
    #[with(SemanticScenario::ReadAfterContinue)]
    read_after_continue: SemanticFixture,
) {
    read_after_continue.assert_unreachable_warning();
}

#[rstest::rstest]
#[case::unreachable_after_return(SemanticScenario::UnreachableAfterReturn)]
#[case::unreachable_after_break(SemanticScenario::UnreachableAfterBreak)]
#[case::unreachable_after_continue(SemanticScenario::UnreachableAfterContinue)]
#[case::unreachable_after_continue_with_parameter_iterable(
    SemanticScenario::UnreachableAfterContinueWithParameterIterable
)]
fn warns_about_unreachable_statements(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    subject: SemanticFixture,
) {
    let _ = scenario;

    subject.assert_unreachable_warning();
}

#[rstest::rstest]
#[case::unused_variable(SemanticScenario::UnusedVariable)]
fn warns_about_unused_declaration(
    #[case] scenario: SemanticScenario,
    #[from(semantic)]
    #[with(scenario)]
    mut subject: SemanticFixture,
) {
    let _ = scenario;
    let expected_span = subject.focus_span();
    let result = subject.context.validate_semantics(&subject.input.ast, subject.input.module_id);

    assert!(result.is_ok(), "unused declaration must not fail validation: {result:?}");

    let warnings = subject.context.warnings();

    assert_eq!(warnings.len(), 1, "unexpected warnings: {warnings:?}");
    assert_eq!(warnings[0].message, "Unused variable 'unused'");
    assert_eq!(warnings[0].severity, WarningSeverity::Info);
    assert_eq!(warnings[0].span, expected_span);
}
