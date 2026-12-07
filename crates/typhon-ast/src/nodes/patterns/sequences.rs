//! Sequence pattern node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind, Pattern, PatternKind};

// ============================================================================
// SequencePattern
// ============================================================================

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
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = self.patterns.clone();
        if let Some(starred) = self.starred {
            children.push(starred);
        }
        children
    }
}

impl Pattern for SequencePattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Sequence
    }
}

impl_visitable!(SequencePattern, visit_sequence_pattern);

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
