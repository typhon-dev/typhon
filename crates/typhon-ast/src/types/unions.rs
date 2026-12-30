//! Type annotation node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Union type (e.g. `int | str`)
#[derive(Debug, Clone)]
pub struct UnionType {
    /// The IDs of the types in the union
    pub type_ids: Vec<NodeId>,
}

impl UnionType {
    /// Creates a new union type
    #[must_use]
    pub const fn new(type_ids: Vec<NodeId>) -> Self {
        Self { type_ids }
    }
}

impl AstNode for UnionType {
    fn children(&self) -> Vec<NodeId> {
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
