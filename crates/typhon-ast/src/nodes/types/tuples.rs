//! Type annotation node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Tuple type (e.g. `tuple[int, str, float]`)
#[derive(Debug, Clone)]
pub struct TupleType {
    /// The IDs of the element types
    pub element_type_ids: Vec<NodeID>,
}

impl TupleType {
    /// Creates a new tuple type
    #[must_use]
    pub const fn new(element_type_ids: Vec<NodeID>) -> Self {
        Self { element_type_ids }
    }
}

impl ASTNode for TupleType {
    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }

    fn children(&self) -> Vec<NodeID> {
        self.element_type_ids.clone()
    }
}

impl_visitable!(TupleType, visit_tuple_type);

impl fmt::Display for TupleType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "TupleType")
    }
}
