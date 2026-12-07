//! Literal expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// Literal Expressions
// ============================================================================

/// Represents the value of a literal in the AST
#[derive(Debug, Clone)]
pub enum LiteralValue {
    /// Boolean literal
    Bool(bool),
    /// Bytes literal
    Bytes(Vec<u8>),
    /// Ellipsis literal
    Ellipsis,
    /// Float literal
    Float(f64),
    /// Integer literal
    Int(i64),
    /// None literal
    None,
    /// Interned string literal
    String(SymbolID),
}

/// Represents a literal value in the AST (e.g. `42`, `"hello"`, `True`).
#[derive(Debug, Clone)]
pub struct LiteralExpr {
    /// The literal kind
    pub kind: LiteralValue,
    /// The ID of the interned raw literal text
    pub raw_value: SymbolID,
}

impl LiteralExpr {
    /// Creates a new literal
    #[must_use]
    pub const fn new(kind: LiteralValue, raw_value: SymbolID) -> Self {
        Self { kind, raw_value }
    }
}

impl ASTNode for LiteralExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    // Literals have no children
    fn children(&self) -> Vec<NodeID> {
        vec![]
    }
}

impl_visitable!(LiteralExpr, visit_literal_expr);

impl fmt::Display for LiteralExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            LiteralValue::Bytes(val) => write!(formatter, "{val:?}"),
            LiteralValue::Int(val) => write!(formatter, "{val}"),
            LiteralValue::Float(val) => write!(formatter, "{val}"),
            LiteralValue::String(val) => write!(formatter, "{val:?}"),
            LiteralValue::Bool(val) => write!(formatter, "{val}"),
            LiteralValue::None => write!(formatter, "None"),
            LiteralValue::Ellipsis => write!(formatter, "..."),
        }
    }
}
