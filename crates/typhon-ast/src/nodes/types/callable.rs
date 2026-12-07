//! Type annotation node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Callable type (e.g. `Callable[[int, str], bool]`)
///
/// This type wraps the functionality of `FunctionType` but uses the
/// appropriate visitor method for callable types.
#[derive(Debug, Clone)]
pub struct CallableType {
    /// The IDs of the parameter types
    pub param_ids: Vec<NodeID>,
    /// The ID of the return type
    pub return_type_id: NodeID,
}

impl CallableType {
    /// Creates a new callable type
    #[must_use]
    pub const fn new(param_ids: Vec<NodeID>, return_type_id: NodeID) -> Self {
        Self { param_ids, return_type_id }
    }
}

impl ASTNode for CallableType {
    fn kind(&self) -> NodeKind {
        NodeKind::Type
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = self.param_ids.clone();
        children.push(self.return_type_id);
        children
    }
}

impl_visitable!(CallableType, visit_callable_type);

impl fmt::Display for CallableType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "CallableType")
    }
}
