//! Type annotation node types.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};

/// Union type (e.g. `int | str`)
#[derive(Debug, Clone)]
pub struct UnionType {
    /// The IDs of the types in the union
    pub type_ids: Vec<NodeID>,
}

impl UnionType {
    /// Creates a new union type
    #[must_use]
    pub const fn new(type_ids: Vec<NodeID>) -> Self {
        Self { type_ids }
    }
}

impl ASTNode for UnionType {
    fn children(&self) -> Vec<NodeID> {
        self.type_ids.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }
}

impl fmt::Display for UnionType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "UnionType")
    }
}
