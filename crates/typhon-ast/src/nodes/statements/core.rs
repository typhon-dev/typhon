//! Core statement node types for the AST.
//!
//! This module contains fundamental statement types that handle assignments,
//! assertions, deletions, scope declarations, imports, and other core language features.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Assert Statement
// ============================================================================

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
    fn kind(&self) -> NodeKind { NodeKind::Statement }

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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Assert(has_message: {})", self.message.is_some())
    }
}

// ============================================================================
// Assignment Statements
// ============================================================================

/// Assignment statement node (e.g. `target = value`).
#[derive(Debug, Clone, Copy)]
pub struct AssignmentStmt {
    /// The target to assign to
    pub target: NodeID,
    /// The value to assign
    pub value: NodeID,
}

impl AssignmentStmt {
    /// Creates a new assignment statement
    #[must_use]
    pub const fn new(target: NodeID, value: NodeID) -> Self { Self { target, value } }
}

impl ASTNode for AssignmentStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { vec![self.target, self.value] }
}

impl_visitable!(AssignmentStmt, visit_assignment_stmt);

impl fmt::Display for AssignmentStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "AssignmentStmt") }
}

/// Augmented assignment operator (e.g. `+=`, `-=`, `*=`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AugmentedAssignmentOp {
    /// `+=` operator
    Add,
    /// `&=` operator
    BitAnd,
    /// `|=` operator
    BitOr,
    /// `^=` operator
    BitXor,
    /// `/=` operator
    Div,
    /// `//=` operator (floor division)
    FloorDiv,
    /// `<<=` operator
    LShift,
    /// `@=` operator (matrix multiplication)
    MatMul,
    /// `%=` operator
    Mod,
    /// `*=` operator
    Mul,
    /// `**=` operator
    Pow,
    /// `>>=` operator
    RShift,
    /// `-=` operator
    Sub,
}

impl fmt::Display for AugmentedAssignmentOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add => write!(f, "+="),
            Self::BitAnd => write!(f, "&="),
            Self::BitOr => write!(f, "|="),
            Self::BitXor => write!(f, "^="),
            Self::Div => write!(f, "/="),
            Self::FloorDiv => write!(f, "//="),
            Self::LShift => write!(f, "<<="),
            Self::MatMul => write!(f, "@="),
            Self::Mod => write!(f, "%="),
            Self::Mul => write!(f, "*="),
            Self::Pow => write!(f, "**="),
            Self::RShift => write!(f, ">>="),
            Self::Sub => write!(f, "-="),
        }
    }
}

/// Augmented assignment statement (e.g. `x += 1`, `y *= 2`).
#[derive(Debug, Clone, Copy)]
pub struct AugmentedAssignmentStmt {
    /// The target of the augmented assignment
    pub target: NodeID,
    /// The operator used for the augmented assignment
    pub operator: AugmentedAssignmentOp,
    /// The value to use in the augmented assignment
    pub value: NodeID,
}

impl AugmentedAssignmentStmt {
    /// Creates a new augmented assignment statement
    #[must_use]
    pub const fn new(target: NodeID, operator: AugmentedAssignmentOp, value: NodeID) -> Self {
        Self { target, operator, value }
    }
}

impl ASTNode for AugmentedAssignmentStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { vec![self.target, self.value] }
}

impl_visitable!(AugmentedAssignmentStmt, visit_augmented_assignment_stmt);

impl fmt::Display for AugmentedAssignmentStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.target, self.operator, self.value)
    }
}

// ============================================================================
// Delete Statement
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
    pub const fn new(targets: Vec<NodeID>) -> Self { Self { targets } }
}

impl ASTNode for DeleteStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { self.targets.clone() }
}

impl_visitable!(DeleteStmt, visit_delete_stmt);

impl fmt::Display for DeleteStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "del ")?;
        for (i, target_id) in self.targets.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{target_id}")?;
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
    pub const fn new(expression: NodeID) -> Self { Self { expression } }
}

impl ASTNode for ExpressionStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { vec![self.expression] }
}

impl_visitable!(ExpressionStmt, visit_expression_stmt);

impl fmt::Display for ExpressionStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "ExpressionStmt") }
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
    pub const fn new(names: Vec<NodeID>) -> Self { Self { names } }
}

impl ASTNode for GlobalStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { self.names.clone() }
}

impl_visitable!(GlobalStmt, visit_global_stmt);

impl fmt::Display for GlobalStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "global ")?;
        for (i, name_id) in self.names.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{name_id}")?;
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
    pub const fn new(names: Vec<NodeID>) -> Self { Self { names } }
}

impl ASTNode for NonlocalStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { self.names.clone() }
}

impl_visitable!(NonlocalStmt, visit_nonlocal_stmt);

impl fmt::Display for NonlocalStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "nonlocal ")?;
        for (i, name_id) in self.names.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{name_id}")?;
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
    pub const fn new() -> Self { Self }
}

impl ASTNode for PassStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { Vec::new() }
}

impl_visitable!(PassStmt, visit_pass_stmt);

impl fmt::Display for PassStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Pass") }
}
