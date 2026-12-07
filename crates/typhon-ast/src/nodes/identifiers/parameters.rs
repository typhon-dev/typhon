//! Parameter identifier node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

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
    fn kind(&self) -> NodeKind {
        NodeKind::Identifier
    }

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
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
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
