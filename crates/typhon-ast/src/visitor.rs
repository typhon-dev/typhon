//! ## AST visitor pattern implementation
//!
//! This module provides a typed visitor pattern for traversing and analyzing the AST.
//! The implementation avoids trait-object dispatch and instead uses generics with the
//! arena-based node identifiers.
//!
//! ## Architecture
//!
//! Visitors receive `NodeId` values rather than direct references, and dispatch is
//! performed by type parameter (`visit_as::<N>()`) rather than by runtime match on
//! a big enum of visit methods.
//!
//! ## Core Traits
//!
//! ### [`AstVisitor`]
//!
//! Generic visitor with an associated [`Output`](AstVisitor::Output) type. Provides
//! the untyped [`visit_any`](AstVisitor::visit_any) entry point plus the typed
//! [`visit_as`](AstVisitor::visit_as) and [`visit_children`](AstVisitor::visit_children)
//! helpers.
//!
//! ### [`VisitNode<N>`]
//!
//! Handles a single concrete AST node type `N`. Implemented per node type on each
//! visitor, giving a per-node handler without a large `visit_*` method table.
//!
//! ## Usage Example
//!
//! ```ignore
//! use typhon_ast::ast::Ast;
//! use typhon_ast::modules::{Module};
//! use typhon_ast::node::NodeId;
//! use typhon_ast::visitor::{AstVisitor, VisitNode, VisitorResult};
//!
//! struct ModulePrinter<'ast> {
//!     ast: &'ast AST,
//! }
//!
//! impl AstVisitor for ModulePrinter<'_> {
//!     type Output = ();
//!
//!     fn ast(&self) -> &Ast { self.ast }
//!
//!     fn visit_any(&mut self, node_id: NodeId) -> Option<Self::Output> {
//!         self.visit_as::<Module>(node_id).ok()
//!     }
//! }
//!
//! impl VisitNode<Module> for ModulePrinter<'_> {
//!     fn visit_node(&mut self, _node_id: NodeId, _module: &Module) -> VisitorResult<()> {
//!         Ok(())
//!     }
//! }
//! ```

use std::{error, fmt};

use crate::ast::Ast;
use crate::node::{AstNode, NodeId};

/// Generic typed visitor for AST traversal.
pub trait AstVisitor {
    /// The value produced by node visits.
    type Output;

    /// Returns the AST being traversed.
    fn ast(&self) -> &Ast;

    /// Visits any node by its arena identifier.
    fn visit_any(&mut self, node_id: NodeId) -> Option<Self::Output>;

    /// Visits a node as a specific concrete node type.
    ///
    /// ## Errors
    ///
    /// Returns a visitor error when the node does not exist, has the wrong type,
    /// or the typed node handler fails.
    fn visit_as<N>(&mut self, node_id: NodeId) -> VisitorResult<Self::Output>
    where
        Self: VisitNode<N>,
        N: AstNode + Clone + 'static, {
        let node = self.ast().get_as::<N>(node_id)?.clone();

        <Self as VisitNode<N>>::visit_node(self, node_id, &node)
    }

    /// Visits all children of a node.
    ///
    /// ## Errors
    ///
    /// Returns a visitor error if `node_id` does not exist.
    fn visit_children(&mut self, node_id: NodeId) -> VisitorResult<()> {
        let children = self
            .ast()
            .get_node(node_id)
            .ok_or(VisitorError::NodeNotFound(node_id))?
            .data
            .children();

        for child_id in children {
            self.visit_any(child_id);
        }

        Ok(())
    }
}

/// Visits one concrete AST node type.
pub trait VisitNode<N>: AstVisitor
where N: AstNode {
    /// Visits `node` with its arena identifier.
    ///
    /// ## Errors
    ///
    /// Returns a visitor error when the node-specific visit fails.
    fn visit_node(&mut self, node_id: NodeId, node: &N) -> VisitorResult<Self::Output>;
}

/// Error type for visitor operations
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisitorError {
    /// Custom error with message
    Custom(String),
    /// Node not found in the AST
    NodeNotFound(NodeId),
    /// Node type mismatch
    TypeMismatch {
        /// Actual node kind
        actual: String,
        /// Expected node kind
        expected: String,
        /// The node ID that caused the mismatch
        node_id: NodeId,
    },
}

impl fmt::Display for VisitorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Custom(message) => write!(formatter, "{message}"),
            Self::NodeNotFound(id) => write!(formatter, "Node not found: {id}"),
            Self::TypeMismatch { actual, expected, node_id } => {
                write!(
                    formatter,
                    "Type mismatch for node {node_id}: expected {expected}, got {actual}"
                )
            }
        }
    }
}

impl error::Error for VisitorError {}

/// Result type for visitor operations
pub type VisitorResult<T> = Result<T, VisitorError>;
