//! Operator expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Assignment Expressions
// ============================================================================

/// Represents an assignment expression in the AST (e.g. `target := value`).
#[derive(Debug, Clone, Copy)]
pub struct AssignmentExpr {
    /// The assignment target
    pub target: NodeID,
    /// The value being assigned
    pub value: NodeID,
}

impl AssignmentExpr {
    /// Creates a new assignment expression
    #[must_use]
    pub const fn new(target: NodeID, value: NodeID) -> Self {
        Self { target, value }
    }
}

impl ASTNode for AssignmentExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.target, self.value]
    }
}

impl_visitable!(AssignmentExpr, visit_assignment_expr);

impl fmt::Display for AssignmentExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Assignment")
    }
}

// ============================================================================
// Binary Operations
// ============================================================================

/// Represents a binary operation in the AST (e.g. `a + b`, `x * y`).
#[derive(Debug, Clone, Copy)]
pub struct BinaryOpExpr {
    /// The operator type
    pub op: BinaryOpKind,
    /// The left operand (expression)
    pub left: NodeID,
    /// The right operand (expression)
    pub right: NodeID,
}

/// Represents the type of binary operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOpKind {
    // Arithmetic
    Add,      // +
    Sub,      // -
    Mul,      // *
    Div,      // /
    FloorDiv, // //
    Mod,      // %
    Pow,      // **

    // Bitwise
    BitAnd, // &
    BitOr,  // |
    BitXor, // ^
    LShift, // <<
    RShift, // >>

    // Comparison
    Eq,    // ==
    NotEq, // !=
    Lt,    // <
    LtEq,  // <=
    Gt,    // >
    GtEq,  // >=
    Is,    // is
    IsNot, // is not
    In,    // in
    NotIn, // not in

    // Logical
    And, // and
    Or,  // or

    // Matrix
    MatMul, // @
}

impl BinaryOpExpr {
    /// Creates a new binary operation
    #[must_use]
    pub const fn new(op: BinaryOpKind, left: NodeID, right: NodeID) -> Self {
        Self { op, left, right }
    }
}

impl ASTNode for BinaryOpExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.left, self.right]
    }
}

impl_visitable!(BinaryOpExpr, visit_binary_op_expr);

impl fmt::Display for BinaryOpExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Binary({:?})", self.op)
    }
}

// ============================================================================
// Ternary Conditional
// ============================================================================

/// Represents a ternary conditional expression in the AST (e.g. `value if condition else
/// other_value`).
///
/// This is Python's conditional expression syntax, often called the "ternary operator" in other
/// languages, but with a different syntax than C-style languages.
#[derive(Debug, Clone, Copy)]
pub struct TernaryExpr {
    /// The value expression to be returned if the condition is true
    pub value: NodeID,
    /// The condition expression that determines which value to return
    pub condition: NodeID,
    /// The alternative value expression to be returned if the condition is false
    pub else_value: NodeID,
}

impl TernaryExpr {
    /// Creates a new ternary conditional expression.
    #[must_use]
    pub const fn new(value: NodeID, condition: NodeID, else_value: NodeID) -> Self {
        Self { value, condition, else_value }
    }
}

impl ASTNode for TernaryExpr {
    // Ternary is categorized as a BinaryExpression like Conditional
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value, self.condition, self.else_value]
    }
}

impl_visitable!(TernaryExpr, visit_ternary_expr);

impl fmt::Display for TernaryExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Ternary(value-if-else)")
    }
}

// ============================================================================
// Unary Operations
// ============================================================================

/// Represents a unary operation in the AST (e.g. `-a`, `not b`).
#[derive(Debug, Clone, Copy)]
pub struct UnaryOpExpr {
    /// The operator type
    pub op: UnaryOpKind,
    /// The operand (expression)
    pub operand: NodeID,
}

/// Represents the type of unary operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOpKind {
    Pos,    // + (positive)
    Neg,    // - (negative)
    Not,    // not
    BitNot, // ~ (bitwise not)
}

impl UnaryOpExpr {
    /// Creates a new unary operation
    #[must_use]
    pub const fn new(op: UnaryOpKind, operand: NodeID) -> Self {
        Self { op, operand }
    }
}

impl ASTNode for UnaryOpExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.operand]
    }
}

impl_visitable!(UnaryOpExpr, visit_unary_op_expr);

impl fmt::Display for UnaryOpExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Unary({:?})", self.op)
    }
}
