//! Symbol table management for semantic analysis.
//!
//! This module provides the infrastructure for managing symbols, scopes, and name resolution
//! during semantic analysis. It includes:
//!
//! - [`Scope`]: Represents a lexical scope in the program
//! - [`Symbol`]: Represents a declared symbol (variable, function, class, etc.)
//! - [`SymbolTable`]: The main symbol table managing all scopes and symbols

mod builtins;
mod scope;
mod table;
mod types;

pub use builtins::BUILTINS;
pub use scope::{Scope, ScopeId, ScopeKind};
pub use table::SymbolTable;
pub use types::{Symbol, SymbolFlags, SymbolKind};
