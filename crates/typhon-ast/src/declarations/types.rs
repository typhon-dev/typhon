//! Type declaration node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Type definition in the AST (e.g. `type Alias = OriginalType`).
#[derive(Copy, Debug, Clone)]
pub struct TypeDecl {
    /// The ID of the interned type alias name
    pub name: SymbolId,
    /// The original type expression
    pub original_type: NodeId,
}

impl TypeDecl {
    /// Creates a new type definition
    #[must_use]
    pub const fn new(name: SymbolId, original_type: NodeId) -> Self {
        Self { name, original_type }
    }
}

impl AstNode for TypeDecl {
    fn children(&self) -> Vec<NodeId> {
        vec![self.original_type]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }
}

impl fmt::Display for TypeDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "type {} = <type>", self.name)
    }
}
