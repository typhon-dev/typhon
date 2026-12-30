//! Symbol resolution using the analyzer's symbol table.
//!
//! This module handles name resolution and symbol lookups during MIR lowering.

use typhon_analyzer::symbol::{Symbol, SymbolKind, SymbolTable};

/// Classification of a name's scope and binding.
///
/// Used to determine the correct MIR instruction for variable access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameClassification {
    /// A built-in function or constant (e.g., `len`, `True`)
    Builtin,
    /// A captured variable from an enclosing scope (closure)
    Captured,
    /// A global/module-level variable
    Global,
    /// A local variable in the current function
    Local,
}

/// Classifies a name based on symbol information.
///
/// Determines whether a name refers to a local, captured, global, or builtin variable.
///
/// ## Arguments
///
/// - `symbol` - The symbol information from the symbol table
/// - `in_closure` - Whether we're currently inside a closure
/// - `is_local` - Whether the name exists in the local variable map
///
/// ## Returns
///
/// Builtins take precedence over locals, then captures. Other resolved symbols are global.
#[must_use]
pub const fn classify_name(
    symbol: &Symbol,
    in_closure: bool,
    is_local: bool,
) -> NameClassification {
    if is_builtin(symbol) {
        NameClassification::Builtin
    } else if is_local {
        NameClassification::Local
    } else if in_closure {
        NameClassification::Captured
    } else {
        NameClassification::Global
    }
}

/// Checks if a symbol represents a builtin.
///
/// ## Arguments
///
/// - `symbol` - The symbol to check
///
/// ## Returns
///
/// `true` if the symbol is a builtin, `false` otherwise.
#[must_use]
pub const fn is_builtin(symbol: &Symbol) -> bool {
    matches!(symbol.kind, SymbolKind::Builtin)
}

/// Checks if a symbol represents a global variable.
///
/// ## Arguments
///
/// - `symbol` - The symbol to check
///
/// ## Returns
///
/// `true` if the symbol is global, `false` otherwise.
#[must_use]
pub const fn is_global(symbol: &Symbol) -> bool {
    symbol.is_global()
}

/// Resolves a base class name to its type ID.
///
/// Looks up the class name in the symbol table and extracts its type ID.
///
/// ## Arguments
///
/// - `symbol_table` - The symbol table to query
/// - `name` - The base class name
///
/// ## Returns
///
/// The type ID of the base class if found, `None` otherwise.
#[must_use]
pub fn resolve_base_class(symbol_table: &SymbolTable, name: &str) -> Option<usize> {
    let symbol = symbol_table.lookup_in_scope_chain(name)?;

    symbol.type_id
}

/// Resolves a name to a symbol using the symbol table.
///
/// Looks up the name in the symbol table's scope chain and returns the symbol if found.
///
/// ## Arguments
///
/// - `symbol_table` - The symbol table to query
/// - `name` - The name to resolve
#[must_use]
pub fn resolve_name<'sym>(symbol_table: &'sym SymbolTable, name: &str) -> Option<&'sym Symbol> {
    symbol_table.lookup_in_scope_chain(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::symbol;

    #[rstest::rstest]
    fn test_classify_builtin(#[with("len", SymbolKind::Builtin)] symbol: Symbol) {
        assert_eq!(classify_name(&symbol, false, false), NameClassification::Builtin);
    }

    #[rstest::rstest]
    fn test_classify_captured(symbol: Symbol) {
        assert_eq!(classify_name(&symbol, true, false), NameClassification::Captured);
    }

    #[rstest::rstest]
    fn test_classify_global(mut symbol: Symbol) {
        symbol.set_global(true);

        assert_eq!(classify_name(&symbol, false, false), NameClassification::Global);
    }

    #[rstest::rstest]
    fn test_classify_local(symbol: Symbol) {
        assert_eq!(classify_name(&symbol, false, true), NameClassification::Local);
    }

    #[rstest::rstest]
    fn test_is_builtin(
        #[from(symbol)]
        #[with("len", SymbolKind::Builtin)]
        builtin: Symbol,
        #[from(symbol)] variable: Symbol,
    ) {
        assert!(is_builtin(&builtin));
        assert!(!is_builtin(&variable));
    }

    #[rstest::rstest]
    fn test_is_global(mut symbol: Symbol) {
        assert!(!is_global(&symbol));

        symbol.set_global(true);

        assert!(is_global(&symbol));
    }
}
