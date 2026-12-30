//! Operator expression node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Represents the type of binary operation.
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "binary operators are grouped by operation family for readability"
)]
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

/// Represents the type of unary operation.
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "unary operators are grouped by language operator spelling"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOpKind {
    Pos,    // + (positive)
    Neg,    // - (negative)
    Not,    // not
    BitNot, // ~ (bitwise not)
}

/// Represents an assignment expression in the AST (e.g. `target := value`).
#[derive(Debug, Clone, Copy)]
pub struct AssignmentExpr {
    /// The assignment target
    pub target: NodeId,
    /// The value being assigned
    pub value: NodeId,
}

impl AssignmentExpr {
    /// Creates a new assignment expression
    #[must_use]
    pub const fn new(target: NodeId, value: NodeId) -> Self {
        Self { target, value }
    }
}

impl AstNode for AssignmentExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.target, self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for AssignmentExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Assignment")
    }
}

/// Represents a binary operation in the AST (e.g. `a + b`, `x * y`).
#[derive(Debug, Clone, Copy)]
pub struct BinaryOpExpr {
    /// The left operand (expression)
    pub left: NodeId,
    /// The operator type
    pub op: BinaryOpKind,
    /// The right operand (expression)
    pub right: NodeId,
}

impl BinaryOpExpr {
    /// Creates a new binary operation
    #[must_use]
    pub const fn new(op: BinaryOpKind, left: NodeId, right: NodeId) -> Self {
        Self { left, op, right }
    }
}

impl AstNode for BinaryOpExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.left, self.right]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for BinaryOpExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Binary({:?})", self.op)
    }
}

/// Represents a ternary conditional expression in the AST (e.g. `value if condition else
/// other_value`).
///
/// This is Python's conditional expression syntax, often called the "ternary operator" in other
/// languages, but with a different syntax than C-style languages.
#[derive(Debug, Clone, Copy)]
pub struct TernaryExpr {
    /// The condition expression that determines which value to return
    pub condition: NodeId,
    /// The alternative value expression to be returned if the condition is false
    pub else_value: NodeId,
    /// The value expression to be returned if the condition is true
    pub value: NodeId,
}

impl TernaryExpr {
    /// Creates a new ternary conditional expression.
    #[must_use]
    pub const fn new(value: NodeId, condition: NodeId, else_value: NodeId) -> Self {
        Self { condition, else_value, value }
    }
}

impl AstNode for TernaryExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value, self.condition, self.else_value]
    }

    // Ternary is categorized as a BinaryExpression like Conditional
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for TernaryExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Ternary(value-if-else)")
    }
}

/// Represents a unary operation in the AST (e.g. `-a`, `not b`).
#[derive(Debug, Clone, Copy)]
pub struct UnaryOpExpr {
    /// The operator type
    pub op: UnaryOpKind,
    /// The operand (expression)
    pub operand: NodeId,
}

impl UnaryOpExpr {
    /// Creates a new unary operation
    #[must_use]
    pub const fn new(op: UnaryOpKind, operand: NodeId) -> Self {
        Self { op, operand }
    }
}

impl AstNode for UnaryOpExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.operand]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for UnaryOpExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Unary({:?})", self.op)
    }
}
