//! Class declaration node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

/// Class definition in the AST (e.g. `class Name[(bases])]: body`).
#[derive(Debug, Clone)]
pub struct ClassDecl {
    /// The base classes (if any)
    pub bases: Vec<NodeID>,
    /// The class body statements (methods, class variables, etc.)
    pub body: Vec<NodeID>,
    /// Optional class decorators
    pub decorators: Vec<NodeID>,
    /// The ID of the interned class name
    pub name: SymbolID,
}

impl ClassDecl {
    /// Creates a new class definition
    #[must_use]
    pub const fn new(name: SymbolID, bases: Vec<NodeID>, body: Vec<NodeID>) -> Self {
        Self { bases, body, decorators: vec![], name }
    }

    /// Adds decorators to this class
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeID>) -> Self {
        self.decorators = decorators;
        self
    }
}

impl ASTNode for ClassDecl {
    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();

        children.extend(&self.decorators);
        children.extend(&self.bases);
        children.extend(&self.body);

        children
    }
}

impl fmt::Display for ClassDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "class {}(...)", self.name)
    }
}
