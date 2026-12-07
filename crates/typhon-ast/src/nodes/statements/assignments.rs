//! Assignment statement node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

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
    pub const fn new(target: NodeID, value: NodeID) -> Self {
        Self { target, value }
    }
}

impl ASTNode for AssignmentStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.target, self.value]
    }
}

impl_visitable!(AssignmentStmt, visit_assignment_stmt);

impl fmt::Display for AssignmentStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AssignmentStmt")
    }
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
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add => write!(formatter, "+="),
            Self::BitAnd => write!(formatter, "&="),
            Self::BitOr => write!(formatter, "|="),
            Self::BitXor => write!(formatter, "^="),
            Self::Div => write!(formatter, "/="),
            Self::FloorDiv => write!(formatter, "//="),
            Self::LShift => write!(formatter, "<<="),
            Self::MatMul => write!(formatter, "@="),
            Self::Mod => write!(formatter, "%="),
            Self::Mul => write!(formatter, "*="),
            Self::Pow => write!(formatter, "**="),
            Self::RShift => write!(formatter, ">>="),
            Self::Sub => write!(formatter, "-="),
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
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.target, self.value]
    }
}

impl_visitable!(AugmentedAssignmentStmt, visit_augmented_assignment_stmt);

impl fmt::Display for AugmentedAssignmentStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {} {}", self.target, self.operator, self.value)
    }
}

// ============================================================================
// Delete Statement
// ============================================================================
