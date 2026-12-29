//! Comprehension expression node types.
//!
//! This module contains comprehension expressions and their shared generator clauses.

use std::fmt;

use crate::node::{ASTNode, NodeID, NodeKind};

/// A common trait for all comprehension expressions
pub trait Comprehension: ASTNode {
    /// Returns the element or key-value expressions for the comprehension
    fn element(&self) -> NodeID;

    /// Returns the list of generators (for clauses) in the comprehension
    fn generators(&self) -> &[ComprehensionFor];
}

/// Represents a comprehension component: `(for x in y if z)`
#[derive(Debug, Clone)]
pub struct ComprehensionFor {
    /// The condition expressions (e.g. `z` in `for x in y if z`)
    pub ifs: Vec<NodeID>,
    /// The iterable expression (e.g. `y` in `for x in y`)
    pub iter: NodeID,
    /// The target expression for the iteration (e.g. `x` in `for x in y`)
    pub target: NodeID,
}

impl ComprehensionFor {
    /// Creates a new for clause for a comprehension
    #[must_use]
    pub const fn new(target: NodeID, iter: NodeID, ifs: Vec<NodeID>) -> Self {
        Self { ifs, iter, target }
    }

    /// Returns a list of children nodes
    #[must_use]
    pub fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.target, self.iter];

        children.extend_from_slice(&self.ifs);

        children
    }
}

impl fmt::Display for ComprehensionFor {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "for _ in _ with {} conditions", self.ifs.len())
    }
}

/// Represents a dictionary comprehension expression in the AST
/// (e.g. `{k: v for k, v in zip(keys, values)}`)
#[derive(Debug, Clone)]
pub struct DictComprehensionExpr {
    /// The generators (for clauses) in the comprehension
    pub generators: Vec<ComprehensionFor>,
    /// The key expression (e.g. `k` in `{k: v for k, v in zip(keys, values)}`)
    pub key: NodeID,
    /// The value expression (e.g. `v` in `{k: v for k, v in zip(keys, values)}`)
    pub value: NodeID,
}

impl DictComprehensionExpr {
    /// Creates a new dictionary comprehension expression
    #[must_use]
    pub const fn new(key: NodeID, value: NodeID, generators: Vec<ComprehensionFor>) -> Self {
        Self { generators, key, value }
    }
}

impl ASTNode for DictComprehensionExpr {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.key, self.value];

        for generator in &self.generators {
            children.append(&mut generator.children());
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl Comprehension for DictComprehensionExpr {
    fn element(&self) -> NodeID {
        self.key
    }

    fn generators(&self) -> &[ComprehensionFor] {
        &self.generators
    }
}

impl fmt::Display for DictComprehensionExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "DictComprehension(generators: {})", self.generators.len())
    }
}

/// Represents a generator expression in the AST
/// (e.g. `(x for x in range(10))`)
#[derive(Debug, Clone)]
pub struct GeneratorExpr {
    /// The element expression (e.g. `x` in `(x for x in range(10))`)
    pub element: NodeID,
    /// The generators (for clauses) in the comprehension
    pub generators: Vec<ComprehensionFor>,
}

impl GeneratorExpr {
    /// Creates a new generator expression
    #[must_use]
    pub const fn new(element: NodeID, generators: Vec<ComprehensionFor>) -> Self {
        Self { element, generators }
    }
}

impl ASTNode for GeneratorExpr {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.element];

        for generator in &self.generators {
            children.append(&mut generator.children());
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl Comprehension for GeneratorExpr {
    fn element(&self) -> NodeID {
        self.element
    }

    fn generators(&self) -> &[ComprehensionFor] {
        &self.generators
    }
}

impl fmt::Display for GeneratorExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Generator(generators: {})", self.generators.len())
    }
}

/// Represents a list comprehension expression in the AST
/// (e.g. `[x for x in range(10) if x % 2 == 0]`)
#[derive(Debug, Clone)]
pub struct ListComprehensionExpr {
    /// The element expression (e.g. `x` in `[x for x in range(10)]`)
    pub element: NodeID,
    /// The generators (for clauses) in the comprehension
    pub generators: Vec<ComprehensionFor>,
}

impl ListComprehensionExpr {
    /// Creates a new list comprehension expression
    #[must_use]
    pub const fn new(element: NodeID, generators: Vec<ComprehensionFor>) -> Self {
        Self { element, generators }
    }
}

impl ASTNode for ListComprehensionExpr {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.element];

        for generator in &self.generators {
            children.append(&mut generator.children());
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl Comprehension for ListComprehensionExpr {
    fn element(&self) -> NodeID {
        self.element
    }

    fn generators(&self) -> &[ComprehensionFor] {
        &self.generators
    }
}

impl fmt::Display for ListComprehensionExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ListComprehension(generators: {})", self.generators.len())
    }
}

/// Represents a set comprehension expression in the AST
/// (e.g. `{x*2 for x in range(5)}`)
#[derive(Debug, Clone)]
pub struct SetComprehensionExpr {
    /// The element expression (e.g. `x*2` in `{x*2 for x in range(5)}`)
    pub element: NodeID,
    /// The generators (for clauses) in the comprehension
    pub generators: Vec<ComprehensionFor>,
}

impl SetComprehensionExpr {
    /// Creates a new set comprehension expression
    #[must_use]
    pub const fn new(element: NodeID, generators: Vec<ComprehensionFor>) -> Self {
        Self { element, generators }
    }
}

impl ASTNode for SetComprehensionExpr {
    fn children(&self) -> Vec<NodeID> {
        let mut children = vec![self.element];

        for generator in &self.generators {
            children.append(&mut generator.children());
        }

        children
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Expression
    }
}

impl Comprehension for SetComprehensionExpr {
    fn element(&self) -> NodeID {
        self.element
    }

    fn generators(&self) -> &[ComprehensionFor] {
        &self.generators
    }
}

impl fmt::Display for SetComprehensionExpr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SetComprehension(generators: {})", self.generators.len())
    }
}
