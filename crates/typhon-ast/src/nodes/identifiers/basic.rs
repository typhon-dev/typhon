//! Basic identifier node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeKind};
use crate::symbols::{Interner, SymbolID};

/// A unified identifier node in the AST.
///
/// Represents any identifier in the source code. Naming convention information
/// (private, constant, mangled) is computed from the name string itself rather
/// than encoded in separate types.
///
/// # Examples
/// - Simple: `variable`, `function_name`
/// - Private: `_private_var`, `_internal_function`
/// - Constant: `MAX_SIZE`, `PI`, `DEFAULT_VALUE`
/// - Private constant: `_MAX_RETRY_COUNT`, `_DEFAULT_TIMEOUT`
/// - Mangled: `__dunder__`, `__special_method__`
#[derive(Copy, Debug, Clone)]
pub struct BasicIdent {
    /// The ID of the interned identifier name
    pub name: SymbolID,
}

impl BasicIdent {
    /// Creates a new identifier.
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self { name }
    }

    /// Returns true if this is a constant identifier (all uppercase with optional underscores).
    #[must_use]
    pub fn is_const_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_const_name)
    }

    /// Returns true if this is a dunder/magic method (starts and ends with `__`).
    ///
    /// Examples: `__init__`, `__repr__`, `__add__`
    #[must_use]
    pub fn is_dunder_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_dunder_name)
    }

    /// Returns true if this is a mangled identifier (starts with `__` but doesn't end with `__`).
    ///
    /// Names starting with `__` (but not ending with `__`) trigger name mangling
    /// in class contexts, becoming `_ClassName__attribute`.
    #[must_use]
    pub fn is_mangled_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_mangled_name)
    }

    /// Returns true if this is a private identifier (starts with single underscore).
    #[must_use]
    pub fn is_private_with(&self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_private_name)
    }

    /// Returns true if this is a private constant (private + constant naming).
    #[must_use]
    pub fn is_private_const_with(&self, interner: &Interner) -> bool {
        self.is_private_with(interner) && self.is_const_with(interner)
    }
}

impl ASTNode for BasicIdent {
    fn kind(&self) -> NodeKind {
        NodeKind::Identifier
    }
}

impl_visitable!(BasicIdent, visit_basic_ident);

impl fmt::Display for BasicIdent {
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
