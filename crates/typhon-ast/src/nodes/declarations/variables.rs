//! Variable declaration node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// VariableDecl
// ============================================================================

/// Variable definition in the AST (e.g. `x: int = 5`).
#[derive(Copy, Debug, Clone)]
pub struct VariableDecl {
    /// The ID of the interned variable name
    pub name: SymbolID,
    /// Optional type annotation
    pub type_annotation: Option<NodeID>,
    /// Optional initial value
    pub value: Option<NodeID>,
    /// Whether the variable is final (const)
    pub is_final: bool,
    /// Whether the variable is private
    pub is_private: bool,
}

impl VariableDecl {
    /// Creates a new variable definition
    #[must_use]
    pub const fn new(name: SymbolID) -> Self {
        Self { name, type_annotation: None, value: None, is_private: false, is_final: false }
    }

    /// Sets the type annotation of this variable
    #[must_use]
    pub const fn with_type(mut self, type_annotation: NodeID) -> Self {
        self.type_annotation = Some(type_annotation);
        self
    }

    /// Sets the initial value of this variable
    #[must_use]
    pub const fn with_value(mut self, value: NodeID) -> Self {
        self.value = Some(value);
        self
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
}

impl ASTNode for VariableDecl {
    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();
        if let Some(type_id) = self.type_annotation {
            children.push(type_id);
        }
        if let Some(value_id) = self.value {
            children.push(value_id);
        }
        children
    }
}

impl_visitable!(VariableDecl, visit_variable_decl);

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
