//! Module node type.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

/// Module node in the AST
///
/// Represents an entire source file with its statements.
#[derive(Debug, Clone)]
pub struct Module {
    /// The ID of the interned module name
    pub name: SymbolID,
    /// The statements in the module
    pub statements: Vec<NodeID>,
}

impl Module {
    /// Creates a new module
    #[must_use]
    pub const fn new(name: SymbolID, statements: Vec<NodeID>) -> Self {
        Self { name, statements }
    }
}

impl ASTNode for Module {
    fn kind(&self) -> NodeKind {
        NodeKind::Module
    }

    fn children(&self) -> Vec<NodeID> {
        self.statements.clone()
    }
}

impl_visitable!(Module, visit_module);

impl fmt::Display for Module {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Module({})", self.name)
    }
}
