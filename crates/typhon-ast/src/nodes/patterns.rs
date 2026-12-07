//! Pattern matching node types
//!
//! This file contains all pattern types for structural pattern matching.

use std::fmt;

use super::{ASTNode, NodeID, NodeKind};

// ============================================================================
// Pattern Base Types
// ============================================================================

/// The kind of pattern matching pattern
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternKind {
    /// An AS pattern (e.g. `case pattern as name:`)
    As,
    /// A class pattern (e.g. `case Point(x=0, y=0):`)
    Class,
    /// An identifier pattern (e.g. `case x:`)
    Identifier,
    /// A literal pattern (e.g. `case 42:`, `case "string":`)
    Literal,
    /// A mapping pattern (e.g. `case {"key": value, **rest}:`)
    Mapping,
    /// An OR pattern (e.g. `case 1 | 2 | 3:`)
    Or,
    /// A sequence pattern (e.g. `case [a, b, *rest]:`)
    Sequence,
    /// A wildcard pattern (e.g. `case _:`)
    Wildcard,
}

/// Base trait for pattern matching patterns
pub trait Pattern {
    /// Returns the kind of pattern
    fn pattern_kind(&self) -> PatternKind;
}

// ============================================================================
// AsPattern
// ============================================================================

/// An AS pattern node for pattern matching (e.g. `case pattern as name:`)
///
/// This allows binding the matched value to a name while also matching against a pattern.
#[derive(Clone, Copy, Debug)]
pub struct AsPattern {
    /// The pattern to match against
    pub pattern: NodeID,
    /// The name to bind the matched value to
    pub name: NodeID,
}

impl AsPattern {
    /// Creates a new AS pattern
    #[must_use]
    pub const fn new(pattern: NodeID, name: NodeID) -> Self { Self { pattern, name } }
}

impl ASTNode for AsPattern {
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> { vec![self.pattern, self.name] }
}

impl Pattern for AsPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::As }
}

impl_visitable!(AsPattern, visit_as_pattern);

impl fmt::Display for AsPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AsPattern(pattern: {}, name: {})", self.pattern, self.name)
    }
}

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
    pub const fn new(name: NodeID, pattern: NodeID) -> Self { Self { name, pattern } }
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
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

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
    fn pattern_kind(&self) -> PatternKind { PatternKind::Class }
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

// ============================================================================
// IdentifierPattern
// ============================================================================

/// An identifier pattern node for pattern matching (e.g. `case x:`)
#[derive(Clone, Copy, Debug)]
pub struct IdentifierPattern {
    /// The identifier to bind the value to
    pub name: NodeID,
}

impl IdentifierPattern {
    /// Creates a new identifier pattern
    #[must_use]
    pub const fn new(name: NodeID) -> Self { Self { name } }
}

impl ASTNode for IdentifierPattern {
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> { vec![self.name] }
}

impl Pattern for IdentifierPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Identifier }
}

impl_visitable!(IdentifierPattern, visit_identifier_pattern);

impl fmt::Display for IdentifierPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "IdentifierPattern(name: {})", self.name)
    }
}

// ============================================================================
// LiteralPattern
// ============================================================================

/// A literal pattern node for pattern matching (e.g. `case 42:`, `case "hello":`)
#[derive(Clone, Copy, Debug)]
pub struct LiteralPattern {
    /// The literal value to match against
    pub value: NodeID,
}

impl LiteralPattern {
    /// Creates a new literal pattern
    #[must_use]
    pub const fn new(value: NodeID) -> Self { Self { value } }
}

impl ASTNode for LiteralPattern {
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> { vec![self.value] }
}

impl Pattern for LiteralPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Literal }
}

impl_visitable!(LiteralPattern, visit_literal_pattern);

impl fmt::Display for LiteralPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LiteralPattern(value: {})", self.value)
    }
}

// ============================================================================
// MappingPattern
// ============================================================================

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
    pub const fn new(key: NodeID, value: NodeID) -> Self { Self { key, value } }
}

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
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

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
}

impl Pattern for MappingPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Mapping }
}

impl_visitable!(MappingPattern, visit_mapping_pattern);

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
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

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
    pub const fn new(subject: NodeID, cases: Vec<NodeID>) -> Self { Self { subject, cases } }
}

impl ASTNode for MatchStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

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

// ============================================================================
// OrPattern
// ============================================================================

/// An OR pattern node for pattern matching (e.g. `case 1 | 2 | 3:`)
#[derive(Debug, Clone)]
pub struct OrPattern {
    /// The alternative patterns
    pub patterns: Vec<NodeID>,
}

impl OrPattern {
    /// Creates a new OR pattern
    #[must_use]
    pub const fn new(patterns: Vec<NodeID>) -> Self { Self { patterns } }
}

impl ASTNode for OrPattern {
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> { self.patterns.clone() }
}

impl Pattern for OrPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Or }
}

impl_visitable!(OrPattern, visit_or_pattern);

impl fmt::Display for OrPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "OrPattern(patterns: {})", self.patterns.len())
    }
}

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
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> {
        let mut children = self.patterns.clone();
        if let Some(starred) = self.starred {
            children.push(starred);
        }
        children
    }
}

impl Pattern for SequencePattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Sequence }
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

// ============================================================================
// WildcardPattern
// ============================================================================

/// A wildcard pattern node for pattern matching (e.g. `case _:`)
#[derive(Clone, Copy, Debug, Default)]
pub struct WildcardPattern;

impl WildcardPattern {
    /// Creates a new wildcard pattern
    #[must_use]
    pub const fn new() -> Self { Self }
}

impl ASTNode for WildcardPattern {
    fn kind(&self) -> NodeKind { NodeKind::Pattern }

    fn children(&self) -> Vec<NodeID> { vec![] }
}

impl Pattern for WildcardPattern {
    fn pattern_kind(&self) -> PatternKind { PatternKind::Wildcard }
}

impl_visitable!(WildcardPattern, visit_wildcard_pattern);

impl fmt::Display for WildcardPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "WildcardPattern")
    }
}
