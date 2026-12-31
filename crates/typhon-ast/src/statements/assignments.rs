//! Assignment statement node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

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

/// An annotated attribute, subscription or parenthesized target (e.g. `self.x: int = x`).
#[derive(Debug, Clone, Copy)]
pub struct AnnotatedAssignmentStmt {
    /// The target as written, including any parentheses.
    pub target: NodeId,
    /// The required type expression following the colon.
    pub type_annotation: NodeId,
    /// An initializer, absent when the statement performs no store.
    pub value: Option<NodeId>,
}

impl AnnotatedAssignmentStmt {
    /// Creates a statement without synthesizing a value for a bare annotation.
    #[must_use]
    pub const fn new(target: NodeId, type_annotation: NodeId, value: Option<NodeId>) -> Self {
        Self { target, type_annotation, value }
    }
}

impl AstNode for AnnotatedAssignmentStmt {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![self.target, self.type_annotation];

        children.extend(self.value);

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AnnotatedAssignmentStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AnnotatedAssignmentStmt")
    }
}

/// Assignment statement node (e.g. `target = value`).
#[derive(Debug, Clone, Copy)]
pub struct AssignmentStmt {
    /// The target to assign to
    pub target: NodeId,
    /// The value to assign
    pub value: NodeId,
}

impl AssignmentStmt {
    /// Creates a new assignment statement
    #[must_use]
    pub const fn new(target: NodeId, value: NodeId) -> Self {
        Self { target, value }
    }
}

impl AstNode for AssignmentStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![self.target, self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AssignmentStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AssignmentStmt")
    }
}

/// Augmented assignment statement (e.g. `x += 1`, `y *= 2`).
#[derive(Debug, Clone, Copy)]
pub struct AugmentedAssignmentStmt {
    /// The operator used for the augmented assignment
    pub operator: AugmentedAssignmentOp,
    /// The target of the augmented assignment
    pub target: NodeId,
    /// The value to use in the augmented assignment
    pub value: NodeId,
}

impl AugmentedAssignmentStmt {
    /// Creates a new augmented assignment statement
    #[must_use]
    pub const fn new(target: NodeId, operator: AugmentedAssignmentOp, value: NodeId) -> Self {
        Self { operator, target, value }
    }
}

impl AstNode for AugmentedAssignmentStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![self.target, self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for AugmentedAssignmentStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {} {}", self.target, self.operator, self.value)
    }
}
