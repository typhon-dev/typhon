//! Core pattern node types.

use std::fmt;

use crate::nodes::{ASTNode, NodeID, NodeKind};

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
    pub const fn new(pattern: NodeID, name: NodeID) -> Self {
        Self { pattern, name }
    }
}

impl ASTNode for AsPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.pattern, self.name]
    }
}

impl Pattern for AsPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::As
    }
}

impl_visitable!(AsPattern, visit_as_pattern);

impl fmt::Display for AsPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AsPattern(pattern: {}, name: {})", self.pattern, self.name)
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
    pub const fn new(name: NodeID) -> Self {
        Self { name }
    }
}

impl ASTNode for IdentifierPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.name]
    }
}

impl Pattern for IdentifierPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Identifier
    }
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
    pub const fn new(value: NodeID) -> Self {
        Self { value }
    }
}

impl ASTNode for LiteralPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        vec![self.value]
    }
}

impl Pattern for LiteralPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Literal
    }
}

impl_visitable!(LiteralPattern, visit_literal_pattern);

impl fmt::Display for LiteralPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LiteralPattern(value: {})", self.value)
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
    pub const fn new(patterns: Vec<NodeID>) -> Self {
        Self { patterns }
    }
}

impl ASTNode for OrPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        self.patterns.clone()
    }
}

impl Pattern for OrPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Or
    }
}

impl_visitable!(OrPattern, visit_or_pattern);

impl fmt::Display for OrPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "OrPattern(patterns: {})", self.patterns.len())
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
    pub const fn new() -> Self {
        Self
    }
}

impl ASTNode for WildcardPattern {
    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }

    fn children(&self) -> Vec<NodeID> {
        vec![]
    }
}

impl Pattern for WildcardPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Wildcard
    }
}

impl_visitable!(WildcardPattern, visit_wildcard_pattern);

impl fmt::Display for WildcardPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "WildcardPattern")
    }
}
