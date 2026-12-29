//! Literal expression node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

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
    String(SymbolId),
}

/// Represents a literal value in the AST (e.g. `42`, `"hello"`, `True`).
#[derive(Debug, Clone)]
pub struct LiteralExpr {
    /// The literal kind
    pub kind: LiteralValue,
    /// The ID of the interned raw literal text
    pub raw_value: SymbolId,
}

impl LiteralExpr {
    /// Creates a new literal
    #[must_use]
    pub const fn new(kind: LiteralValue, raw_value: SymbolId) -> Self {
        Self { kind, raw_value }
    }
}

impl AstNode for LiteralExpr {
    // Literals have no children
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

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
