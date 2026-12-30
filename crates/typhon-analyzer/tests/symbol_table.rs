//! Tests for symbol table functionality.

#[path = "fixtures/symbols.rs"]
pub mod fixtures;

use fixtures::{
    ModuleSymbolFixture,
    ModuleTableFixture,
    TableScenario,
    module_symbol,
    module_table,
    symbol_table,
};
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::symbol::{ScopeId, ScopeKind, Symbol, SymbolKind, SymbolTable};
use typhon_ast::node::NodeId;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::node_scope_association_round_trips(NodeId::new(42, 0))]
fn associates_node_with_scope(module_table: ModuleTableFixture, #[case] node_id: NodeId) {
    let ModuleTableFixture { mut table, module_scope } = module_table;

    table.associate_node_with_scope(node_id, module_scope);

    assert_eq!(table.get_node_scope(node_id), Some(module_scope));
}

#[rstest::rstest]
#[case::block_scope_records_module_parent(ScopeKind::Block)]
#[case::class_scope_records_module_parent(ScopeKind::Class)]
#[case::function_scope_records_module_parent(ScopeKind::Function)]
fn creates_child_scope(module_table: ModuleTableFixture, #[case] scope_kind: ScopeKind) {
    let ModuleTableFixture { mut table, module_scope } = module_table;
    let child_scope = table.create_scope(scope_kind, Some(module_scope));
    let scope = table.get_scope(child_scope).expect("child scope should exist");

    assert_eq!(table.scope_count(), 2);
    assert_eq!(scope.kind, scope_kind);
    assert_eq!(scope.parent(), Some(module_scope));
}

#[rstest::rstest]
#[case::new_table_has_module_scope(1)]
fn creates_module_scope(
    #[from(symbol_table)] table: SymbolTable,
    #[case] expected_scope_count: usize,
) {
    assert_eq!(table.scope_count(), expected_scope_count);
    assert!(table.current_scope().is_some());
}

#[rstest::rstest]
#[case::class_symbol_is_defined("Widget", SymbolKind::Class)]
#[case::function_symbol_is_defined("compute", SymbolKind::Function)]
#[case::variable_symbol_is_defined("value", SymbolKind::Variable)]
fn defines_symbol(
    #[case] symbol_name: &'static str,
    #[case] symbol_kind: SymbolKind,
    #[with(symbol_name, symbol_kind)] module_symbol: ModuleSymbolFixture,
) {
    let ModuleSymbolFixture { mut table, symbol } = module_symbol;
    let result = table.define_symbol(symbol_name.to_string(), symbol);

    assert!(result.is_ok(), "failed to define {symbol_kind:?} {symbol_name}: {result:?}");
}

#[rstest::rstest]
#[case::function_scope_can_be_entered_and_exited(ScopeKind::Function)]
fn enters_and_exits_scope(module_table: ModuleTableFixture, #[case] scope_kind: ScopeKind) {
    let ModuleTableFixture { mut table, module_scope } = module_table;
    let child_scope = table.create_scope(scope_kind, Some(module_scope));

    table.enter_scope(child_scope);

    assert_eq!(table.current_scope(), Some(child_scope));
    assert!(table.exit_scope().is_some());
    assert_eq!(table.current_scope(), Some(module_scope));
}

#[rstest::rstest]
#[case::context_symbol_table_defines_symbol("context_value")]
fn integrates_symbol_table_with_analysis_context(#[case] symbol_name: &'static str) {
    let mut context = AnalysisContext::new();
    let scope = context.symbol_table().current_scope().expect("module scope should exist");
    let symbol = fixtures::make_symbol_in_scope(symbol_name, SymbolKind::Variable, 1, scope);

    context
        .symbol_table_mut()
        .define_symbol(symbol_name.to_string(), symbol)
        .expect("context symbol definition should succeed");

    let found = context.symbol_table().lookup_symbol(symbol_name);

    assert!(found.is_some());
}

#[rstest::rstest]
#[case::block_scope_has_function_parent(ScopeKind::Block, ScopeKind::Function)]
#[case::class_scope_has_module_parent(ScopeKind::Class, ScopeKind::Module)]
#[case::function_scope_has_class_parent(ScopeKind::Function, ScopeKind::Class)]
fn preserves_scope_hierarchy(
    #[with(TableScenario::Hierarchy)]
    #[from(symbol_table)]
    table: SymbolTable,
    #[case] child_kind: ScopeKind,
    #[case] parent_kind: ScopeKind,
) {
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

#[rstest::rstest]
#[case::duplicate_variable_symbol_is_rejected("value", SymbolKind::Variable)]
fn rejects_duplicate_symbol(
    #[case] symbol_name: &'static str,
    #[case] symbol_kind: SymbolKind,
    #[with(symbol_name, symbol_kind)] module_symbol: ModuleSymbolFixture,
) {
    let ModuleSymbolFixture { mut table, symbol: first } = module_symbol;
    let second = fixtures::make_symbol_in_scope(symbol_name, symbol_kind, 2, first.scope_id);

    assert!(table.define_symbol(symbol_name.to_string(), first).is_ok());
    assert!(table.define_symbol(symbol_name.to_string(), second).is_err());
}

#[rstest::rstest]
#[case::module_scope_cannot_be_exited(None)]
fn rejects_exiting_module_scope(
    #[from(symbol_table)] mut table: SymbolTable,
    #[case] expected: Option<ScopeId>,
) {
    assert_eq!(table.exit_scope(), expected);
}

#[rstest::rstest]
#[case::missing_symbol_is_not_found("missing")]
fn rejects_missing_symbol_lookup(
    #[from(symbol_table)] table: SymbolTable,
    #[case] symbol_name: &'static str,
) {
    assert!(table.lookup_symbol(symbol_name).is_none());
}

#[rstest::rstest]
#[case::local_symbol_is_hidden_after_exiting_scope("local_var", false)]
#[case::global_symbol_remains_visible_after_exiting_scope("global_var", true)]
fn resolves_symbol_after_scope_exit(
    #[with(TableScenario::GlobalAndLocal)]
    #[from(symbol_table)]
    mut table: SymbolTable,
    #[case] symbol_name: &'static str,
    #[case] expected: bool,
) {
    let _ = table.exit_scope();

    assert_eq!(table.lookup_in_scope_chain(symbol_name).is_some(), expected);
}

#[rstest::rstest]
#[case::defined_symbol_is_found("value", SymbolKind::Variable)]
fn resolves_symbol_in_current_scope(
    #[case] symbol_name: &'static str,
    #[case] symbol_kind: SymbolKind,
    #[with(symbol_name, symbol_kind)] module_symbol: ModuleSymbolFixture,
) {
    let ModuleSymbolFixture { mut table, symbol } = module_symbol;

    table.define_symbol(symbol_name.to_string(), symbol).expect("symbol definition should succeed");

    let found = table.lookup_symbol(symbol_name);

    assert!(found.is_some());

    let symbol = found.expect("symbol should exist");

    assert_eq!(symbol.name, symbol_name);
    assert_eq!(symbol.kind, symbol_kind);
}

#[rstest::rstest]
#[case::global_symbol_is_visible_in_nested_scope("global_var")]
#[case::local_symbol_is_visible_in_nested_scope("local_var")]
fn resolves_symbol_through_scope_chain(
    #[with(TableScenario::GlobalAndLocal)]
    #[from(symbol_table)]
    table: SymbolTable,
    #[case] symbol_name: &'static str,
) {
    assert!(table.lookup_in_scope_chain(symbol_name).is_some());
}

#[rstest::rstest]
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
    let mut symbol =
        fixtures::make_symbol_in_scope("value", SymbolKind::Variable, 1, ScopeId::new(0));

    assert!(!predicate(&symbol));

    update(&mut symbol);

    assert!(predicate(&symbol));
}
