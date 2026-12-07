//! Core statement node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

/// Assert statement (e.g. `assert condition [, message]`).
#[derive(Debug, Clone, Copy)]
pub struct AssertStmt {
    /// The condition to assert
    pub condition: NodeID,
    /// Optional error message
    pub message: Option<NodeID>,
}

impl AssertStmt {
    /// Creates a new assert statement
    #[must_use]
    pub const fn new(condition: NodeID, message: Option<NodeID>) -> Self {
        Self { condition, message }
    }
}

impl ASTNode for AssertStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.condition];
        if let Some(message) = self.message {
            children.push(message);
        }
        children
    }
}

impl_visitable!(AssertStmt, visit_assert_stmt);

impl fmt::Display for AssertStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Assert(has_message: {})", self.message.is_some())
    }
}

// ============================================================================
// Assignment Statements
// ============================================================================

/// Delete statement (e.g. `del x`, `del x, y, z`, `del obj.attr`).
#[derive(Debug, Clone)]
pub struct DeleteStmt {
    /// The targets to be deleted
    pub targets: Vec<NodeID>,
}

impl DeleteStmt {
    /// Creates a new delete statement
    #[must_use]
    pub const fn new(targets: Vec<NodeID>) -> Self {
        Self { targets }
    }
}

impl ASTNode for DeleteStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        self.targets.clone()
    }
}

impl_visitable!(DeleteStmt, visit_delete_stmt);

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

// ============================================================================
// Expression Statement
// ============================================================================

/// Expression statement (an expression used as a statement).
#[derive(Debug, Clone, Copy)]
pub struct ExpressionStmt {
    /// The expression being used as a statement
    pub expression: NodeID,
}

impl ExpressionStmt {
    /// Creates a new expression statement
    #[must_use]
    pub const fn new(expression: NodeID) -> Self {
        Self { expression }
    }
}

impl ASTNode for ExpressionStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.expression]
    }
}

impl_visitable!(ExpressionStmt, visit_expression_stmt);

impl fmt::Display for ExpressionStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ExpressionStmt")
    }
}

// ============================================================================
// Global Statement
// ============================================================================

/// Global statement (e.g. `global x, y, z`).
#[derive(Debug, Clone)]
pub struct GlobalStmt {
    /// The names being declared as global
    pub names: Vec<NodeID>,
}

impl GlobalStmt {
    /// Creates a new global statement
    #[must_use]
    pub const fn new(names: Vec<NodeID>) -> Self {
        Self { names }
    }
}

impl ASTNode for GlobalStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        self.names.clone()
    }
}

impl_visitable!(GlobalStmt, visit_global_stmt);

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

// ============================================================================
// Nonlocal Statement
// ============================================================================

/// Nonlocal statement (e.g. `nonlocal x, y, z`).
#[derive(Debug, Clone)]
pub struct NonlocalStmt {
    /// The names being declared as nonlocal
    pub names: Vec<NodeID>,
}

impl NonlocalStmt {
    /// Creates a new nonlocal statement
    #[must_use]
    pub const fn new(names: Vec<NodeID>) -> Self {
        Self { names }
    }
}

impl ASTNode for NonlocalStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        self.names.clone()
    }
}

impl_visitable!(NonlocalStmt, visit_nonlocal_stmt);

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

// ============================================================================
// Pass Statement
// ============================================================================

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

impl ASTNode for PassStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        Vec::new()
    }
}

impl_visitable!(PassStmt, visit_pass_stmt);

impl fmt::Display for PassStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Pass")
    }
}
