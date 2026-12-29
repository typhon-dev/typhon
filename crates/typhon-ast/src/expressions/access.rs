//! Access expression node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// Represents an attribute access in the AST (e.g. `obj.attr`).
#[derive(Copy, Debug, Clone)]
pub struct AttributeExpr {
    /// The ID of the interned attribute name
    pub name: SymbolId,
    /// The object being accessed
    pub value: NodeId,
}

impl AttributeExpr {
    /// Creates a new attribute access
    #[must_use]
    pub const fn new(value: NodeId, name: SymbolId) -> Self {
        Self { name, value }
    }
}

impl AstNode for AttributeExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for AttributeExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Attribute({})", self.name)
    }
}

/// Represents a slice expression in the AST (e.g. `start:stop:step`).
///
/// Python slices have the syntax `[start:stop:step]` where each component is optional:
/// - `[:]` - full slice (all elements)
/// - `[:stop]` - slice from beginning to stop
/// - `[start:]` - slice from start to end
/// - `[start:stop]` - slice from start to stop
/// - `[start:stop:step]` - slice with custom step
///
/// ## Examples
///
/// ```python
/// arr[:]           # SliceExpr { start: None, stop: None, step: None }
/// arr[1:]          # SliceExpr { start: Some(1), stop: None, step: None }
/// arr[:5]          # SliceExpr { start: None, stop: Some(5), step: None }
/// arr[1:5]         # SliceExpr { start: Some(1), stop: Some(5), step: None }
/// arr[::2]         # SliceExpr { start: None, stop: None, step: Some(2) }
/// arr[1:10:2]      # SliceExpr { start: Some(1), stop: Some(10), step: Some(2) }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct SliceExpr {
    /// The start index (optional)
    pub start: Option<NodeId>,
    /// The step value (optional)
    pub step: Option<NodeId>,
    /// The stop index (optional)
    pub stop: Option<NodeId>,
}

impl SliceExpr {
    /// Creates a new slice expression
    #[must_use]
    pub const fn new(lower: Option<NodeId>, upper: Option<NodeId>, stride: Option<NodeId>) -> Self {
        Self { start: lower, step: stride, stop: upper }
    }
}

impl AstNode for SliceExpr {
    fn children(&self) -> Vec<NodeId> {
        let mut children = vec![];

        if let Some(start) = self.start {
            children.push(start);
        }

        if let Some(stop) = self.stop {
            children.push(stop);
        }

        if let Some(step) = self.step {
            children.push(step);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for SliceExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "Slice({}:{}:{})",
            if self.start.is_some() { "start" } else { "" },
            if self.stop.is_some() { "stop" } else { "" },
            if self.step.is_some() { "step" } else { "" }
        )
    }
}

/// Represents a subscription operation in the AST (e.g. `arr[idx]`).
#[derive(Debug, Clone, Copy)]
pub struct SubscriptionExpr {
    /// The index/slice expression
    pub index: NodeId,
    /// The object being subscripted
    pub value: NodeId,
}

impl SubscriptionExpr {
    /// Creates a new subscription operation
    #[must_use]
    pub const fn new(value: NodeId, index: NodeId) -> Self {
        Self { index, value }
    }
}

impl AstNode for SubscriptionExpr {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value, self.index]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl fmt::Display for SubscriptionExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Subscription")
    }
}
