//! Access expression node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

/// Represents an attribute access in the AST (e.g. `obj.attr`).
#[derive(Copy, Debug, Clone)]
pub struct AttributeExpr {
    /// The ID of the interned attribute name
    pub name: SymbolID,
    /// The object being accessed
    pub value: NodeID,
}

impl AttributeExpr {
    /// Creates a new attribute access
    #[must_use]
    pub const fn new(value: NodeID, name: SymbolID) -> Self {
        Self { name, value }
    }
}

impl ASTNode for AttributeExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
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
    pub start: Option<NodeID>,
    /// The step value (optional)
    pub step: Option<NodeID>,
    /// The stop index (optional)
    pub stop: Option<NodeID>,
}

impl SliceExpr {
    /// Creates a new slice expression
    #[must_use]
    #[allow(clippy::similar_names)]
    pub const fn new(start: Option<NodeID>, stop: Option<NodeID>, step: Option<NodeID>) -> Self {
        Self { start, step, stop }
    }
}

impl ASTNode for SliceExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::new();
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
    pub index: NodeID,
    /// The object being subscripted
    pub value: NodeID,
}

impl SubscriptionExpr {
    /// Creates a new subscription operation
    #[must_use]
    pub const fn new(value: NodeID, index: NodeID) -> Self {
        Self { index, value }
    }
}

impl ASTNode for SubscriptionExpr {
    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value, self.index]
    }
}

impl fmt::Display for SubscriptionExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Subscription")
    }
}
