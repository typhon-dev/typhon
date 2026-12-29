//! Pattern statement node types.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};

/// A case statement within a match statement (e.g. `case pattern: body`)
#[derive(Debug, Clone)]
pub struct MatchCase {
    /// The body statements to execute if the pattern matches
    pub body: Vec<NodeID>,
    /// The optional guard expression (e.g. `case pattern if condition:`)
    pub guard: Option<NodeID>,
    /// The pattern to match against
    pub pattern: NodeID,
}

impl MatchCase {
    /// Creates a new case statement
    #[must_use]
    pub const fn new(pattern: NodeID, guard: Option<NodeID>, body: Vec<NodeID>) -> Self {
        Self { body, guard, pattern }
    }
}

impl ASTNode for MatchCase {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.pattern];

        if let Some(guard) = self.guard {
            children.push(guard);
        }

        children.extend(self.body.clone());

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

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

/// A match statement in a program (e.g. `match value: case 1: ...`)
#[derive(Debug, Clone)]
pub struct MatchStmt {
    /// The cases to try to match
    pub cases: Vec<NodeID>,
    /// The value being matched against
    pub subject: NodeID,
}

impl MatchStmt {
    /// Creates a new match statement
    #[must_use]
    pub const fn new(subject: NodeID, cases: Vec<NodeID>) -> Self {
        Self { cases, subject }
    }
}

impl ASTNode for MatchStmt {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.subject];

        children.extend(self.cases.clone());

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for MatchStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "MatchStmt(subject: {}, cases: {})", self.subject, self.cases.len())
    }
}
