//! Tests for symbol collection and scope hierarchy building.
//!
//! These tests verify that the `SymbolCollectorVisitor` correctly:
//!
//! - Collects symbols from various declaration types
//! - Builds the proper scope hierarchy
//! - Handles Python-specific scoping rules such as hoisting and loop variables
//! - Detects duplicate declaration definitions

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;
#[expect(dead_code, reason = "Shared AST scenarios are used selectively by each test target.")]
#[path = "fixtures/scenarios.rs"]
pub mod scenarios;

#[path = "fixtures/bindings.rs"]
pub mod bindings;

use bindings::{BindingScenario, CollectedBindingFixture, collected_binding};
use fixtures::AnalyzerAstFixture;
use scenarios::{AstScenario, analyzer_ast};
use typhon_analyzer::symbol::{ScopeKind, SymbolKind};
use typhon_analyzer::visitors::SymbolCollector;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::collects_class_declaration(AstScenario::Class, "Calculator", SymbolKind::Class)]
#[case::collects_from_import_statement(AstScenario::FromImport, "path", SymbolKind::Import)]
#[case::collects_function_declaration(AstScenario::Function, "compute", SymbolKind::Function)]
#[case::collects_import_statement(AstScenario::Import, "os", SymbolKind::Import)]
#[case::collects_simple_variable(AstScenario::SimpleVariable, "x", SymbolKind::Variable)]
fn collects_module_symbols(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] symbol_name: &'static str,
    #[case] expected_kind: SymbolKind,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");
    let symbol =
        symbol_table.lookup_symbol(symbol_name).expect("expected module symbol should be defined");

    assert_eq!(symbol.kind, expected_kind);
}

#[rstest::rstest]
#[case::nested_function_declarations(AstScenario::NestedFunctions, 2)]
fn collects_nested_function_scopes(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] minimum_scope_count: usize,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");
    let function_scope_count =
        symbol_table.scopes().filter(|(_, scope)| scope.kind == ScopeKind::Function).count();

    assert!(
        function_scope_count >= minimum_scope_count,
        "expected at least {minimum_scope_count} function scopes"
    );
}

#[rstest::rstest]
#[case::collects_function_parameters(AstScenario::Function, &["left", "right"])]
#[case::collects_method_parameters(AstScenario::ClassWithMethod, &["self", "left", "right"])]
fn collects_parameter_symbols(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] parameter_names: &'static [&'static str],
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    for parameter_name in parameter_names {
        assert!(
            symbol_table.scopes().any(|(_, scope)| scope.symbols.contains_key(*parameter_name)),
            "parameter {parameter_name:?} should be defined"
        );
    }
}

#[rstest::rstest]
#[case::assignment_collects_target_variable(AstScenario::AssignmentTarget, "resource")]
#[case::for_loop_collects_loop_variable(AstScenario::ForLoop, "item")]
fn collects_statement_bound_variables(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
    #[case] symbol_name: &'static str,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.symbols.contains_key(symbol_name)),
        "symbol {symbol_name:?} should be defined"
    );
}

#[rstest::rstest]
#[case::for_loop_keeps_python_function_scope_binding(AstScenario::ForLoop)]
#[case::if_statement_does_not_introduce_block_scope(AstScenario::IfElse)]
#[case::while_loop_does_not_introduce_block_scope(AstScenario::WhileLoopWithBreak)]
fn control_flow_without_block_scope(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    assert!(
        !symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Block),
        "plain for/while/if statements should not introduce block scopes"
    );
}

#[rstest::rstest]
#[case::class_declaration_creates_class_scope(AstScenario::Class)]
#[case::class_with_method_creates_class_scope(AstScenario::ClassWithMethod)]
fn creates_class_scopes(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Class),
        "expected a class scope"
    );
}

#[rstest::rstest]
#[case::list_comprehension_creates_comprehension_scope(AstScenario::ListComprehension)]
fn creates_comprehension_scopes(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Comprehension),
        "list comprehension should create its own scope"
    );
}

#[rstest::rstest]
#[case::class_method_creates_function_scope(AstScenario::ClassWithMethod)]
#[case::function_declaration_creates_function_scope(AstScenario::Function)]
#[case::nested_function_declarations_create_multiple_function_scopes(AstScenario::NestedFunctions)]
fn creates_function_scopes(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let symbol_table = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Function),
        "expected at least one function scope"
    );
}

#[rstest::rstest]
fn lambda_definition_creates_lambda_scope_with_parameter(
    #[with(BindingScenario::LambdaAssignment)] collected_binding: CollectedBindingFixture,
) {
    let CollectedBindingFixture { table: symbol_table, focus: lambda } = collected_binding;
    let scope_id = symbol_table
        .get_node_scope(lambda)
        .expect("lambda definition should be associated with its scope");
    let scope = symbol_table.get_scope(scope_id).expect("lambda scope should exist");

    assert_eq!(scope.kind, ScopeKind::Lambda);

    let parameter =
        scope.get_symbol("value").expect("lambda parameter should be defined in the lambda scope");

    assert_eq!(parameter.kind, SymbolKind::Parameter);
    assert_eq!(parameter.scope_id, scope_id);
}

#[rstest::rstest]
#[case::duplicate_function_declarations_report_error(AstScenario::DuplicateFunction)]
fn rejects_duplicate_declarations(
    #[case] scenario: AstScenario,
    #[from(analyzer_ast)]
    #[with(scenario)]
    input: AnalyzerAstFixture,
) {
    let _ = scenario;
    let errors = SymbolCollector::new(&input.ast)
        .collect(input.module_id)
        .expect_err("duplicate declarations should report a collection error");

    assert!(!errors.is_empty());
}

#[rstest::rstest]
fn try_except_collects_alias_in_handler_block_scope(
    #[with(BindingScenario::ExceptionHandler)] collected_binding: CollectedBindingFixture,
) {
    let CollectedBindingFixture { table: symbol_table, focus: alias } = collected_binding;
    let symbol = symbol_table.lookup_symbol("error").expect("exception alias should be collected");
    let handler_scope =
        symbol_table.get_scope(symbol.scope_id).expect("exception alias scope should exist");

    assert_eq!(symbol.kind, SymbolKind::Variable);
    assert_eq!(symbol.definition_node, alias);
    assert_eq!(handler_scope.kind, ScopeKind::Block);
    assert_eq!(handler_scope.parent, symbol_table.module_scope());

    let handled = handler_scope
        .get_symbol("handled")
        .expect("handler body should be collected in the exception alias scope");
    let attempted = symbol_table.lookup_symbol("attempted").expect("try body should be collected");

    assert_eq!(handled.scope_id, symbol.scope_id);
    assert_ne!(attempted.scope_id, symbol.scope_id);
}

#[rstest::rstest]
fn with_statement_collects_context_alias(
    #[with(BindingScenario::ContextManager)] collected_binding: CollectedBindingFixture,
) {
    let CollectedBindingFixture { table: symbol_table, focus: alias } = collected_binding;
    let symbol =
        symbol_table.lookup_symbol("resource").expect("context-manager alias should be collected");

    assert_eq!(symbol.kind, SymbolKind::Variable);
    assert_eq!(symbol.definition_node, alias);
    assert_eq!(Some(symbol.scope_id), symbol_table.module_scope());
}
