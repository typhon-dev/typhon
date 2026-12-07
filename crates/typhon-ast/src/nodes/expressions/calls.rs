//! Call expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// Function Call Arguments
// ============================================================================

/// Represents a function call argument in the AST (e.g. `name=value`).
#[derive(Copy, Debug, Clone)]
pub struct ArgumentExpr {
    /// The ID of the interned argument name (if keyword argument)
    pub name: SymbolID,
    /// The argument value
    pub value: NodeID,
}

impl ArgumentExpr {
    /// Creates a new function call argument
    #[must_use]
    pub const fn new(name: SymbolID, value: NodeID) -> Self {
        Self { name, value }
    }
}

impl ASTNode for ArgumentExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
    }
}

impl_visitable!(ArgumentExpr, visit_argument_expr);

impl fmt::Display for ArgumentExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Argument({})", self.name)
    }
}

// ============================================================================
// Function Calls
// ============================================================================

/// Represents a function call in the AST (e.g. `func(a, b)`).
#[derive(Debug, Clone)]
pub struct CallExpr {
    /// The function being called (expression)
    pub func: NodeID,
    /// The arguments passed to the function
    pub args: Vec<NodeID>,
    /// The keyword arguments passed to the function
    pub keywords: Vec<NodeID>,
}

impl CallExpr {
    /// Creates a new function call
    #[must_use]
    pub const fn new(func: NodeID, args: Vec<NodeID>, keywords: Vec<NodeID>) -> Self {
        Self { func, args, keywords }
    }
}

impl ASTNode for CallExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::with_capacity(1 + self.args.len() + self.keywords.len());
        children.push(self.func);
        children.extend(&self.args);
        children.extend(&self.keywords);
        children
    }
}

impl_visitable!(CallExpr, visit_call_expr);

impl fmt::Display for CallExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Call(args: {}, keywords: {})", self.args.len(), self.keywords.len())
    }
}
