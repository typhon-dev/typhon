//! Class declaration node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Class definition in the AST (e.g. `class Name[(bases])]: body`).
#[derive(Debug, Clone)]
pub struct ClassDecl {
    /// The base classes (if any)
    pub bases: Vec<NodeId>,
    /// The class body statements (methods, class variables, etc.)
    pub body: Vec<NodeId>,
    /// Optional class decorators
    pub decorators: Vec<NodeId>,
    /// The ID of the interned class name
    pub name: SymbolId,
}

impl ClassDecl {
    /// Creates a new class definition
    #[must_use]
    pub const fn new(name: SymbolId, bases: Vec<NodeId>, body: Vec<NodeId>) -> Self {
        Self { bases, body, decorators: vec![], name }
    }

    /// Adds decorators to this class
    #[must_use]
    pub fn with_decorators(mut self, decorators: Vec<NodeId>) -> Self {
        self.decorators = decorators;

        self
    }
}

impl AstNode for ClassDecl {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        children.extend(&self.decorators);
        children.extend(&self.bases);
        children.extend(&self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Declaration
    }
}

impl fmt::Display for ClassDecl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "class {}(...)", self.name)
    }
}
