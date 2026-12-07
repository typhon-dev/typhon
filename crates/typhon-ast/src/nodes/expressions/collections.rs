//! Collection expression node types.
//!
//! This module contains collection literal expressions: dict, list, set, and tuple.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Dictionary
// ============================================================================

/// Represents a dictionary expression in the AST (e.g. `{key: value, ...}`)
#[derive(Debug, Clone)]
pub struct DictExpr {
    /// The dictionary entries (key-value pairs)
    pub entries: Vec<(NodeID, NodeID)>,
}

impl DictExpr {
    /// Creates a new dictionary expression
    #[must_use]
    pub const fn new(entries: Vec<(NodeID, NodeID)>) -> Self {
        Self { entries }
    }
}

impl ASTNode for DictExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::with_capacity(self.entries.len() * 2);
        for (key, value) in &self.entries {
            children.push(*key);
            children.push(*value);
        }
        children
    }
}

impl_visitable!(DictExpr, visit_dict_expr);

impl fmt::Display for DictExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Dict(entries: {})", self.entries.len())
    }
}

// ============================================================================
// List
// ============================================================================

/// Represents a list expression in the AST (e.g. `[1, 2, 3]`)
#[derive(Debug, Clone)]
pub struct ListExpr {
    /// The elements of the list
    pub elements: Vec<NodeID>,
}

impl ListExpr {
    /// Creates a new list expression
    #[must_use]
    pub const fn new(elements: Vec<NodeID>) -> Self {
        Self { elements }
    }
}

impl ASTNode for ListExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        self.elements.clone()
    }
}

impl_visitable!(ListExpr, visit_list_expr);

impl fmt::Display for ListExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "List(elements: {})", self.elements.len())
    }
}

// ============================================================================
// Set
// ============================================================================

/// Represents a set expression in the AST (e.g. `{1, 2, 3}`)
#[derive(Debug, Clone)]
pub struct SetExpr {
    /// The elements of the set
    pub elements: Vec<NodeID>,
}

impl SetExpr {
    /// Creates a new set expression
    #[must_use]
    pub const fn new(elements: Vec<NodeID>) -> Self {
        Self { elements }
    }
}

impl ASTNode for SetExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        self.elements.clone()
    }
}

impl_visitable!(SetExpr, visit_set_expr);

impl fmt::Display for SetExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Set(elements: {})", self.elements.len())
    }
}

// ============================================================================
// Tuple
// ============================================================================

/// Represents a tuple expression in the AST (e.g. `(1, 2, 3)`)
#[derive(Debug, Clone)]
pub struct TupleExpr {
    /// The elements of the tuple
    pub elements: Vec<NodeID>,
}

impl TupleExpr {
    /// Creates a new tuple expression
    #[must_use]
    pub const fn new(elements: Vec<NodeID>) -> Self {
        Self { elements }
    }
}

impl ASTNode for TupleExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        self.elements.clone()
    }
}

impl_visitable!(TupleExpr, visit_tuple_expr);

impl fmt::Display for TupleExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Tuple(elements: {})", self.elements.len())
    }
}
