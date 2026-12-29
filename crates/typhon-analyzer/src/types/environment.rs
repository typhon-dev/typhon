//! Type environment for tracking type information during analysis.

use rustc_hash::FxHashMap;
use typhon_ast::node::NodeId;

use super::r#type::{Type, TypeId};

/// Type environment tracking type information during analysis.
///
/// The type environment maintains mappings from AST nodes to their inferred
/// or annotated types, and manages type storage.
#[derive(Debug, Clone)]
pub struct TypeEnvironment {
    /// Map from AST node ID to type ID.
    node_types: FxHashMap<NodeId, TypeId>,
    /// Map from type variables to their substituted types.
    #[expect(dead_code, reason = "TODO: Reserved for future type inference implementation")]
    substitutions: FxHashMap<String, TypeId>,
    /// Storage for all types, indexed by `TypeId`.
    types: Vec<Type>,
}

impl TypeEnvironment {
    /// Creates a new empty type environment.
    #[must_use]
    pub fn new() -> Self {
        Self {
            node_types: FxHashMap::default(),
            substitutions: FxHashMap::default(),
            types: vec![],
        }
    }

    /// Adds a type to the environment and returns its ID.
    pub fn add_type(&mut self, ty: Type) -> TypeId {
        let id = TypeId::new(self.types.len());

        self.types.push(ty);

        id
    }

    /// Gets the type ID for an AST node.
    #[must_use]
    pub fn get_node_type(&self, node_id: NodeId) -> Option<TypeId> {
        self.node_types.get(&node_id).copied()
    }

    /// Gets a type by its ID.
    #[must_use]
    pub fn get_type(&self, type_id: TypeId) -> Option<&Type> {
        self.types.get(type_id.value())
    }

    /// Sets the type for an AST node.
    pub fn set_node_type(&mut self, node_id: NodeId, type_id: TypeId) {
        let _ = self.node_types.insert(node_id, type_id);
    }
}

impl Default for TypeEnvironment {
    fn default() -> Self {
        Self::new()
    }
}
