//! Module scopes, symbol definitions and nested tables for symbol-table tests.

use typhon_analyzer::symbol::{ScopeID, ScopeKind, Symbol, SymbolKind, SymbolTable};
use typhon_ast::node::NodeID;
use typhon_source::types::Span;

pub(crate) fn make_symbol_in_scope(
    name: &str,
    kind: SymbolKind,
    node_index: u32,
    scope: ScopeID,
) -> Symbol {
    Symbol::new(name.to_string(), kind, NodeID::new(node_index, 0), Span::new(0, 10), scope)
}

#[rstest::fixture]
pub(crate) fn module_symbol(
    #[default("value")] name: &str,
    #[default(SymbolKind::Variable)] kind: SymbolKind,
    module_table: (SymbolTable, ScopeID),
) -> (SymbolTable, Symbol) {
    let (table, scope) = module_table;
    let symbol = make_symbol_in_scope(name, kind, 1, scope);

    (table, symbol)
}

#[rstest::fixture]
pub(crate) fn module_table(table: SymbolTable) -> (SymbolTable, ScopeID) {
    let module_scope = table.current_scope().expect("module scope should exist");

    (table, module_scope)
}

#[rstest::fixture]
pub(crate) fn scope_hierarchy_table(module_table: (SymbolTable, ScopeID)) -> SymbolTable {
    let (mut table, module_scope) = module_table;
    let class_scope = table.create_scope(ScopeKind::Class, Some(module_scope));
    let function_scope = table.create_scope(ScopeKind::Function, Some(class_scope));
    let _block_scope = table.create_scope(ScopeKind::Block, Some(function_scope));

    table
}

#[rstest::fixture]
pub(crate) fn table() -> SymbolTable {
    SymbolTable::new()
}

#[rstest::fixture]
pub(crate) fn table_with_global_and_local_symbols(
    module_table: (SymbolTable, ScopeID),
) -> SymbolTable {
    let (mut table, module_scope) = module_table;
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
