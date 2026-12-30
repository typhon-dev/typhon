//! Module scopes, symbol definitions and nested tables for symbol-table tests.

use typhon_analyzer::symbol::{ScopeId, ScopeKind, Symbol, SymbolKind, SymbolTable};
use typhon_ast::node::NodeId;
use typhon_source::types::Span;

#[derive(Clone, Copy, Debug)]
pub(crate) enum SymbolFlag {
    Defined,
    Mutable,
    Used,
}

impl SymbolFlag {
    pub(crate) fn enable(self, symbol: &mut Symbol) {
        match self {
            Self::Defined => symbol.mark_defined(),
            Self::Mutable => symbol.set_mutable(true),
            Self::Used => symbol.mark_used(),
        }
    }

    pub(crate) const fn is_enabled(self, symbol: &Symbol) -> bool {
        match self {
            Self::Defined => symbol.is_defined(),
            Self::Mutable => symbol.is_mutable(),
            Self::Used => symbol.is_used(),
        }
    }
}

pub(crate) enum TableScenario {
    Empty,
    GlobalAndLocal,
    Hierarchy,
}

pub(crate) struct ModuleSymbolFixture {
    pub(crate) symbol: Symbol,
    pub(crate) table: SymbolTable,
}

impl ModuleSymbolFixture {
    pub(crate) fn in_scope(
        name: &str,
        kind: SymbolKind,
        node_index: u32,
        scope: ScopeId,
    ) -> Symbol {
        Symbol::new(name.to_string(), kind, NodeId::new(node_index, 0), Span::new(0, 10), scope)
    }
}

pub(crate) struct ModuleTableFixture {
    pub(crate) module_scope: ScopeId,
    pub(crate) table: SymbolTable,
}

#[rstest::fixture]
pub(crate) fn module_symbol(
    #[default("value")] name: &str,
    #[default(SymbolKind::Variable)] kind: SymbolKind,
    module_table: ModuleTableFixture,
) -> ModuleSymbolFixture {
    let ModuleTableFixture { table, module_scope: scope } = module_table;
    let symbol = ModuleSymbolFixture::in_scope(name, kind, 1, scope);

    ModuleSymbolFixture { symbol, table }
}

#[rstest::fixture]
pub(crate) fn module_table(#[from(symbol_table)] table: SymbolTable) -> ModuleTableFixture {
    let module_scope = table.current_scope().expect("module scope should exist");

    ModuleTableFixture { module_scope, table }
}

#[rstest::fixture]
pub(crate) fn symbol_table(
    #[default(TableScenario::Empty)] scenario: TableScenario,
) -> SymbolTable {
    let mut table = SymbolTable::new();
    let module_scope = table.current_scope().expect("module scope should exist");

    match scenario {
        TableScenario::Empty => {}
        TableScenario::Hierarchy => {
            let class_scope = table.create_scope(ScopeKind::Class, Some(module_scope));
            let function_scope = table.create_scope(ScopeKind::Function, Some(class_scope));
            let _block_scope = table.create_scope(ScopeKind::Block, Some(function_scope));
        }
        TableScenario::GlobalAndLocal => {
            let mut module_symbol =
                ModuleSymbolFixture::in_scope("global_var", SymbolKind::Variable, 1, module_scope);

            module_symbol.set_global(true);
            table
                .define_symbol("global_var".to_string(), module_symbol)
                .expect("global symbol definition should succeed");

            let function_scope = table.create_scope(ScopeKind::Function, Some(module_scope));
            let local_symbol =
                ModuleSymbolFixture::in_scope("local_var", SymbolKind::Variable, 2, function_scope);

            table.enter_scope(function_scope);
            table
                .define_symbol("local_var".to_string(), local_symbol)
                .expect("local symbol definition should succeed");
        }
    }

    table
}
