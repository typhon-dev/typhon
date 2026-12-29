//! Context manager statement node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Async with statement (e.g. `async with aiofiles.open('file.txt') as f: ...`).
#[derive(Debug, Clone)]
pub struct AsyncWithStmt {
    /// The body of the async with statement
    pub body: Vec<NodeId>,
    /// The context managers for the async with statement.
    ///
    /// Each item is a tuple of (`context_expr`, `optional_var`) where:
    /// - `context_expr` is the expression that evaluates to an async context manager
    /// - `optional_var` is an optional variable to assign the result of __aenter__ to
    pub items: Vec<(NodeId, Option<NodeId>)>,
}

impl AsyncWithStmt {
    /// Creates a new async with statement
    #[must_use]
    pub const fn new(items: Vec<(NodeId, Option<NodeId>)>, body: Vec<NodeId>) -> Self {
        Self { body, items }
    }
}

impl AstNode for AsyncWithStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = Vec::with_capacity(self.items.len() * 2 + self.body.len());

        for (context_expr, optional_var) in &self.items {
            children.push(*context_expr);

            if let Some(var) = optional_var {
                children.push(*var);
            }
        }

        children.extend_from_slice(&self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AsyncWithStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "async with ")?;

        for (i, (expr, optional_var)) in self.items.iter().enumerate() {
            if i > 0 {
                write!(formatter, ", ")?;
            }

            write!(formatter, "{expr}")?;

            if let Some(var) = optional_var {
                write!(formatter, " as {var}")?;
            }
        }

        write!(formatter, ":\n    ...")
    }
}

/// With statement (e.g. `with open('file.txt') as f: ...`).
#[derive(Debug, Clone)]
pub struct WithStmt {
    /// The body of the with statement
    pub body: Vec<NodeId>,
    /// The context managers for the with statement.
    ///
    /// Each item is a tuple of (`context_expr`, `optional_var`) where:
    /// - `context_expr` is the expression that evaluates to a context manager
    /// - `optional_var` is an optional variable to assign the result of __enter__ to
    pub items: Vec<(NodeId, Option<NodeId>)>,
}

impl WithStmt {
    /// Creates a new with statement
    #[must_use]
    pub const fn new(items: Vec<(NodeId, Option<NodeId>)>, body: Vec<NodeId>) -> Self {
        Self { body, items }
    }
}

impl AstNode for WithStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = Vec::with_capacity(self.items.len() * 2 + self.body.len());

        for (context_expr, optional_var) in &self.items {
            children.push(*context_expr);

            if let Some(var) = optional_var {
                children.push(*var);
            }
        }

        children.extend_from_slice(&self.body);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for WithStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "with ")?;

        for (i, (expr, optional_var)) in self.items.iter().enumerate() {
            if i > 0 {
                write!(formatter, ", ")?;
            }

            write!(formatter, "{expr}")?;

            if let Some(var) = optional_var {
                write!(formatter, " as {var}")?;
            }
        }

        write!(formatter, ":\n    ...")
    }
}
