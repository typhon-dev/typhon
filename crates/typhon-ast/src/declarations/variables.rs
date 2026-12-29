//! Variable declaration node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Variable definition in the AST (e.g. `x: int = 5`).
#[derive(Copy, Debug, Clone)]
pub struct VariableDecl {
    /// Whether the variable is final (const)
    pub is_final: bool,
    /// Whether the variable is private
    pub is_private: bool,
    /// The ID of the interned variable name
    pub name: SymbolId,
    /// Optional type annotation
    pub type_annotation: Option<NodeId>,
    /// Optional initial value
    pub value: Option<NodeId>,
}

impl VariableDecl {
    /// Creates a new variable definition
    #[must_use]
    pub const fn new(name: SymbolId) -> Self {
        Self { is_final: false, is_private: false, name, type_annotation: None, value: None }
    }

    /// Marks this variable as final (const)
    #[must_use]
    pub const fn as_final(mut self) -> Self {
        self.is_final = true;

        self
    }

    /// Marks this variable as private
    #[must_use]
    pub const fn as_private(mut self) -> Self {
        self.is_private = true;

        self
    }

    /// Sets the type annotation of this variable
    #[must_use]
    pub const fn with_type(mut self, type_annotation: NodeId) -> Self {
        self.type_annotation = Some(type_annotation);

        self
    }

    /// Sets the initial value of this variable
    #[must_use]
    pub const fn with_value(mut self, value: NodeId) -> Self {
        self.value = Some(value);

        self
    }
}

impl AstNode for VariableDecl {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        if let Some(type_id) = self.type_annotation {
            children.push(type_id);
        }

        if let Some(value_id) = self.value {
            children.push(value_id);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }
}

impl fmt::Display for VariableDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let prefix = if self.is_final { "const " } else { "" };

        write!(formatter, "{}{}", prefix, self.name)?;

        if self.type_annotation.is_some() {
            write!(formatter, ": <type>")?;
        }

        if self.value.is_some() {
            write!(formatter, " = <value>")?;
        }

        Ok(())
    }
}
