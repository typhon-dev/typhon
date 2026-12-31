//! AST arena allocator for efficient node management.
//!
//! This module provides the core AST arena that manages allocation and lookup
//! for all AST nodes using generation-based safety.

use std::any::type_name;

use typhon_source::types::Span;

use crate::node::{AnyNode, AstNode, Node, NodeId, NodeKind};
use crate::symbols::{Interner, SymbolId};
use crate::visitor::{VisitorError, VisitorResult};

/// An arena for allocating AST nodes.
///
/// The `Ast` stores nodes in reusable slots and provides methods for allocating
/// and accessing nodes with generation-based safety to prevent use-after-free bugs.
#[derive(Debug)]
pub struct Ast {
    /// Free list for O(1) slot reuse (indices of freed slots).
    free_list: Vec<u32>,
    /// Interned strings used by AST nodes.
    interner: Interner,
    /// Metadata for each slot (generation counter and occupancy status).
    metadata: Vec<SlotMetadata>,
    /// Storage for nodes with associated metadata.
    nodes: Vec<Option<Node>>,
    /// The root node of the AST, if any.
    root: Option<NodeId>,
}

impl Ast {
    /// Creates a new empty AST arena.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            free_list: vec![],
            interner: Interner::new(),
            metadata: vec![],
            nodes: vec![],
            root: None,
        }
    }

    /// Creates a new AST arena with the given initial capacity.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            interner: Interner::new_with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
            metadata: Vec::with_capacity(capacity),
            free_list: vec![],
            root: None,
        }
    }

    /// Allocates a new node in the arena with O(1) slot allocation.
    ///
    /// Uses a free list to achieve constant-time allocation by reusing freed slots.
    /// Generation counters prevent use-after-free bugs.
    ///
    /// ## Panics
    ///
    /// Panics if the arena already contains more nodes than can be addressed by a [`NodeId`].
    pub fn alloc_node(&mut self, kind: NodeKind, data: AnyNode, span: Span) -> NodeId {
        let (index, generation) = if let Some(free_index) = self.free_list.pop() {
            // Reuse a freed slot - use its current generation
            let metadata = &self.metadata[free_index as usize];

            (free_index, metadata.generation)
        } else {
            // No free slots - allocate a new one
            let index = u32::try_from(self.nodes.len())
                .expect("AST arena cannot address more than u32::MAX nodes");

            self.nodes.push(None);
            self.metadata.push(SlotMetadata::new(true));

            (index, 1)
        };

        // Create and store the new node
        let node = Node { kind, data, span, parent: None };

        self.nodes[index as usize] = Some(node);
        self.metadata[index as usize].occupied = true;

        NodeId::new(index, generation)
    }

    /// Collects all nodes in post-order traversal.
    ///
    /// ## Arguments
    ///
    /// * `start_node` - The ID of the node to start traversal from.
    ///
    /// ## Returns
    ///
    /// A vector of `NodeId`s for all nodes in post-order traversal.
    #[must_use]
    pub fn collect_nodes_post_order(&self, start_node: NodeId) -> Vec<NodeId> {
        let mut result = vec![];
        let _ = self.traverse_post_order(start_node, &mut |node_id| {
            result.push(node_id);

            true // Continue traversal
        });

        result
    }

    /// Collects all nodes in pre-order traversal.
    ///
    /// ## Arguments
    ///
    /// * `start_node` - The ID of the node to start traversal from.
    ///
    /// ## Returns
    ///
    /// A vector of `NodeId`s for all nodes in pre-order traversal.
    #[must_use]
    pub fn collect_nodes_pre_order(&self, start_node: NodeId) -> Vec<NodeId> {
        let mut result = vec![];
        let _ = self.traverse_pre_order(start_node, &mut |node_id| {
            result.push(node_id);

            true // Continue traversal
        });

        result
    }

    /// Filters nodes that match a predicate in a pre-order traversal.
    ///
    /// This method visits all nodes in a pre-order traversal and returns a vector of
    /// `NodeId`s for those nodes that satisfy the provided predicate function.
    pub fn filter_nodes<F>(&self, start_node: NodeId, mut pred: F) -> Vec<NodeId>
    where F: FnMut(NodeId) -> bool {
        let mut results = vec![];
        let _ = self.traverse_pre_order(start_node, &mut |node_id| {
            if pred(node_id) {
                results.push(node_id);
            }

            true // Continue traversal
        });

        results
    }

    /// Finds the first node that matches a predicate in a pre-order traversal.
    ///
    /// This method visits nodes in a pre-order traversal and returns the first `NodeId`
    /// that satisfies the provided predicate function.
    pub fn find_node<F>(&self, start_node: NodeId, mut pred: F) -> Option<NodeId>
    where F: FnMut(NodeId) -> bool {
        let mut result = None;
        let _ = self.traverse_pre_order(start_node, &mut |node_id| {
            if pred(node_id) {
                result = Some(node_id);

                false // Stop traversal
            } else {
                true // Continue traversal
            }
        });

        result
    }

    /// Finds all nodes of a specific kind in the AST using pre-order traversal.
    ///
    /// ## Arguments
    ///
    /// * `start_node` - The ID of the node to start traversal from.
    /// * `node_kind` - The kind of nodes to find.
    ///
    /// ## Returns
    ///
    /// A vector of `NodeId`s for all nodes of the specified kind.
    #[must_use]
    pub fn find_nodes_of_kind(&self, start_node: NodeId, node_kind: NodeKind) -> Vec<NodeId> {
        let mut result = vec![];
        let _ = self.traverse_pre_order(start_node, &mut |node_id| {
            if let Some(node) = self.get_node(node_id)
                && node.kind == node_kind
            {
                result.push(node_id);
            }

            true // Continue traversal
        });

        result
    }

    /// Gets a strongly-typed reference to a specific node type from the AST by ID, with proper
    /// error handling.
    ///
    /// This enhanced version provides direct access to specific node types using the enum-based
    /// structure, eliminating the need for custom visitor implementations for simple node access
    /// patterns.
    ///
    /// ## Type Parameters
    ///
    /// - `T` - The specific node type to retrieve, such as `BinaryOpExpr`, `FunctionDecl`, etc.
    ///
    /// ## Arguments
    ///
    /// - `node_id` - The ID of the node to retrieve
    ///
    /// ## Returns
    ///
    /// A result containing a reference to the node of type `T`
    ///
    /// ## Errors
    ///
    /// This method returns a `VisitorError` in the following cases:
    ///
    /// - The node does not exist (`VisitorError::NodeNotFound`)
    /// - The node is not of the expected type (`VisitorError::TypeMismatch`)
    ///
    /// ## Example
    ///
    /// ```
    /// # use typhon_ast::ast::Ast;
    /// # use typhon_ast::node::NodeId;
    /// # use typhon_ast::expressions::BinaryOpExpr;
    /// # let mut ast = Ast::new();
    /// # let node_id = NodeId::new(0, 0);
    /// let binary_op = ast.get_as::<BinaryOpExpr>(node_id);
    /// ```
    ///
    /// ## Errors
    ///
    /// Returns an error if the node doesn't exist or the type doesn't match.
    pub fn get_as<T: 'static>(&self, node_id: NodeId) -> VisitorResult<&T> {
        let node = self.get_node(node_id).ok_or(VisitorError::NodeNotFound(node_id))?;

        node.data.get_as::<T>().map_err(|_msg| {
            let expected = type_name::<T>().to_string();
            let actual = format!("{:?}", node.kind);

            VisitorError::TypeMismatch { node_id, expected, actual }
        })
    }

    /// Gets a reference to a node by its ID with generation validation.
    ///
    /// Returns None if the node doesn't exist or the generation doesn't match,
    /// preventing access to stale nodes that have been removed and reused.
    #[must_use]
    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        if !self.node_exists(id) {
            return None;
        }

        self.nodes[id.index as usize].as_ref()
    }

    /// Gets a mutable reference to a node by its ID with generation validation.
    ///
    /// Returns None if the node doesn't exist or the generation doesn't match,
    /// preventing access to stale nodes that have been removed and reused.
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        if !self.node_exists(id) {
            return None;
        }

        self.nodes[id.index as usize].as_mut()
    }

    /// Returns the parent only if both node IDs are still live.
    #[must_use]
    pub fn get_parent(&self, id: NodeId) -> Option<NodeId> {
        self.get_node(id)?.parent.filter(|&parent| self.node_exists(parent))
    }

    /// Interns a string and returns its symbol identifier.
    ///
    /// ## Panics
    ///
    /// Panics if the interner already contains more strings than can be addressed by a
    /// [`SymbolId`].
    pub fn intern(&mut self, value: impl AsRef<str>) -> SymbolId {
        self.interner.intern(value)
    }

    /// Maps a function over all nodes in a post-order traversal.
    ///
    /// This method visits all nodes in a post-order traversal and applies the provided function
    /// to each node. It returns a vector containing the results of applying the function to each
    /// node.
    pub fn map_post_order<F, T>(&self, start_node: NodeId, f: F) -> Vec<T>
    where F: FnMut(NodeId) -> T {
        let mut results = vec![];
        let mut func = f;
        let _ = self.traverse_post_order(start_node, &mut |node_id| {
            results.push(func(node_id));

            true // Continue traversal
        });

        results
    }

    /// Maps a function over all nodes in a pre-order traversal.
    ///
    /// This method visits all nodes in a pre-order traversal and applies the provided function
    /// to each node. It returns a vector containing the results of applying the function to each
    /// node.
    pub fn map_pre_order<F, T>(&self, start_node: NodeId, f: F) -> Vec<T>
    where F: FnMut(NodeId) -> T {
        let mut results = vec![];
        let mut func = f;
        let _ = self.traverse_pre_order(start_node, &mut |node_id| {
            results.push(func(node_id));

            true // Continue traversal
        });

        results
    }

    /// Returns the number of nodes currently stored in the arena.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_some()).count()
    }

    /// Checks whether the slot is occupied by this generation of the node.
    #[must_use]
    pub const fn node_exists(&self, id: NodeId) -> bool {
        let index = id.index as usize;

        if index >= self.metadata.len() {
            return false;
        }

        let slot = &self.metadata.as_slice()[index];

        slot.occupied && slot.generation == id.generation
    }

    /// Removes a live node, clearing the root if it refers to this node.
    ///
    /// Advances the generation before reusing a slot. Exhausted slots are retired
    /// rather than wrapping to a previously issued ID.
    pub fn remove(&mut self, id: NodeId) -> bool {
        if !self.node_exists(id) {
            return false;
        }

        let index = id.index as usize;

        self.nodes[index] = None;

        if self.root == Some(id) {
            self.root = None;
        }

        let slot = &mut self.metadata[index];

        slot.occupied = false;

        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free_list.push(id.index);
        }

        true
    }

    /// Resolves a symbol identifier to its interned string.
    #[must_use]
    pub fn resolve(&self, symbol: SymbolId) -> Option<&str> {
        self.interner.get(symbol)
    }

    /// Returns the root node of the AST, if any.
    #[must_use]
    pub const fn root(&self) -> Option<NodeId> {
        self.root
    }

    /// Sets the parent of a node, returning `false` without changing the link if either ID
    /// is missing or stale.
    pub fn set_parent(&mut self, child: NodeId, parent: NodeId) -> bool {
        if !self.node_exists(parent) {
            return false;
        }

        let Some(node) = self.get_node_mut(child) else {
            return false;
        };

        node.parent = Some(parent);

        true
    }

    /// Sets the root node of the AST, ignoring missing or stale IDs.
    pub const fn set_root(&mut self, root: NodeId) {
        if self.node_exists(root) {
            self.root = Some(root);
        }
    }

    /// Performs a post-order traversal of the AST starting from the given node.
    /// Post-order traversal visits the children first, then the current node.
    ///
    /// ## Arguments
    ///
    /// * `node_id` - The ID of the node to start traversal from.
    /// * `visit_fn` - A function that is called for each node during traversal.
    ///
    /// ## Returns
    ///
    /// Returns true if the traversal completed successfully, false if it was aborted.
    pub fn traverse_post_order<F>(&self, node_id: NodeId, visit_fn: &mut F) -> bool
    where F: FnMut(NodeId) -> bool {
        // Get the node's children
        let Some(node) = self.get_node(node_id) else {
            return false;
        };

        // Visit each child in post-order
        for child_id in node.data.children() {
            if !self.traverse_post_order(child_id, visit_fn) {
                return false;
            }
        }

        // Visit the current node last
        visit_fn(node_id)
    }

    /// Performs a pre-order traversal of the AST starting from the given node.
    /// Pre-order traversal visits the current node first, then its children.
    ///
    /// ## Arguments
    ///
    /// * `node_id` - The ID of the node to start traversal from.
    /// * `visit_fn` - A function that is called for each node during traversal.
    ///
    /// ## Returns
    ///
    /// Returns true if the traversal completed successfully, false if it was aborted.
    pub fn traverse_pre_order<F>(&self, node_id: NodeId, visit_fn: &mut F) -> bool
    where F: FnMut(NodeId) -> bool {
        let Some(node) = self.get_node(node_id) else {
            return false;
        };

        if !visit_fn(node_id) {
            return false;
        }

        // Visit each child in pre-order
        for child_id in node.data.children() {
            if !self.traverse_pre_order(child_id, visit_fn) {
                return false;
            }
        }

        true
    }

    /// Returns the expression inside any enclosing parentheses without changing the syntax tree.
    #[must_use]
    pub fn ungrouped(&self, mut id: NodeId) -> NodeId {
        while let Some(AnyNode::GroupingExpr(group)) = self.get_node(id).map(|node| &node.data) {
            id = group.expression;
        }

        id
    }

    /// Visits an AST node recursively using a visitor function.
    ///
    /// This method applies the visitor function to the node and all its children
    /// in a pre-order traversal. It stops when the visitor function returns false.
    pub fn visit_with<F>(&self, node_id: NodeId, mut visitor: F) -> bool
    where F: FnMut(&Node) -> bool {
        // Get the node
        let Some(node) = self.get_node(node_id) else {
            return false;
        };

        // Visit the node
        if !visitor(node) {
            return false;
        }

        // Visit all children
        for child_id in node.data.children() {
            if !self.visit_with(child_id, |node| visitor(node)) {
                return false;
            }
        }

        true
    }
}

impl Default for Ast {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for Ast {
    fn drop(&mut self) {
        // Clear all node references to avoid any potential issues
        self.nodes.fill(None);
    }
}

/// Metadata for a single slot in the node arena.
///
/// Tracks the generation counter and occupancy status for each slot.
/// The generation counter is incremented each time a slot is reused,
/// preventing use-after-free bugs when old `NodeId`s reference removed nodes.
#[derive(Debug, Clone, Copy)]
struct SlotMetadata {
    /// Generation counter for this slot (incremented on removal)
    generation: u32,
    /// Whether this slot currently contains a node
    occupied: bool,
}

impl SlotMetadata {
    /// Creates new slot metadata with generation 1 and the specified occupancy
    const fn new(occupied: bool) -> Self {
        Self { generation: 1, occupied }
    }
}

#[cfg(test)]
mod tests {
    use typhon_source::types::Span;

    use super::Ast;
    use crate::node::{AnyNode, NodeId, NodeKind};
    use crate::statements::PassStmt;

    #[test]
    fn exhausted_slot_never_wraps_to_the_placeholder_generation() {
        let mut ast = Ast::new();
        let span = Span::new(0, 4);
        let first = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt), span);
        let last = NodeId::new(first.index(), u32::MAX);

        // Reach the final generation without billions of remove/allocate cycles.
        ast.metadata[first.index() as usize].generation = last.generation();

        assert!(ast.remove(last));

        let next = ast.alloc_node(NodeKind::Statement, AnyNode::PassStmt(PassStmt), span);

        assert!(!ast.node_exists(NodeId::placeholder()));
        assert!(!ast.node_exists(last));
        assert_ne!(next.index(), first.index());
        assert!(ast.node_exists(next));
    }
}
