//! Module node type.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Module node in the AST
///
/// Represents an entire source file with its statements.
#[derive(Debug, Clone)]
pub struct Module {
    /// The ID of the interned module name
    pub name: SymbolId,
    /// The statements in the module
    pub statements: Vec<NodeId>,
}

impl Module {
    /// Creates a new module
    #[must_use]
    pub const fn new(name: SymbolId, statements: Vec<NodeId>) -> Self {
        Self { name, statements }
    }
}

impl AstNode for Module {
    fn children(&self) -> Vec<NodeId> {
        self.statements.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Module
    }
}

impl fmt::Display for Module {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Module({})", self.name)
    }
}
