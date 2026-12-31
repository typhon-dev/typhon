//! Call expression node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Represents a function call argument in the AST (e.g. `name=value`).
#[derive(Copy, Debug, Clone)]
pub struct ArgumentExpr {
    /// The ID of the interned argument name (if keyword argument)
    pub name: SymbolId,
    /// The argument value
    pub value: NodeId,
}

impl ArgumentExpr {
    /// Creates a new function call argument
    #[must_use]
    pub const fn new(name: SymbolId, value: NodeId) -> Self {
        Self { name, value }
    }
}

impl AstNode for ArgumentExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for ArgumentExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Argument({})", self.name)
    }
}

/// Represents a function call in the AST (e.g. `func(a, b)`).
#[derive(Debug, Clone)]
pub struct CallExpr {
    /// Positional arguments, including `StarredExpr` for `*items`.
    pub args: Vec<NodeId>,
    /// The function being called (expression)
    pub func: NodeId,
    /// Named `ArgumentExpr` entries and `StarredExpr` entries for `**mapping`.
    pub keywords: Vec<NodeId>,
}

impl CallExpr {
    /// Creates a new function call
    #[must_use]
    pub const fn new(func: NodeId, args: Vec<NodeId>, keywords: Vec<NodeId>) -> Self {
        Self { args, func, keywords }
    }
}

impl AstNode for CallExpr {
    fn children(&self) -> Vec<NodeId> {
        let mut children = Vec::with_capacity(1 + self.args.len() + self.keywords.len());

        children.push(self.func);
        children.extend(&self.args);
        children.extend(&self.keywords);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for CallExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Call(args: {}, keywords: {})", self.args.len(), self.keywords.len())
    }
}
