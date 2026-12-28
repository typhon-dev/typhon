//! Tests for symbol collection and scope hierarchy building.
//!
//! These tests verify that the `SymbolCollectorVisitor` correctly:
//!
//! - Collects symbols from various declaration types
//! - Builds the proper scope hierarchy
//! - Handles Python-specific scoping rules such as hoisting and loop variables
//! - Detects duplicate declaration definitions

mod fixtures;

use fixtures::{ASTFixtureBuilder, AnalyzerAST};
use rstest::rstest;
use typhon_analyzer::symbol::{ScopeKind, SymbolKind};
use typhon_analyzer::visitors::SymbolCollector;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

type ASTFactory = fn() -> AnalyzerAST;

#[rstest]
#[case::collects_class_declaration(build_class_ast, "Calculator", SymbolKind::Class)]
#[case::collects_from_import_statement(build_from_import_ast, "path", SymbolKind::Import)]
#[case::collects_function_declaration(build_function_ast, "compute", SymbolKind::Function)]
#[case::collects_import_statement(build_import_ast, "os", SymbolKind::Import)]
#[case::collects_simple_variable(build_simple_variable_ast, "x", SymbolKind::Variable)]
fn collects_module_symbols(
    #[case] build_ast: ASTFactory,
    #[case] symbol_name: &'static str,
    #[case] expected_kind: SymbolKind,
) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");
    let symbol =
        symbol_table.lookup_symbol(symbol_name).expect("expected module symbol should be defined");

    assert_eq!(symbol.kind, expected_kind);
}

#[rstest]
#[case::collects_function_parameters(build_function_ast, &["left", "right"])]
#[case::collects_method_parameters(build_class_with_method_ast, &["self", "left", "right"])]
fn collects_parameter_symbols(
    #[case] build_ast: ASTFactory,
    #[case] parameter_names: &'static [&'static str],
) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    for parameter_name in parameter_names {
        assert!(
            symbol_table.scopes().any(|(_, scope)| scope.symbols.contains_key(*parameter_name)),
            "parameter {parameter_name:?} should be defined"
        );
    }
}

#[rstest]
#[case::class_method_creates_function_scope(build_class_with_method_ast)]
#[case::function_declaration_creates_function_scope(build_function_ast)]
#[case::nested_function_declarations_create_multiple_function_scopes(build_nested_functions_ast)]
fn creates_function_scopes(#[case] build_ast: ASTFactory) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Function),
        "expected at least one function scope"
    );
}

#[rstest]
#[case::class_declaration_creates_class_scope(build_class_ast)]
#[case::class_with_method_creates_class_scope(build_class_with_method_ast)]
fn creates_class_scopes(#[case] build_ast: ASTFactory) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Class),
        "expected a class scope"
    );
}

#[test]
fn lambda_definition_creates_lambda_scope_with_parameter() {
    let mut builder = ASTFixtureBuilder::new();
    let body = builder.variable("value");
    let lambda = builder.lambda(&["value"], body);
    let assignment = builder.assignment_node("mapper", lambda);

    builder.push_statement(assignment);

    let fixture = builder.finish();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");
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

#[rstest]
#[case::assignment_collects_target_variable(build_assignment_target_ast, "resource")]
#[case::for_loop_collects_loop_variable(build_for_loop_ast, "item")]
fn collects_statement_bound_variables(
    #[case] build_ast: ASTFactory,
    #[case] symbol_name: &'static str,
) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.symbols.contains_key(symbol_name)),
        "symbol {symbol_name:?} should be defined"
    );
}

#[test]
fn try_except_collects_alias_in_handler_block_scope() {
    let mut builder = ASTFixtureBuilder::new();
    let exception_type = builder.variable("Exception");
    let alias = builder.variable("error");
    let try_body = vec![builder.assignment_int("attempted", 1)];
    let handler_body = vec![builder.assignment_int("handled", 1)];
    let statement = builder.try_except(exception_type, alias, try_body, handler_body);

    builder.push_statement(statement);

    let fixture = builder.finish();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");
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

#[test]
fn with_statement_collects_context_alias() {
    let mut builder = ASTFixtureBuilder::new();
    let context = builder.variable("manager");
    let alias = builder.variable("resource");
    let body = vec![builder.pass_statement()];
    let statement = builder.with_statement(vec![(context, Some(alias))], body);

    builder.push_statement(statement);

    let fixture = builder.finish();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");
    let symbol =
        symbol_table.lookup_symbol("resource").expect("context-manager alias should be collected");

    assert_eq!(symbol.kind, SymbolKind::Variable);
    assert_eq!(symbol.definition_node, alias);
    assert_eq!(Some(symbol.scope_id), symbol_table.module_scope());
}

#[rstest]
#[case::for_loop_keeps_python_function_scope_binding(build_for_loop_ast)]
#[case::if_statement_does_not_introduce_block_scope(build_if_else_ast)]
#[case::while_loop_does_not_introduce_block_scope(build_while_loop_ast)]
fn control_flow_without_block_scope(#[case] build_ast: ASTFactory) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    assert!(
        !symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Block),
        "plain for/while/if statements should not introduce block scopes"
    );
}

#[rstest]
#[case::nested_function_declarations(build_nested_functions_ast, 2)]
fn collects_nested_function_scopes(
    #[case] build_ast: ASTFactory,
    #[case] minimum_scope_count: usize,
) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");
    let function_scope_count =
        symbol_table.scopes().filter(|(_, scope)| scope.kind == ScopeKind::Function).count();

    assert!(
        function_scope_count >= minimum_scope_count,
        "expected at least {minimum_scope_count} function scopes"
    );
}

#[rstest]
#[case::duplicate_function_declarations_report_error(build_duplicate_function_ast)]
fn rejects_duplicate_declarations(#[case] build_ast: ASTFactory) {
    let fixture = build_ast();
    let errors = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect_err("duplicate declarations should report a collection error");

    assert!(!errors.is_empty());
}

#[rstest]
#[case::list_comprehension_creates_comprehension_scope(build_list_comprehension_ast)]
fn creates_comprehension_scopes(#[case] build_ast: ASTFactory) {
    let fixture = build_ast();
    let symbol_table = SymbolCollector::new(&fixture.ast)
        .collect(fixture.module_id)
        .expect("symbol collection should succeed");

    assert!(
        symbol_table.scopes().any(|(_, scope)| scope.kind == ScopeKind::Comprehension),
        "list comprehension should create its own scope"
    );
}

fn build_assignment_target_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let assignment = builder.assignment_int("resource", 1);

    builder.push_statement(assignment);

    builder.finish()
}

fn build_class_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let body = vec![builder.pass_statement()];
    let class = builder.class_decl("Calculator", body);

    builder.push_statement(class);

    builder.finish()
}

fn build_class_with_method_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let method_body = vec![builder.pass_statement()];
    let method = builder.function_decl("add", &["self", "left", "right"], "None", method_body);
    let class = builder.class_decl("Calculator", vec![method]);

    builder.push_statement(class);

    builder.finish()
}

fn build_duplicate_function_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let first_body = vec![builder.pass_statement()];
    let first_function = builder.function_decl("compute", &[], "None", first_body);
    let second_body = vec![builder.pass_statement()];
    let second_function = builder.function_decl("compute", &[], "None", second_body);

    builder.push_statement(first_function);
    builder.push_statement(second_function);

    builder.finish()
}

fn build_for_loop_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let iterable = builder.assignment_int("items", 0);
    let loop_body = vec![builder.pass_statement()];
    let loop_statement = builder.for_loop("item", "items", loop_body);

    builder.push_statement(iterable);
    builder.push_statement(loop_statement);

    builder.finish()
}

fn build_from_import_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let import = builder.from_import("os", "path");

    builder.push_statement(import);

    builder.finish()
}

fn build_function_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let left = builder.variable("left");
    let right = builder.variable("right");
    let return_value = builder.binary_add(left, right);
    let function_body = vec![builder.return_node(return_value)];
    let function = builder.function_decl("compute", &["left", "right"], "int", function_body);

    builder.push_statement(function);

    builder.finish()
}

fn build_if_else_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let then_branch = vec![builder.assignment_int("left", 1)];
    let else_branch = vec![builder.assignment_int("right", 2)];
    let statement = builder.if_else(then_branch, else_branch);

    builder.push_statement(statement);

    builder.finish()
}

fn build_import_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let import = builder.import("os");

    builder.push_statement(import);

    builder.finish()
}

fn build_list_comprehension_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let items = builder.assignment_int("items", 0);
    let comprehension = builder.list_comprehension("item", "item", "items");
    let result = builder.assignment_node("result", comprehension);

    builder.push_statement(items);
    builder.push_statement(result);

    builder.finish()
}

fn build_nested_functions_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let inner_body = vec![builder.return_var("value")];
    let inner = builder.function_decl("inner", &[], "int", inner_body);
    let outer_body = vec![builder.assignment_int("value", 1), inner];
    let outer = builder.function_decl("outer", &[], "None", outer_body);

    builder.push_statement(outer);

    builder.finish()
}

fn build_simple_variable_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let assignment = builder.assignment_int("x", 42);

    builder.push_statement(assignment);

    builder.finish()
}

fn build_while_loop_ast() -> AnalyzerAST {
    let mut builder = ASTFixtureBuilder::new();
    let loop_body = vec![builder.break_statement()];
    let loop_statement = builder.while_loop(loop_body);

    builder.push_statement(loop_statement);

    builder.finish()
}
