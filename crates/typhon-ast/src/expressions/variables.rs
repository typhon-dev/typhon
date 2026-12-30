//! Variable expression node types.

use std::fmt;

use crate::identifiers::BasicIdent;
use crate::node::{AstNode, NodeKind};
use crate::symbols::{Interner, SymbolId};

/// A variable reference in an expression
///
/// Represents a reference to a variable in an expression context.
/// This is kept separate from `BasicIdent` because it has a different `NodeKind`
/// (`Expression` instead of `Identifier`) to distinguish usage context.
#[derive(Copy, Debug, Clone)]
pub struct VariableExpr {
    /// The ID of the interned variable name
    pub name: SymbolId,
}

impl VariableExpr {
    /// Creates a new variable reference
    #[must_use]
    pub const fn new(name: SymbolId) -> Self {
        Self { name }
    }

    /// Checks the variable's spelling using [`BasicIdent::is_const_with`].
    #[must_use]
    pub fn is_const_with(self, interner: &Interner) -> bool {
        BasicIdent::new(self.name).is_const_with(interner)
    }

    /// Checks the variable's spelling using [`BasicIdent::is_dunder_with`].
    #[must_use]
    pub fn is_dunder_with(self, interner: &Interner) -> bool {
        BasicIdent::new(self.name).is_dunder_with(interner)
    }

    /// Checks the variable's spelling using [`BasicIdent::is_mangled_with`].
    #[must_use]
    pub fn is_mangled_with(self, interner: &Interner) -> bool {
        BasicIdent::new(self.name).is_mangled_with(interner)
    }

    /// Checks the variable's spelling using [`BasicIdent::is_private_with`].
    #[must_use]
    pub fn is_private_with(self, interner: &Interner) -> bool {
        BasicIdent::new(self.name).is_private_with(interner)
    }
}

impl AstNode for VariableExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for VariableExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}
