//! Variable expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeKind};
use crate::symbols::{Interner, SymbolID};

// ============================================================================
// Variable Expressions
// ============================================================================

/// A variable reference in an expression
///
/// Represents a reference to a variable in an expression context.
/// This is kept separate from `BasicIdent` because it has a different `NodeKind`
/// (`Expression` instead of `Identifier`) to distinguish usage context.
#[derive(Copy, Debug, Clone)]
pub struct VariableExpr {
    /// The ID of the interned variable name
    pub name: SymbolID,
}

impl VariableExpr {
    /// Creates a new variable reference
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self { name }
    }

    /// Returns true if this is a private variable (starts with single underscore).
    #[must_use]
    pub fn is_private_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_private_name)
    }

    /// Returns true if this is a constant variable (all uppercase with optional underscores).
    #[must_use]
    pub fn is_const_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_const_name)
    }

    /// Returns true if this is a mangled variable (starts with `__` but doesn't end with `__`).
    #[must_use]
    pub fn is_mangled_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_mangled_name)
    }

    /// Returns true if this is a dunder/magic method reference (starts and ends with `__`).
    #[must_use]
    pub fn is_dunder_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_dunder_name)
    }
}

impl ASTNode for VariableExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl_visitable!(VariableExpr, visit_variable_expr);

impl fmt::Display for VariableExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}

fn is_const_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|c| c.is_uppercase() || c == '_' || c.is_numeric())
        && name.chars().any(char::is_alphabetic)
}

fn is_dunder_name(name: &str) -> bool {
    name.starts_with("__") && name.ends_with("__") && name.len() > 4
}

fn is_mangled_name(name: &str) -> bool {
    name.starts_with("__") && !name.ends_with("__")
}

fn is_private_name(name: &str) -> bool {
    name.starts_with('_') && !name.starts_with("__")
}
