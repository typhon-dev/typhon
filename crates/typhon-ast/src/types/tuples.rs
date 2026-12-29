//! Type annotation node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Tuple type (e.g. `tuple[int, str, float]`)
#[derive(Debug, Clone)]
pub struct TupleType {
    /// The IDs of the element types
    pub element_type_ids: Vec<NodeId>,
}

impl TupleType {
    /// Creates a new tuple type
    #[must_use]
    pub const fn new(element_type_ids: Vec<NodeId>) -> Self {
        Self { element_type_ids }
    }
}

impl AstNode for TupleType {
    fn children(&self) -> Vec<NodeId> {
        self.element_type_ids.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }
}

impl fmt::Display for TupleType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TupleType")
    }
}
