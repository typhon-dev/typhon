//! Identifier node types
//!
//! This module provides identifier types used throughout the AST for names, variables,
//! parameters, and specialized identifier variants.

use std::fmt;

use super::{ASTNode, NodeID, NodeKind};
use crate::symbols::{Interner, SymbolID};

// ============================================================================
// Core Identifier Types
// ============================================================================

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
    pub const fn new(name: SymbolID) -> Self { Self { name } }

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
    fn kind(&self) -> NodeKind { NodeKind::Identifier }
}

impl_visitable!(BasicIdent, visit_basic_ident);

impl fmt::Display for BasicIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.name) }
}

/// A function or method parameter
///
/// Represents a function parameter with optional type annotation and default value.
/// This is kept separate from `BasicIdent` due to its unique structure with child nodes.
#[derive(Copy, Debug, Clone)]
pub struct ParameterIdent {
    /// The ID of the interned parameter name
    pub name: SymbolID,
    /// The type annotation node ID (if any)
    pub type_annotation: Option<NodeID>,
    /// The default value expression node ID (if any)
    pub default_value: Option<NodeID>,
}

impl ParameterIdent {
    /// Creates a new parameter.
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self { name, type_annotation: None, default_value: None }
    }

    /// Sets the type annotation of this parameter
    #[must_use]
    pub const fn with_type(mut self, type_annotation: NodeID) -> Self {
        self.type_annotation = Some(type_annotation);
        self
    }

    /// Sets the default value of this parameter
    #[must_use]
    pub const fn with_default(mut self, default_value: NodeID) -> Self {
        self.default_value = Some(default_value);
        self
    }
}

impl ASTNode for ParameterIdent {
    fn kind(&self) -> NodeKind { NodeKind::Identifier }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        // Add type annotation and default value if present
        if let Some(type_id) = self.type_annotation {
            children.push(type_id);
        }

        if let Some(default_id) = self.default_value {
            children.push(default_id);
        }

        children
    }
}

impl_visitable!(ParameterIdent, visit_parameter_ident);

impl fmt::Display for ParameterIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if self.type_annotation.is_some() {
            write!(f, ": <type>")?;
        }
        if self.default_value.is_some() {
            write!(f, " = <default>")?;
        }
        Ok(())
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

fn is_mangled_name(name: &str) -> bool { name.starts_with("__") && !name.ends_with("__") }

fn is_private_name(name: &str) -> bool { name.starts_with('_') && !name.starts_with("__") }
