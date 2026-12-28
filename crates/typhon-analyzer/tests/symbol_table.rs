//! Tests for symbol table functionality.

mod fixtures;

use rstest::rstest;
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::symbol::{ScopeID, ScopeKind, Symbol, SymbolKind, SymbolTable};
use typhon_ast::nodes::NodeID;
use typhon_macros::unused_deps;
use typhon_source::types::Span;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest]
#[case::new_table_has_module_scope(1)]
fn creates_module_scope(#[case] expected_scope_count: usize) {
    let table = SymbolTable::new();

    assert_eq!(table.scope_count(), expected_scope_count);
    assert!(table.current_scope().is_some());
}

#[rstest]
#[case::block_scope_records_module_parent(ScopeKind::Block)]
#[case::class_scope_records_module_parent(ScopeKind::Class)]
#[case::function_scope_records_module_parent(ScopeKind::Function)]
fn creates_child_scope(#[case] scope_kind: ScopeKind) {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");
    let child_scope = table.create_scope(scope_kind, Some(module_scope));
    let scope = table.get_scope(child_scope).expect("child scope should exist");

    assert_eq!(table.scope_count(), 2);
    assert_eq!(scope.kind, scope_kind);
    assert_eq!(scope.parent(), Some(module_scope));
}

#[rstest]
#[case::block_scope_has_function_parent(ScopeKind::Block, ScopeKind::Function)]
#[case::class_scope_has_module_parent(ScopeKind::Class, ScopeKind::Module)]
#[case::function_scope_has_class_parent(ScopeKind::Function, ScopeKind::Class)]
fn preserves_scope_hierarchy(#[case] child_kind: ScopeKind, #[case] parent_kind: ScopeKind) {
    let table = scope_hierarchy_table();
    let child = table
        .scopes()
        .find(|(_, scope)| scope.kind == child_kind)
        .map(|(_, scope)| scope)
        .expect("child scope should exist");
    let parent = child
        .parent()
        .and_then(|parent_id| table.get_scope(parent_id))
        .expect("parent scope should exist");

    assert_eq!(parent.kind, parent_kind);
}

#[rstest]
#[case::function_scope_can_be_entered_and_exited(ScopeKind::Function)]
fn enters_and_exits_scope(#[case] scope_kind: ScopeKind) {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");
    let child_scope = table.create_scope(scope_kind, Some(module_scope));

    table.enter_scope(child_scope);

    assert_eq!(table.current_scope(), Some(child_scope));
    assert!(table.exit_scope().is_some());
    assert_eq!(table.current_scope(), Some(module_scope));
}

#[rstest]
#[case::module_scope_cannot_be_exited(None)]
fn rejects_exiting_module_scope(#[case] expected: Option<ScopeID>) {
    let mut table = SymbolTable::new();

    assert_eq!(table.exit_scope(), expected);
}

#[rstest]
#[case::class_symbol_is_defined("Widget", SymbolKind::Class)]
#[case::function_symbol_is_defined("compute", SymbolKind::Function)]
#[case::variable_symbol_is_defined("value", SymbolKind::Variable)]
fn defines_symbol(#[case] symbol_name: &'static str, #[case] symbol_kind: SymbolKind) {
    let mut table = SymbolTable::new();
    let symbol = make_symbol(&table, symbol_name, symbol_kind, 1);
    let result = table.define_symbol(symbol_name.to_string(), symbol);

    assert!(result.is_ok());
}

#[rstest]
#[case::duplicate_variable_symbol_is_rejected("value", SymbolKind::Variable)]
fn rejects_duplicate_symbol(#[case] symbol_name: &'static str, #[case] symbol_kind: SymbolKind) {
    let mut table = SymbolTable::new();
    let first = make_symbol(&table, symbol_name, symbol_kind, 1);
    let second = make_symbol(&table, symbol_name, symbol_kind, 2);

    assert!(table.define_symbol(symbol_name.to_string(), first).is_ok());
    assert!(table.define_symbol(symbol_name.to_string(), second).is_err());
}

#[rstest]
#[case::defined_symbol_is_found("value", SymbolKind::Variable)]
fn resolves_symbol_in_current_scope(
    #[case] symbol_name: &'static str,
    #[case] symbol_kind: SymbolKind,
) {
    let mut table = SymbolTable::new();
    let symbol = make_symbol(&table, symbol_name, symbol_kind, 1);

    table.define_symbol(symbol_name.to_string(), symbol).expect("symbol definition should succeed");
    let found = table.lookup_symbol(symbol_name);

    assert!(found.is_some());
    assert_eq!(found.expect("symbol should exist").name, symbol_name);
}

#[rstest]
#[case::missing_symbol_is_not_found("missing")]
fn rejects_missing_symbol_lookup(#[case] symbol_name: &'static str) {
    let table = SymbolTable::new();

    assert!(table.lookup_symbol(symbol_name).is_none());
}

#[rstest]
#[case::global_symbol_is_visible_in_nested_scope("global_var")]
#[case::local_symbol_is_visible_in_nested_scope("local_var")]
fn resolves_symbol_through_scope_chain(#[case] symbol_name: &'static str) {
    let table = table_with_global_and_local_symbols();

    assert!(table.lookup_in_scope_chain(symbol_name).is_some());
}

#[rstest]
#[case::local_symbol_is_hidden_after_exiting_scope("local_var", false)]
#[case::global_symbol_remains_visible_after_exiting_scope("global_var", true)]
fn resolves_symbol_after_scope_exit(#[case] symbol_name: &'static str, #[case] expected: bool) {
    let mut table = table_with_global_and_local_symbols();
    let _ = table.exit_scope();

    assert_eq!(table.lookup_in_scope_chain(symbol_name).is_some(), expected);
}

#[rstest]
#[case::mutable_flag_can_be_enabled(
    |symbol: &mut Symbol| symbol.set_mutable(true),
    |symbol: &Symbol| symbol.is_mutable()
)]
#[case::used_flag_can_be_enabled(
    |symbol: &mut Symbol| symbol.mark_used(),
    |symbol: &Symbol| symbol.is_used()
)]
#[case::defined_flag_can_be_enabled(
    |symbol: &mut Symbol| symbol.mark_defined(),
    |symbol: &Symbol| symbol.is_defined()
)]
fn updates_symbol_flags(#[case] update: fn(&mut Symbol), #[case] predicate: fn(&Symbol) -> bool) {
    let mut symbol = make_symbol_in_scope("value", SymbolKind::Variable, 1, ScopeID::new(0));

    assert!(!predicate(&symbol));

    update(&mut symbol);

    assert!(predicate(&symbol));
}

#[rstest]
#[case::node_scope_association_round_trips(NodeID::new(42, 0))]
fn associates_node_with_scope(#[case] node_id: NodeID) {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");

    table.associate_node_with_scope(node_id, module_scope);

    assert_eq!(table.get_node_scope(node_id), Some(module_scope));
}

#[rstest]
#[case::context_symbol_table_defines_symbol("context_value")]
fn integrates_symbol_table_with_analysis_context(#[case] symbol_name: &'static str) {
    let mut context = AnalysisContext::new();
    let scope = context.symbol_table().current_scope().expect("module scope should exist");
    let symbol = make_symbol_in_scope(symbol_name, SymbolKind::Variable, 1, scope);

    context
        .symbol_table_mut()
        .define_symbol(symbol_name.to_string(), symbol)
        .expect("context symbol definition should succeed");

    let found = context.symbol_table().lookup_symbol(symbol_name);

    assert!(found.is_some());
}

fn make_symbol(table: &SymbolTable, name: &str, kind: SymbolKind, node_index: u32) -> Symbol {
    let scope = table.current_scope().expect("module scope should exist");

    make_symbol_in_scope(name, kind, node_index, scope)
}

fn make_symbol_in_scope(name: &str, kind: SymbolKind, node_index: u32, scope: ScopeID) -> Symbol {
    Symbol::new(name.to_string(), kind, NodeID::new(node_index, 0), Span::new(0, 10), scope)
}

fn scope_hierarchy_table() -> SymbolTable {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");
    let class_scope = table.create_scope(ScopeKind::Class, Some(module_scope));
    let function_scope = table.create_scope(ScopeKind::Function, Some(class_scope));
    let _block_scope = table.create_scope(ScopeKind::Block, Some(function_scope));

    table
}

fn table_with_global_and_local_symbols() -> SymbolTable {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");
    let mut module_symbol =
        make_symbol_in_scope("global_var", SymbolKind::Variable, 1, module_scope);

    module_symbol.set_global(true);
    table
        .define_symbol("global_var".to_string(), module_symbol)
        .expect("global symbol definition should succeed");
    let function_scope = table.create_scope(ScopeKind::Function, Some(module_scope));
    let local_symbol = make_symbol_in_scope("local_var", SymbolKind::Variable, 2, function_scope);

    table.enter_scope(function_scope);
    table
        .define_symbol("local_var".to_string(), local_symbol)
        .expect("local symbol definition should succeed");

    table
}
