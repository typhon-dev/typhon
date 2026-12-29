//! Type annotation node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Literal type (e.g. `Literal["red", "green", "blue"]`)
#[derive(Debug, Clone)]
pub struct LiteralType {
    /// The IDs of the literal values
    pub value_ids: Vec<NodeId>,
}

impl LiteralType {
    /// Creates a new literal type
    #[must_use]
    pub const fn new(value_ids: Vec<NodeId>) -> Self {
        Self { value_ids }
    }
}

impl AstNode for LiteralType {
    fn children(&self) -> Vec<NodeId> {
        self.value_ids.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }
}

impl fmt::Display for LiteralType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LiteralType")
    }
}
