//! Symbols for name resolution without running the analyzer.
use typhon_analyzer::symbol::{ScopeId, Symbol, SymbolKind};
use typhon_ast::node::NodeId;
use typhon_source::types::Span;

/// Create a binding in the root scope, defaulting to a variable named `x`.
#[rstest::fixture]
pub fn symbol(
    #[default("x")] name: &str,
    #[default(SymbolKind::Variable)] kind: SymbolKind,
) -> Symbol {
    Symbol::new(name.to_string(), kind, NodeId::placeholder(), Span::default(), ScopeId::new(0))
}
