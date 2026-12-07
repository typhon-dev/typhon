//! Pattern statement node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

// ============================================================================
// MatchCase
// ============================================================================

/// A case statement within a match statement (e.g. `case pattern: body`)
#[derive(Debug, Clone)]
pub struct MatchCase {
    /// The pattern to match against
    pub pattern: NodeID,
    /// The optional guard expression (e.g. `case pattern if condition:`)
    pub guard: Option<NodeID>,
    /// The body statements to execute if the pattern matches
    pub body: Vec<NodeID>,
}

impl MatchCase {
    /// Creates a new case statement
    #[must_use]
    pub const fn new(pattern: NodeID, guard: Option<NodeID>, body: Vec<NodeID>) -> Self {
        Self { pattern, guard, body }
    }
}

impl ASTNode for MatchCase {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.pattern];

        if let Some(guard) = self.guard {
            children.push(guard);
        }

        children.extend(self.body.clone());

        children
    }
}

impl_visitable!(MatchCase, visit_match_case);

impl fmt::Display for MatchCase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "CaseStmt(pattern: {}, guard: {}, body: {})",
            self.pattern,
            self.guard.map_or_else(|| "None".to_string(), |g| g.to_string()),
            self.body.len()
        )
    }
}

// ============================================================================
// MatchStmt
// ============================================================================

/// A match statement in a program (e.g. `match value: case 1: ...`)
#[derive(Debug, Clone)]
pub struct MatchStmt {
    /// The value being matched against
    pub subject: NodeID,
    /// The cases to try to match
    pub cases: Vec<NodeID>,
}

impl MatchStmt {
    /// Creates a new match statement
    #[must_use]
    pub const fn new(subject: NodeID, cases: Vec<NodeID>) -> Self {
        Self { subject, cases }
    }
}

impl ASTNode for MatchStmt {
    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }

    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.subject];
        children.extend(self.cases.clone());
        children
    }
}

impl_visitable!(MatchStmt, visit_match_stmt);

impl fmt::Display for MatchStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "MatchStmt(subject: {}, cases: {})", self.subject, self.cases.len())
    }
}
