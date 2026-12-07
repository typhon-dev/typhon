//! Type annotation node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Literal type (e.g. `Literal["red", "green", "blue"]`)
#[derive(Debug, Clone)]
pub struct LiteralType {
    /// The IDs of the literal values
    pub value_ids: Vec<NodeID>,
}

impl LiteralType {
    /// Creates a new literal type
    #[must_use]
    pub const fn new(value_ids: Vec<NodeID>) -> Self {
        Self { value_ids }
    }
}

impl ASTNode for LiteralType {
    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }

    fn children(&self) -> Vec<NodeID> {
        self.value_ids.clone()
    }
}

impl_visitable!(LiteralType, visit_literal_type);

impl fmt::Display for LiteralType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LiteralType")
    }
}
