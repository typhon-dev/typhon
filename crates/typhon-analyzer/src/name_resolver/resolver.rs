//! Name resolution visitor for resolving identifier references.
//!
//! This visitor performs the second pass of semantic analysis by:
//! - Resolving all identifier references to their symbol definitions
//! - Performing scope chain lookup to find definitions
//! - Tracking variable captures for closures
//! - Resolving type annotations to Type instances
//! - Detecting undefined name errors
//! - Marking symbols as used when referenced

use typhon_ast::ast::AST;
use typhon_ast::declarations::{ClassDecl, FunctionDecl, VariableDecl};
use typhon_ast::expressions::{AttributeExpr, CallExpr, LambdaExpr, SubscriptionExpr, VariableExpr};
use typhon_ast::identifiers::BasicIdent;
use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::{NodeID, NodeKind};
use typhon_ast::statements::{
    AssignmentStmt,
    ForStmt,
    GlobalStmt,
    NonlocalStmt,
    ReturnStmt,
    WithStmt,
};
use typhon_ast::types::{CallableType, GenericType, UnionType};
use typhon_ast::visitor::ASTVisitor;
use typhon_source::types::Span;

use crate::error::SemanticError;
use crate::symbol::{ScopeID, Symbol, SymbolTable};
use crate::types::{Type, TypeEnvironment};

/// Visitor that resolves name references and performs closure analysis.
///
/// This visitor implements the second phase of semantic analysis by:
/// - Resolving identifier references to their definitions
/// - Tracking variable captures for closures
/// - Resolving type annotations
/// - Detecting undefined names
#[derive(Debug)]
pub struct NameResolver<'ast> {
    /// Reference to the AST being analyzed
    pub(super) ast: &'ast AST,
    /// Current function scope (for closure analysis)
    pub(super) current_function: Option<ScopeID>,
    /// Collected errors during traversal
    pub(super) errors: Vec<SemanticError>,
    /// The symbol table
    pub(super) symbol_table: &'ast mut SymbolTable,
    /// The type environment for storing resolved types
    pub(super) type_env: &'ast mut TypeEnvironment,
}

impl<'ast> NameResolver<'ast> {
    /// Creates a new name resolver visitor.
    pub const fn new(
        ast: &'ast AST,
        symbol_table: &'ast mut SymbolTable,
        type_env: &'ast mut TypeEnvironment,
    ) -> Self {
        Self { ast, current_function: None, errors: vec![], symbol_table, type_env }
    }

    /// Resolves names in a module, returning any errors found.
    ///
    /// ## Errors
    ///
    /// Returns collected semantic errors if any were found during resolution.
    pub fn resolve(mut self, module_id: NodeID) -> Result<(), Vec<SemanticError>> {
        // Visit the module to resolve all names
        self.visit_any(module_id);

        // Return errors if any were collected
        if !self.errors.is_empty() {
            return Err(self.errors);
        }

        Ok(())
    }

    /// Visits a node by its arena ID.
    pub(super) fn visit(&mut self, node_id: NodeID) -> Option<()> {
        self.visit_any(node_id)
    }

    /// Looks up a symbol by name and modifies it.
    ///
    /// This is a helper method that finds a symbol in the scope chain and applies
    /// a modification function to it. This avoids borrow checker issues with
    /// returning mutable references from different scopes.
    pub(super) fn modify_symbol<F>(&mut self, name: &str, f: F) -> bool
    where F: FnOnce(&mut Symbol) {
        // Get the current scope
        let Some(scope_id) = self.symbol_table.current_scope() else {
            return false;
        };

        // Collect the scope chain first
        let mut scope_chain = vec![];
        let mut current = Some(scope_id);

        while let Some(sid) = current {
            scope_chain.push(sid);

            if let Some(scope) = self.symbol_table.get_scope(sid) {
                current = scope.parent;
            } else {
                break;
            }
        }

        // Try to find and modify the symbol
        for sid in scope_chain {
            if let Some(scope) = self.symbol_table.get_scope_mut(sid)
                && let Some(symbol) = scope.get_symbol_mut(name)
            {
                f(symbol);

                return true;
            }
        }

        false
    }

    /// Resolves a type annotation node to a Type.
    ///
    /// This converts AST type nodes to internal Type enum values.
    pub(super) fn resolve_type_annotation(
        &mut self,
        type_node_id: NodeID,
    ) -> Result<Type, SemanticError> {
        let node = self.ast.get_node(type_node_id).ok_or_else(|| SemanticError::InvalidScope {
            message: format!("Type node {type_node_id} not found"),
            span: Span::default(),
        })?;

        // Check the node kind
        match node.kind {
            NodeKind::Type => {
                // Try different type node types
                if let Ok(union_type) = self.ast.get_as::<UnionType>(type_node_id) {
                    // Union type - resolve all member types
                    let mut types = vec![];
                    for &type_id in &union_type.type_ids {
                        types.push(self.resolve_type_annotation(type_id)?);
                    }

                    return Ok(Type::Union(types));
                }

                if let Ok(generic_type) = self.ast.get_as::<GenericType>(type_node_id) {
                    // Generic type like List[int], Dict[str, int]
                    let base_type = self.resolve_type_annotation(generic_type.base_id)?;

                    // Handle common generic types
                    if let Type::Class { name, .. } = base_type {
                        match name.as_str() {
                            "list" | "List" => {
                                if generic_type.arg_ids.len() == 1 {
                                    let elem_type =
                                        self.resolve_type_annotation(generic_type.arg_ids[0])?;

                                    return Ok(Type::List(Box::new(elem_type)));
                                }
                            }
                            "dict" | "Dict" => {
                                if generic_type.arg_ids.len() == 2 {
                                    let key_type =
                                        self.resolve_type_annotation(generic_type.arg_ids[0])?;
                                    let val_type =
                                        self.resolve_type_annotation(generic_type.arg_ids[1])?;

                                    return Ok(Type::Dict(Box::new(key_type), Box::new(val_type)));
                                }
                            }
                            "set" | "Set" if generic_type.arg_ids.len() == 1 => {
                                let elem_type =
                                    self.resolve_type_annotation(generic_type.arg_ids[0])?;

                                return Ok(Type::Set(Box::new(elem_type)));
                            }
                            _ => {}
                        }
                    }
                }

                if let Ok(callable_type) = self.ast.get_as::<CallableType>(type_node_id) {
                    // Function type
                    let mut param_types = vec![];

                    for &param_id in &callable_type.param_ids {
                        param_types.push(self.resolve_type_annotation(param_id)?);
                    }

                    let return_type = self.resolve_type_annotation(callable_type.return_type_id)?;

                    return Ok(Type::Function {
                        params: param_types,
                        return_type: Box::new(return_type),
                    });
                }

                // Fall through to identifier check
                Ok(Type::Any)
            }
            NodeKind::Identifier => {
                // Simple type name like "int", "str", etc.
                if let Ok(ident) = self.ast.get_as::<BasicIdent>(type_node_id)
                    && let Some(name) = self.ast.resolve(ident.name)
                {
                    return Ok(Self::type_name_to_type(name));
                }

                Ok(Type::Any)
            }
            NodeKind::Expression => {
                // Handle variable expressions for simple type names (e.g., "str", "int")
                // or base types in subscriptions (e.g., "list" in "list[int]")
                if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(type_node_id)
                    && let Some(name) = self.ast.resolve(var_expr.name)
                {
                    return Ok(Self::type_name_to_type(name));
                }

                // Type annotations can be subscription expressions like list[int]
                if let Ok(subscript) = self.ast.get_as::<SubscriptionExpr>(type_node_id) {
                    // Resolve the base (e.g., "list")
                    let base_type = self.resolve_type_annotation(subscript.value)?;

                    // Handle common generic types
                    if let Type::Class { name, .. } = base_type {
                        match name.as_str() {
                            "list" | "List" => {
                                let elem_type = self.resolve_type_annotation(subscript.index)?;

                                return Ok(Type::List(Box::new(elem_type)));
                            }
                            "dict" | "Dict" => {
                                // For dict, slice should be a tuple of two types
                                // For now, just handle simple case
                                // TODO: Handle tuple slice for Dict[K, V]
                                return Ok(Type::Any);
                            }
                            "set" | "Set" => {
                                let elem_type = self.resolve_type_annotation(subscript.index)?;

                                return Ok(Type::Set(Box::new(elem_type)));
                            }
                            _ => {}
                        }
                    }
                }
                Ok(Type::Any)
            }
            _ => Ok(Type::Any),
        }
    }

    /// Converts a type name string to a Type enum value.
    fn type_name_to_type(name: &str) -> Type {
        match name {
            "int" => Type::Int,
            "float" => Type::Float,
            "str" => Type::Str,
            "bool" => Type::Bool,
            "bytes" => Type::Bytes,
            "None" => Type::None,
            "Any" => Type::Any,
            "Never" => Type::Never,
            other => Type::Class { name: other.to_string(), type_params: vec![] },
        }
    }
}

impl ASTVisitor for NameResolver<'_> {
    type Output = ();

    fn ast(&self) -> &AST {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeID) -> Option<Self::Output> {
        // Get node and dispatch based on kind
        let node = self.ast.get_node(node_id)?;

        match node.kind {
            NodeKind::Module => self.visit_as::<Module>(node_id).ok(),
            NodeKind::Expression => {
                if self
                    .visit_as::<VariableExpr>(node_id)
                    .or_else(|_| self.visit_as::<AttributeExpr>(node_id))
                    .or_else(|_| self.visit_as::<CallExpr>(node_id))
                    .or_else(|_| self.visit_as::<LambdaExpr>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            NodeKind::Statement => {
                if self
                    .visit_as::<AssignmentStmt>(node_id)
                    .or_else(|_| self.visit_as::<ForStmt>(node_id))
                    .or_else(|_| self.visit_as::<WithStmt>(node_id))
                    .or_else(|_| self.visit_as::<ReturnStmt>(node_id))
                    .or_else(|_| self.visit_as::<GlobalStmt>(node_id))
                    .or_else(|_| self.visit_as::<NonlocalStmt>(node_id))
                    .or_else(|_| self.visit_as::<ImportStmt>(node_id))
                    .or_else(|_| self.visit_as::<FromImportStmt>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            NodeKind::Declaration => {
                if self
                    .visit_as::<FunctionDecl>(node_id)
                    .or_else(|_| self.visit_as::<ClassDecl>(node_id))
                    .or_else(|_| self.visit_as::<VariableDecl>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            _ => {
                self.visit_children(node_id).ok()?;

                Some(())
            }
        }
    }
}
