//! Core expression node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Represents an await expression in the AST (e.g. `await coroutine()`).
#[derive(Debug, Clone, Copy)]
pub struct AwaitExpr {
    /// The expression being awaited
    pub value: NodeId,
}

impl AwaitExpr {
    /// Creates a new await expression
    #[must_use]
    pub const fn new(value: NodeId) -> Self {
        Self { value }
    }
}

impl AstNode for AwaitExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for AwaitExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Await")
    }
}

/// Represents a parenthesized grouping expression in the AST (e.g. `(expr)`).
///
/// This node explicitly represents grouping/parenthesization in the AST, which is important
/// for preserving the original syntax and for code formatting/generation tools.
#[derive(Debug, Clone, Copy)]
pub struct GroupingExpr {
    /// The expression inside the parentheses
    pub expression: NodeId,
}

impl GroupingExpr {
    /// Creates a new grouping expression
    #[must_use]
    pub const fn new(expression: NodeId) -> Self {
        Self { expression }
    }
}

impl AstNode for GroupingExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.expression]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for GroupingExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Grouping")
    }
}

/// Represents a lambda expression in the AST (e.g. `lambda x, y: x + y`).
#[derive(Debug, Clone)]
pub struct LambdaExpr {
    /// The body expression of the lambda
    pub body: NodeId,
    /// The parameters of the lambda
    pub parameters: Vec<NodeId>,
}

impl LambdaExpr {
    /// Creates a new lambda expression
    #[must_use]
    pub const fn new(parameters: Vec<NodeId>, body: NodeId) -> Self {
        Self { body, parameters }
    }
}

impl AstNode for LambdaExpr {
    fn children(&self) -> Vec<NodeId> {
        let mut children = self.parameters.clone();

        children.push(self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for LambdaExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Lambda(params: {})", self.parameters.len())
    }
}

/// Represents a starred expression in the AST (e.g. `*args`).
///
/// Starred expressions are used in multiple contexts:
/// - Function call arguments: `func(*args)`
/// - Unpacking in assignments: `a, *rest = values`
/// - List/set literals: `[1, *other_list, 3]`
#[derive(Debug, Clone, Copy)]
pub struct StarredExpr {
    /// The expression being starred
    pub value: NodeId,
}

impl StarredExpr {
    /// Creates a new starred expression
    #[must_use]
    pub const fn new(value: NodeId) -> Self {
        Self { value }
    }
}

impl AstNode for StarredExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for StarredExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Starred")
    }
}
