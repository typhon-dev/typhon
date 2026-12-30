//! Core statement node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Assert statement (e.g. `assert condition [, message]`).
#[derive(Debug, Clone, Copy)]
pub struct AssertStmt {
    /// The condition to assert
    pub condition: NodeId,
    /// Optional error message
    pub message: Option<NodeId>,
}

impl AssertStmt {
    /// Creates a new assert statement
    #[must_use]
    pub const fn new(condition: NodeId, message: Option<NodeId>) -> Self {
        Self { condition, message }
    }
}

impl AstNode for AssertStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![self.condition];

        if let Some(message) = self.message {
            children.push(message);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AssertStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Assert(has_message: {})", self.message.is_some())
    }
}

/// Delete statement (e.g. `del x`, `del x, y, z`, `del obj.attr`).
#[derive(Debug, Clone)]
pub struct DeleteStmt {
    /// The targets to be deleted
    pub targets: Vec<NodeId>,
}

impl DeleteStmt {
    /// Creates a new delete statement
    #[must_use]
    pub const fn new(targets: Vec<NodeId>) -> Self {
        Self { targets }
    }
}

impl AstNode for DeleteStmt {
    fn children(&self) -> Vec<NodeId> {
        self.targets.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for DeleteStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "del ")?;

        for (i, target_id) in self.targets.iter().enumerate() {
            if i > 0 {
                write!(formatter, ", ")?;
            }

            write!(formatter, "{target_id}")?;
        }

        Ok(())
    }
}

/// Expression statement (an expression used as a statement).
#[derive(Debug, Clone, Copy)]
pub struct ExpressionStmt {
    /// The expression being used as a statement
    pub expression: NodeId,
}

impl ExpressionStmt {
    /// Creates a new expression statement
    #[must_use]
    pub const fn new(expression: NodeId) -> Self {
        Self { expression }
    }
}

impl AstNode for ExpressionStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![self.expression]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for ExpressionStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ExpressionStmt")
    }
}

/// Global statement (e.g. `global x, y, z`).
#[derive(Debug, Clone)]
pub struct GlobalStmt {
    /// The names being declared as global
    pub names: Vec<NodeId>,
}

impl GlobalStmt {
    /// Creates a new global statement
    #[must_use]
    pub const fn new(names: Vec<NodeId>) -> Self {
        Self { names }
    }
}

impl AstNode for GlobalStmt {
    fn children(&self) -> Vec<NodeId> {
        self.names.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for GlobalStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "global ")?;

        for (i, name_id) in self.names.iter().enumerate() {
            if i > 0 {
                write!(formatter, ", ")?;
            }

            write!(formatter, "{name_id}")?;
        }

        Ok(())
    }
}

/// Nonlocal statement (e.g. `nonlocal x, y, z`).
#[derive(Debug, Clone)]
pub struct NonlocalStmt {
    /// The names being declared as nonlocal
    pub names: Vec<NodeId>,
}

impl NonlocalStmt {
    /// Creates a new nonlocal statement
    #[must_use]
    pub const fn new(names: Vec<NodeId>) -> Self {
        Self { names }
    }
}

impl AstNode for NonlocalStmt {
    fn children(&self) -> Vec<NodeId> {
        self.names.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for NonlocalStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "nonlocal ")?;

        for (i, name_id) in self.names.iter().enumerate() {
            if i > 0 {
                write!(formatter, ", ")?;
            }

            write!(formatter, "{name_id}")?;
        }

        Ok(())
    }
}

/// Pass statement (e.g. `pass`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PassStmt;

impl PassStmt {
    /// Creates a new pass statement
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl AstNode for PassStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for PassStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Pass")
    }
}
