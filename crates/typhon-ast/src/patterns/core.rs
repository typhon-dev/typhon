//! Core pattern node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};

/// Base trait for pattern matching patterns
pub trait Pattern {
    /// Returns the kind of pattern
    fn pattern_kind(&self) -> PatternKind;
}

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

/// An AS pattern node for pattern matching (e.g. `case pattern as name:`)
///
/// This allows binding the matched value to a name while also matching against a pattern.
#[derive(Clone, Copy, Debug)]
pub struct AsPattern {
    /// The name to bind the matched value to
    pub name: NodeId,
    /// The pattern to match against
    pub pattern: NodeId,
}

impl AsPattern {
    /// Creates a new AS pattern
    #[must_use]
    pub const fn new(pattern: NodeId, name: NodeId) -> Self {
        Self { name, pattern }
    }
}

impl AstNode for AsPattern {
    fn children(&self) -> Vec<NodeId> {
        vec![self.pattern, self.name]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for AsPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "AsPattern(pattern: {}, name: {})", self.pattern, self.name)
    }
}

impl Pattern for AsPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::As
    }
}

/// An identifier pattern node for pattern matching (e.g. `case x:`)
#[derive(Clone, Copy, Debug)]
pub struct IdentifierPattern {
    /// The identifier to bind the value to
    pub name: NodeId,
}

impl IdentifierPattern {
    /// Creates a new identifier pattern
    #[must_use]
    pub const fn new(name: NodeId) -> Self {
        Self { name }
    }
}

impl AstNode for IdentifierPattern {
    fn children(&self) -> Vec<NodeId> {
        vec![self.name]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for IdentifierPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "IdentifierPattern(name: {})", self.name)
    }
}

impl Pattern for IdentifierPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Identifier
    }
}

/// A literal pattern node for pattern matching (e.g. `case 42:`, `case "hello":`)
#[derive(Clone, Copy, Debug)]
pub struct LiteralPattern {
    /// The literal value to match against
    pub value: NodeId,
}

impl LiteralPattern {
    /// Creates a new literal pattern
    #[must_use]
    pub const fn new(value: NodeId) -> Self {
        Self { value }
    }
}

impl AstNode for LiteralPattern {
    fn children(&self) -> Vec<NodeId> {
        vec![self.value]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for LiteralPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "LiteralPattern(value: {})", self.value)
    }
}

impl Pattern for LiteralPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Literal
    }
}

/// An OR pattern node for pattern matching (e.g. `case 1 | 2 | 3:`)
#[derive(Debug, Clone)]
pub struct OrPattern {
    /// The alternative patterns
    pub patterns: Vec<NodeId>,
}

impl OrPattern {
    /// Creates a new OR pattern
    #[must_use]
    pub const fn new(patterns: Vec<NodeId>) -> Self {
        Self { patterns }
    }
}

impl AstNode for OrPattern {
    fn children(&self) -> Vec<NodeId> {
        self.patterns.clone()
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for OrPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "OrPattern(patterns: {})", self.patterns.len())
    }
}

impl Pattern for OrPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Or
    }
}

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

impl AstNode for WildcardPattern {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Pattern
    }
}

impl fmt::Display for WildcardPattern {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "WildcardPattern")
    }
}

impl Pattern for WildcardPattern {
    fn pattern_kind(&self) -> PatternKind {
        PatternKind::Wildcard
    }
}
