//! Analyzer symbols and scope tables for MIR name resolution.

use typhon_analyzer::symbol::{ScopeID, Symbol, SymbolKind, SymbolTable};
use typhon_ast::node::NodeID;
use typhon_source::types::Span;

/// A symbol in the root scope, defaulting to the variable `x`.
#[rstest::fixture]
pub fn symbol(
    #[default("x")] name: &str,
    #[default(SymbolKind::Variable)] kind: SymbolKind,
) -> Symbol {
    Symbol::new(name.to_string(), kind, NodeID::placeholder(), Span::default(), ScopeID::new(0))
}

/// A fresh table with the analyzer's builtins and no user declarations.
#[rstest::fixture]
pub fn table() -> SymbolTable {
    SymbolTable::new()
}
