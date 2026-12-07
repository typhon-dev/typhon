//! Class pattern node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind, Pattern, PatternKind};

// ============================================================================
// ClassPattern
// ============================================================================

/// A keyword argument in a class pattern
#[derive(Clone, Copy, Debug)]
pub struct ClassPatternKeyword {
    /// The keyword name
    pub name: NodeID,
    /// The pattern to match the keyword argument against
    pub pattern: NodeID,
}

impl ClassPatternKeyword {
    /// Creates a new class pattern keyword
    #[must_use]
    pub const fn new(name: NodeID, pattern: NodeID) -> Self {
        Self { name, pattern }
    }
}

/// A class pattern node for pattern matching (e.g. `case Point(x=0, y=0):`)
#[derive(Debug, Clone)]
pub struct ClassPattern {
    /// The class name to match against
    pub class_name: NodeID,
    /// Positional patterns
    pub patterns: Vec<NodeID>,
    /// Keyword patterns
    pub keywords: Vec<ClassPatternKeyword>,
}

impl ClassPattern {
    /// Creates a new class pattern
    #[must_use]
    pub const fn new(
        class_name: NodeID,
        patterns: Vec<NodeID>,
        keywords: Vec<ClassPatternKeyword>,
    ) -> Self {
        Self { class_name, patterns, keywords }
    }
}

impl ASTNode for ClassPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = Vec::with_capacity(1 + self.patterns.len() + self.keywords.len() * 2);
        children.push(self.class_name);
        children.extend(self.patterns.clone());
        for keyword in &self.keywords {
            children.push(keyword.name);
            children.push(keyword.pattern);
        }
        children
    }
}

impl Pattern for ClassPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Class
    }
}

impl_visitable!(ClassPattern, visit_class_pattern);

impl fmt::Display for ClassPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "ClassPattern(class_name: {}, patterns: {}, keywords: {})",
            self.class_name,
            self.patterns.len(),
            self.keywords.len()
        )
    }
}
