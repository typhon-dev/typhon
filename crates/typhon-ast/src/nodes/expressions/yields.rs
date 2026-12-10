//! Yield expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Represents a yield expression in the AST (e.g. `yield value`).
///
/// Yield expressions are used in generator functions to produce values
/// one at a time, allowing the function to be paused and resumed.
#[derive(Debug, Clone, Copy)]
pub struct YieldExpr {
    /// The value being yielded (optional - can be None for bare `yield`)
    pub value: Option<NodeID>,
}

impl YieldExpr {
    /// Creates a new yield expression
    #[must_use]
    pub const fn new(value: Option<NodeID>) -> Self {
        Self { value }
    }
}

impl ASTNode for YieldExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        self.value.map_or_else(Vec::new, |v| vec![v])
    }
}

impl fmt::Display for YieldExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Yield")
    }
}

/// Represents a yield from expression in the AST (e.g. `yield from iterable`).
///
/// Yield from expressions delegate part of a generator's operations to another
/// generator, allowing for composition of generators.
#[derive(Debug, Clone, Copy)]
pub struct YieldFromExpr {
    /// The iterable being yielded from
    pub value: NodeID,
}

impl YieldFromExpr {
    /// Creates a new yield from expression
    #[must_use]
    pub const fn new(value: NodeID) -> Self {
        Self { value }
    }
}

impl ASTNode for YieldFromExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
    }
}

impl fmt::Display for YieldFromExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "YieldFrom")
    }
}
