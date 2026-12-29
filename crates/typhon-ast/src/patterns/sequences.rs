//! Sequence pattern node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::patterns::{Pattern, PatternKind};

/// A sequence pattern node for pattern matching (e.g. `case [a, b, *rest]:`)
#[derive(Debug, Clone)]
pub struct SequencePattern {
    /// The patterns to match against the elements of the sequence
    pub patterns: Vec<NodeId>,
    /// Optional starred pattern (e.g. `*rest`)
    pub starred: Option<NodeId>,
}

impl SequencePattern {
    /// Creates a new sequence pattern
    #[must_use]
    pub const fn new(patterns: Vec<NodeId>, starred: Option<NodeId>) -> Self {
        Self { patterns, starred }
    }
}

impl AstNode for SequencePattern {
    fn children(&self) -> Vec<NodeId> {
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
