//! Mapping pattern node types.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};
use crate::patterns::{Pattern, PatternKind};

/// A mapping pattern node for pattern matching (e.g. `case {"key": value, **rest}:`)
#[derive(Debug, Clone)]
pub struct MappingPattern {
    /// The key-value pairs to match against
    pub items: Vec<MappingPatternItem>,
    /// Optional double-starred pattern (e.g. `**rest`)
    pub starred: Option<NodeID>,
}

impl MappingPattern {
    /// Creates a new mapping pattern
    #[must_use]
    pub const fn new(items: Vec<MappingPatternItem>, starred: Option<NodeID>) -> Self {
        Self { items, starred }
    }
}

impl ASTNode for MappingPattern {
    fn children(&self) -> Vec<NodeID> {
        let mut children =
            Vec::with_capacity(self.items.len() * 2 + usize::from(self.starred.is_some()));

        for item in &self.items {
            children.push(item.key);
            children.push(item.value);
        }

        if let Some(starred) = self.starred {
            children.push(starred);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for MappingPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "MappingPattern(items: {}, starred: {})",
            self.items.len(),
            self.starred.map_or_else(|| "None".to_string(), |s| s.to_string())
        )
    }
}

impl Pattern for MappingPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Mapping
    }
}

/// A key-value pair in a mapping pattern
#[derive(Clone, Copy, Debug)]
pub struct MappingPatternItem {
    /// The key expression
    pub key: NodeID,
    /// The value pattern
    pub value: NodeID,
}

impl MappingPatternItem {
    /// Creates a new mapping pattern item
    #[must_use]
    pub const fn new(key: NodeID, value: NodeID) -> Self {
        Self { key, value }
    }
}
