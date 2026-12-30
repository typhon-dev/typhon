//! Control flow statement node types for the AST.
//!
//! This module contains statement types that control program execution flow,
//! including loops (for, while, async for), conditionals (if/elif/else),
//! and flow control keywords (break, continue, return).

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Async for loop statement (e.g. `async for i in async_iterable: ...`).
#[derive(Debug, Clone)]
pub struct AsyncForStmt {
    /// The body of the loop
    pub body: Vec<NodeId>,
    /// The optional else body of the loop (executed when the loop completes normally)
    pub else_body: Option<Vec<NodeId>>,
    /// The async iterable being looped over
    pub iter: NodeId,
    /// The target being assigned to in each iteration
    pub target: NodeId,
}

impl AsyncForStmt {
    /// Creates a new async for loop statement
    #[must_use]
    pub const fn new(target: NodeId, iter: NodeId, body: Vec<NodeId>) -> Self {
        Self { body, else_body: None, iter, target }
    }

    /// Sets the else body of this async for loop statement
    #[must_use]
    pub fn with_else_body(mut self, else_body: Vec<NodeId>) -> Self {
        self.else_body = Some(else_body);

        self
    }
}

impl AstNode for AsyncForStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![self.target, self.iter];

        children.extend(&self.body);

        if let Some(else_body) = &self.else_body {
            children.extend(else_body);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AsyncForStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AsyncFor")
    }
}

/// Break statement (e.g. `break`).
#[derive(Clone, Copy, Debug, Default)]
pub struct BreakStmt;

impl BreakStmt {
    /// Creates a new break statement
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AstNode for BreakStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for BreakStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Break")
    }
}

/// Continue statement (e.g. `continue`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ContinueStmt;

impl ContinueStmt {
    /// Creates a new continue statement
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AstNode for ContinueStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for ContinueStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Continue")
    }
}

/// For loop statement (e.g. `for i in range(10): ...`).
#[derive(Debug, Clone)]
pub struct ForStmt {
    /// The body of the loop
    pub body: Vec<NodeId>,
    /// The optional else body of the loop (executed when the loop completes normally)
    pub else_body: Option<Vec<NodeId>>,
    /// The iterable being looped over
    pub iter: NodeId,
    /// The target being assigned to in each iteration
    pub target: NodeId,
}

impl ForStmt {
    /// Creates a new for loop statement
    #[must_use]
    pub const fn new(target: NodeId, iter: NodeId, body: Vec<NodeId>) -> Self {
        Self { body, else_body: None, iter, target }
    }

    /// Sets the else body of this for loop statement
    #[must_use]
    pub fn with_else_body(mut self, else_body: Vec<NodeId>) -> Self {
        self.else_body = Some(else_body);

        self
    }
}

impl AstNode for ForStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![self.target, self.iter];

        children.extend(&self.body);

        if let Some(else_body) = &self.else_body {
            children.extend(else_body);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for ForStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "For")
    }
}

/// If statement (e.g. `if condition: ... elif condition: ... else: ...`).
#[derive(Debug, Clone)]
pub struct IfStmt {
    /// The body statements to execute if the condition is true
    pub body: Vec<NodeId>,
    /// The condition expression
    pub condition: NodeId,
    /// Optional elif branches (condition, body pairs)
    pub elif_branches: Vec<(NodeId, Vec<NodeId>)>,
    /// Optional else body statements
    pub else_body: Option<Vec<NodeId>>,
}

impl IfStmt {
    /// Creates a new if statement
    #[must_use]
    pub const fn new(
        condition: NodeId,
        body: Vec<NodeId>,
        elif_branches: Vec<(NodeId, Vec<NodeId>)>,
        else_body: Option<Vec<NodeId>>,
    ) -> Self {
        Self { body, condition, elif_branches, else_body }
    }
}

impl AstNode for IfStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        children.push(self.condition);
        children.extend(&self.body);

        for (cond, stmts) in &self.elif_branches {
            children.push(*cond);
            children.extend(stmts);
        }

        if let Some(else_body) = &self.else_body {
            children.extend(else_body);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for IfStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "If(elif_branches: {}, has_else: {})",
            self.elif_branches.len(),
            self.else_body.is_some()
        )
    }
}

/// Return statement (e.g. `return [expr]`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ReturnStmt {
    /// The optional value to return
    pub value: Option<NodeId>,
}

impl ReturnStmt {
    /// Creates a new return statement
    #[must_use]
    pub const fn new(value: Option<NodeId>) -> Self {
        Self { value }
    }
}

impl AstNode for ReturnStmt {
    fn children(&self) -> Vec<NodeId> {
        self.value.map_or(vec![], |value| vec![value])
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for ReturnStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Return(has_value: {})", self.value.is_some())
    }
}

/// While loop statement (e.g. `while condition: ...`).
#[derive(Debug, Clone)]
pub struct WhileStmt {
    /// The body of the while loop
    pub body: Vec<NodeId>,
    /// The optional else body of the while loop (executed when the loop completes normally)
    pub else_body: Option<Vec<NodeId>>,
    /// The test condition of the while loop
    pub test: NodeId,
}

impl WhileStmt {
    /// Creates a new while loop statement
    #[must_use]
    pub const fn new(test: NodeId, body: Vec<NodeId>) -> Self {
        Self { body, else_body: None, test }
    }

    /// Sets the else body of this while loop statement
    #[must_use]
    pub fn with_else_body(mut self, else_body: Vec<NodeId>) -> Self {
        self.else_body = Some(else_body);

        self
    }
}

impl AstNode for WhileStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![self.test];

        children.extend(&self.body);

        if let Some(else_body) = &self.else_body {
            children.extend(else_body);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for WhileStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "While")
    }
}
