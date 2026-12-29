//! Type annotation node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Generic type (e.g. `List[int]`)
#[derive(Debug, Clone)]
pub struct GenericType {
    /// The IDs of the type arguments
    pub arg_ids: Vec<NodeId>,
    /// The ID of the base type
    pub base_id: NodeId,
}

impl GenericType {
    /// Creates a new generic type
    #[must_use]
    pub const fn new(base_id: NodeId, arg_ids: Vec<NodeId>) -> Self {
        Self { arg_ids, base_id }
    }
}

impl AstNode for GenericType {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        children.push(self.base_id);
        children.extend(&self.arg_ids);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }
}

impl fmt::Display for GenericType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "GenericType")
    }
}
