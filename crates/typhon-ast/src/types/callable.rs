//! Type annotation node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Callable type (e.g. `Callable[[int, str], bool]`)
///
/// This type wraps the functionality of `FunctionType` but uses the
/// appropriate visitor method for callable types.
#[derive(Debug, Clone)]
pub struct CallableType {
    /// The IDs of the parameter types
    pub param_ids: Vec<NodeId>,
    /// The ID of the return type
    pub return_type_id: NodeId,
}

impl CallableType {
    /// Creates a new callable type
    #[must_use]
    pub const fn new(param_ids: Vec<NodeId>, return_type_id: NodeId) -> Self {
        Self { param_ids, return_type_id }
    }
}

impl AstNode for CallableType {
    fn children(&self) -> Vec<NodeId> {
        let mut children = self.param_ids.clone();

        children.push(self.return_type_id);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }
}

impl fmt::Display for CallableType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "CallableType")
    }
}
