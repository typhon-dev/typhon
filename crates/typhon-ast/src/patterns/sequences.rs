//! Sequence pattern node types.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};
use crate::patterns::{Pattern, PatternKind};

/// A sequence pattern node for pattern matching (e.g. `case [a, b, *rest]:`)
#[derive(Debug, Clone)]
pub struct SequencePattern {
    /// The patterns to match against the elements of the sequence
    pub patterns: Vec<NodeID>,
    /// Optional starred pattern (e.g. `*rest`)
    pub starred: Option<NodeID>,
}

impl SequencePattern {
    /// Creates a new sequence pattern
    #[must_use]
    pub const fn new(patterns: Vec<NodeID>, starred: Option<NodeID>) -> Self {
        Self { patterns, starred }
    }
}

impl ASTNode for SequencePattern {
    fn children(&self) -> Vec<NodeID> {
        let mut children = self.patterns.clone();

        if let Some(starred) = self.starred {
            children.push(starred);
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for SequencePattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "SequencePattern(patterns: {}, starred: {})",
            self.patterns.len(),
            self.starred.map_or_else(|| "None".to_string(), |s| s.to_string())
        )
    }
}

impl Pattern for SequencePattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Sequence
    }
}
