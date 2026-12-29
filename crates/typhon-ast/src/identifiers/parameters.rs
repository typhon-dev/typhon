//! Parameter identifier node types.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

/// A function or method parameter
///
/// Represents a function parameter with optional type annotation and default value.
/// This is kept separate from `BasicIdent` due to its unique structure with child nodes.
#[derive(Copy, Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Parameter syntax records independent separator and variadic flags without changing its representation"
)]
pub struct ParameterIdent {
    /// The default value expression node ID (if any)
    pub default_value: Option<NodeID>,
    /// Whether this parameter appears after a keyword-only `*` separator.
    pub keyword_only: bool,
    /// The ID of the interned parameter name
    pub name: SymbolID,
    /// Whether this parameter appears before a positional-only `/` separator.
    pub positional_only: bool,
    /// The type annotation node ID (if any)
    pub type_annotation: Option<NodeID>,
    /// Whether this parameter captures remaining keyword arguments with `**name`.
    pub var_keyword: bool,
    /// Whether this parameter captures remaining positional arguments with `*name`.
    pub var_positional: bool,
}

impl ParameterIdent {
    /// Creates a new parameter.
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self {
            default_value: None,
            keyword_only: false,
            name,
            positional_only: false,
            type_annotation: None,
            var_keyword: false,
            var_positional: false,
        }
    }

    /// Marks this parameter as keyword-only.
    #[must_use]
    pub const fn as_keyword_only(mut self) -> Self {
        self.keyword_only = true;
        self.positional_only = false;

        self
    }

    /// Marks this parameter as positional-only.
    #[must_use]
    pub const fn as_positional_only(mut self) -> Self {
        self.keyword_only = false;
        self.positional_only = true;

        self
    }

    /// Sets the default value of this parameter
    #[must_use]
    pub const fn with_default(mut self, default_value: NodeID) -> Self {
        self.default_value = Some(default_value);

        self
    }

    /// Sets the type annotation of this parameter
    #[must_use]
    pub const fn with_type(mut self, type_annotation: NodeID) -> Self {
        self.type_annotation = Some(type_annotation);

        self
    }
}

impl ASTNode for ParameterIdent {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![];

        // Add type annotation and default value if present
        if let Some(type_id) = self.type_annotation {
            children.push(type_id);
        }

        if let Some(default_id) = self.default_value {
            children.push(default_id);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Identifier
    }
}

impl fmt::Display for ParameterIdent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.positional_only {
            write!(formatter, "positional-only ")?;
        } else if self.keyword_only {
            write!(formatter, "keyword-only ")?;
        }

        write!(formatter, "{}", self.name)?;

        if self.type_annotation.is_some() {
            write!(formatter, ": <type>")?;
        }

        if self.default_value.is_some() {
            write!(formatter, " = <default>")?;
        }

        Ok(())
    }
}
