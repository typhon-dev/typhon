//! Type annotation node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Generic type (e.g. `List[int]`)
#[derive(Debug, Clone)]
pub struct GenericType {
    /// The IDs of the type arguments
    pub arg_ids: Vec<NodeID>,
    /// The ID of the base type
    pub base_id: NodeID,
}

impl GenericType {
    /// Creates a new generic type
    #[must_use]
    pub const fn new(base_id: NodeID, arg_ids: Vec<NodeID>) -> Self {
        Self { arg_ids, base_id }
    }
}

impl ASTNode for GenericType {
    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();
        children.push(self.base_id);
        children.extend(&self.arg_ids);
        children
    }
}

impl fmt::Display for GenericType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "GenericType")
    }
}
