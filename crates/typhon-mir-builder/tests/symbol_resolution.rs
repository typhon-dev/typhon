//! Tests for symbol resolution integration with MIR builder.

#[path = "fixtures/lowering.rs"]
mod lowering;
#[path = "fixtures/symbols.rs"]
mod symbols;

use lowering::lowering_context;
use symbols::{symbol, symbol_table};
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::symbol::{ScopeKind, Symbol, SymbolKind, SymbolTable};
use typhon_ast::ast::Ast;
use typhon_mir_builder::context::LoweringContext;
use typhon_mir_builder::symbol_resolution::{self, NameClassification};

#[test]
fn test_lowering_context_with_semantics() {
    let ast = Ast::new();
    let analysis_ctx = AnalysisContext::new();
    let ctx = LoweringContext::new_with_semantics(&ast, "test_module".to_string(), &analysis_ctx);
    let classification = ctx.classify_name("len");

    assert_eq!(classification, Some(NameClassification::Builtin));
    assert_eq!(ctx.classify_name("unknown_name"), None);
}

#[rstest::rstest]
#[case::length("len")]
#[case::print("print")]
fn test_is_builtin_function(#[case] name: &str, #[with(name, SymbolKind::Builtin)] symbol: Symbol) {
    assert!(symbol_resolution::is_builtin(&symbol), "{name} should be a builtin");
}

#[rstest::rstest]
fn test_is_builtin_variable(symbol: Symbol) {
    assert!(!symbol_resolution::is_builtin(&symbol));
}

#[rstest::rstest]
fn test_is_global_variable(mut symbol: Symbol) {
    assert!(!symbol_resolution::is_global(&symbol));

    symbol.set_global(true);

    assert!(symbol_resolution::is_global(&symbol));
}

#[rstest::rstest]
fn test_lowering_context_classify_name(
    #[from(lowering_context)] untyped_context: LoweringContext<'_, '_>,
) {
    // Without semantic context, classification should return None
    let classification = untyped_context.classify_name("any_var");

    assert!(classification.is_none());
}

#[rstest::rstest]
fn test_lowering_context_resolve_base_class(
    #[from(lowering_context)] untyped_context: LoweringContext<'_, '_>,
) {
    // Without semantic context, resolution should return None
    let type_id = untyped_context.resolve_base_class("BaseClass");

    assert!(type_id.is_none());
}

#[rstest::rstest]
fn test_lowering_context_resolve_symbol(
    #[from(lowering_context)] untyped_context: LoweringContext<'_, '_>,
) {
    // Without semantic context, resolution should return None
    let symbol = untyped_context.resolve_symbol("any_var");

    assert!(symbol.is_none());
}

#[rstest::rstest]
#[case::builtin(SymbolKind::Builtin)]
#[case::class(SymbolKind::Class)]
#[case::function(SymbolKind::Function)]
#[case::import(SymbolKind::Import)]
#[case::module(SymbolKind::Module)]
#[case::parameter(SymbolKind::Parameter)]
#[case::type_parameter(SymbolKind::TypeParameter)]
#[case::variable(SymbolKind::Variable)]
fn test_multiple_symbol_kinds(#[case] kind: SymbolKind, #[with("test", kind)] symbol: Symbol) {
    assert_eq!(symbol_resolution::is_builtin(&symbol), kind == SymbolKind::Builtin);
}

#[rstest::rstest]
#[case::builtin(false)]
#[case::builtin_takes_precedence_over_local(true)]
fn test_name_classification_builtin(
    #[with("len", SymbolKind::Builtin)] symbol: Symbol,
    #[case] is_local: bool,
) {
    let classification = symbol_resolution::classify_name(&symbol, false, is_local);

    assert_eq!(classification, NameClassification::Builtin);
}

#[rstest::rstest]
fn test_name_classification_global(mut symbol: Symbol) {
    symbol.set_global(true);

    let classification = symbol_resolution::classify_name(&symbol, false, false);

    assert_eq!(classification, NameClassification::Global);
}

#[rstest::rstest]
#[case::captured(true, false, NameClassification::Captured)]
#[case::global_fallback(false, false, NameClassification::Global)]
#[case::local(false, true, NameClassification::Local)]
#[case::local_takes_precedence_over_captured(true, true, NameClassification::Local)]
fn test_name_classification_variable(
    symbol: Symbol,
    #[case] in_closure: bool,
    #[case] is_local: bool,
    #[case] expected: NameClassification,
) {
    let classification = symbol_resolution::classify_name(&symbol, in_closure, is_local);

    assert_eq!(classification, expected);
}

#[rstest::rstest]
fn test_resolve_base_class_found(
    #[from(symbol_table)] mut table: SymbolTable,
    #[with("BaseClass", SymbolKind::Class)] mut symbol: Symbol,
) {
    symbol.type_id = Some(42);

    table.define_symbol("BaseClass".to_string(), symbol).unwrap();

    let type_id = symbol_resolution::resolve_base_class(&table, "BaseClass");

    assert_eq!(type_id, Some(42));
}

#[rstest::rstest]
fn test_resolve_base_class_no_type_id(
    #[from(symbol_table)] mut table: SymbolTable,
    #[with("IncompleteClass", SymbolKind::Class)] symbol: Symbol,
) {
    table.define_symbol("IncompleteClass".to_string(), symbol).unwrap();

    let type_id = symbol_resolution::resolve_base_class(&table, "IncompleteClass");

    assert!(type_id.is_none());
}

#[rstest::rstest]
fn test_resolve_base_class_not_found(#[from(symbol_table)] table: SymbolTable) {
    let type_id = symbol_resolution::resolve_base_class(&table, "NonexistentClass");

    assert!(type_id.is_none());
}

#[rstest::rstest]
fn test_resolve_name_builtin(#[from(symbol_table)] table: SymbolTable) {
    // Builtins are registered automatically
    let result = symbol_resolution::resolve_name(&table, "len");

    assert!(result.is_some());
    assert_eq!(result.unwrap().kind, SymbolKind::Builtin);
}

#[rstest::rstest]
fn test_resolve_name_from_symbol_table(
    #[from(symbol_table)] mut table: SymbolTable,
    #[with("test_var")] symbol: Symbol,
) {
    // Define symbol in current scope
    table.define_symbol("test_var".to_string(), symbol).unwrap();

    // Resolve it
    let result = symbol_resolution::resolve_name(&table, "test_var");

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "test_var");
}

#[rstest::rstest]
fn test_resolve_name_not_found(#[from(symbol_table)] table: SymbolTable) {
    let result = symbol_resolution::resolve_name(&table, "nonexistent");

    assert!(result.is_none());
}

#[rstest::rstest]
fn test_symbol_table_scope_chain(
    #[from(symbol_table)] mut table: SymbolTable,
    #[with("parent_var")] symbol: Symbol,
) {
    // Create a nested scope
    let parent_scope = table.current_scope().unwrap();
    let child_scope = table.create_scope(ScopeKind::Function, Some(parent_scope));

    // Define a symbol in parent scope
    table.define_symbol("parent_var".to_string(), symbol).unwrap();

    // Enter child scope
    table.enter_scope(child_scope);

    // Should be able to resolve parent_var from child scope
    let result = symbol_resolution::resolve_name(&table, "parent_var");

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "parent_var");
}
