//! Core expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Await Expressions
// ============================================================================

/// Represents an await expression in the AST (e.g. `await coroutine()`).
#[derive(Debug, Clone, Copy)]
pub struct AwaitExpr {
    /// The expression being awaited
    pub value: NodeID,
}

impl AwaitExpr {
    /// Creates a new await expression
    #[must_use]
    pub const fn new(value: NodeID) -> Self {
        Self { value }
    }
}

impl ASTNode for AwaitExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
    }
}

impl_visitable!(AwaitExpr, visit_await_expr);

impl fmt::Display for AwaitExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Await")
    }
}

// ============================================================================
// Grouping Expressions
// ============================================================================

/// Represents a parenthesized grouping expression in the AST (e.g. `(expr)`).
///
/// This node explicitly represents grouping/parenthesization in the AST, which is important
/// for preserving the original syntax and for code formatting/generation tools.
#[derive(Debug, Clone, Copy)]
pub struct GroupingExpr {
    /// The expression inside the parentheses
    pub expression: NodeID,
}

impl GroupingExpr {
    /// Creates a new grouping expression
    #[must_use]
    pub const fn new(expression: NodeID) -> Self {
        Self { expression }
    }
}

impl ASTNode for GroupingExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.expression]
    }
}

impl_visitable!(GroupingExpr, visit_grouping_expr);

impl fmt::Display for GroupingExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Grouping")
    }
}

// ============================================================================
// Lambda Expressions
// ============================================================================

/// Represents a lambda expression in the AST (e.g. `lambda x, y: x + y`).
#[derive(Debug, Clone)]
pub struct LambdaExpr {
    /// The parameters of the lambda
    pub parameters: Vec<NodeID>,
    /// The body expression of the lambda
    pub body: NodeID,
}

impl LambdaExpr {
    /// Creates a new lambda expression
    #[must_use]
    pub const fn new(parameters: Vec<NodeID>, body: NodeID) -> Self {
        Self { parameters, body }
    }
}

impl ASTNode for LambdaExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = self.parameters.clone();
        children.push(self.body);
        children
    }
}

impl_visitable!(LambdaExpr, visit_lambda_expr);

impl fmt::Display for LambdaExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Lambda(params: {})", self.parameters.len())
    }
}

// ============================================================================
// Starred Expressions
// ============================================================================

/// Represents a starred expression in the AST (e.g. `*args`).
///
/// Starred expressions are used in multiple contexts:
/// - Function call arguments: `func(*args)`
/// - Unpacking in assignments: `a, *rest = values`
/// - List/set literals: `[1, *other_list, 3]`
#[derive(Debug, Clone, Copy)]
pub struct StarredExpr {
    /// The expression being starred
    pub value: NodeID,
}

impl StarredExpr {
    /// Creates a new starred expression
    #[must_use]
    pub const fn new(value: NodeID) -> Self {
        Self { value }
    }
}

impl ASTNode for StarredExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
    }
}

impl_visitable!(StarredExpr, visit_starred_expr);

impl fmt::Display for StarredExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Starred")
    }
}
