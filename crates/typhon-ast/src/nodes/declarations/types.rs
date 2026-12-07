//! Type declaration node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// TypeDef
// ============================================================================

/// Type definition in the AST (e.g. `type Alias = OriginalType`).
#[derive(Copy, Debug, Clone)]
pub struct TypeDecl {
    /// The ID of the interned type alias name
    pub name: SymbolID,
    /// The original type expression
    pub original_type: NodeID,
}

impl TypeDecl {
    /// Creates a new type definition
    #[must_use]
    pub const fn new(name: SymbolID, original_type: NodeID) -> Self {
        Self { name, original_type }
    }
}

impl ASTNode for TypeDecl {
    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.original_type]
    }
}

impl_visitable!(TypeDecl, visit_type_decl);

impl fmt::Display for TypeDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "type {} = <type>", self.name)
    }
}
