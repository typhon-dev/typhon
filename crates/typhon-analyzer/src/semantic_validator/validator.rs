//! Semantic validation pass state and dispatch.

use typhon_ast::ast::AST;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::modules::Module;
use typhon_ast::node::{NodeID, NodeKind};
use typhon_ast::statements::{BreakStmt, ContinueStmt, ForStmt, ReturnStmt, WhileStmt};
use typhon_ast::visitor::ASTVisitor;

use crate::analysis::DeadCodeWarning;
use crate::error::SemanticError;
use crate::symbol::SymbolTable;

/// Semantic validator visitor.
///
/// Validates context-dependent semantic rules during AST traversal.
#[derive(Debug)]
pub struct SemanticValidator<'ast> {
    /// Reference to the AST
    pub(super) ast: &'ast AST,
    /// Validation context
    pub(super) context: ValidationContext,
    /// Collected errors
    pub(super) errors: Vec<SemanticError>,
    /// Reference to the symbol table
    pub(super) symbol_table: &'ast SymbolTable,
    /// Collected warnings
    pub(super) warnings: Vec<DeadCodeWarning>,
}

impl<'ast> SemanticValidator<'ast> {
    /// Creates a new semantic validator.
    #[must_use]
    pub const fn new(ast: &'ast AST, symbol_table: &'ast SymbolTable) -> Self {
        Self {
            ast,
            context: ValidationContext::new(),
            errors: vec![],
            symbol_table,
            warnings: vec![],
        }
    }

    /// Consumes the validator and returns collected errors.
    #[must_use]
    pub fn into_errors(self) -> Vec<SemanticError> {
        self.errors
    }

    /// Consumes the validator and returns collected errors and warnings.
    #[must_use]
    pub fn into_results(self) -> (Vec<SemanticError>, Vec<DeadCodeWarning>) {
        (self.errors, self.warnings)
    }

    /// Visits a node by its arena ID.
    pub(super) fn visit(&mut self, node_id: NodeID) -> Option<()> {
        self.visit_any(node_id)
    }

    /// Validates semantic rules for a module.
    ///
    /// This is the main entry point for semantic validation.
    ///
    /// ## Errors
    ///
    /// Returns semantic errors if validation fails. Warnings are collected but don't
    /// cause validation to fail.
    pub fn validate(
        ast: &'ast AST,
        symbol_table: &'ast SymbolTable,
        module_id: NodeID,
    ) -> Result<Vec<DeadCodeWarning>, Vec<SemanticError>> {
        let mut validator = Self::new(ast, symbol_table);

        // Visit the module to perform validation
        validator.visit_any(module_id);

        let (errors, warnings) = validator.into_results();

        if errors.is_empty() { Ok(warnings) } else { Err(errors) }
    }
}

impl ASTVisitor for SemanticValidator<'_> {
    type Output = ();

    fn ast(&self) -> &AST {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeID) -> Option<Self::Output> {
        let node = self.ast.get_node(node_id)?;

        match node.kind {
            NodeKind::Module => self.visit_as::<Module>(node_id).ok(),
            NodeKind::Statement => {
                if self
                    .visit_as::<BreakStmt>(node_id)
                    .or_else(|_| self.visit_as::<ContinueStmt>(node_id))
                    .or_else(|_| self.visit_as::<ReturnStmt>(node_id))
                    .or_else(|_| self.visit_as::<ForStmt>(node_id))
                    .or_else(|_| self.visit_as::<WhileStmt>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            NodeKind::Declaration => {
                if self.visit_as::<FunctionDecl>(node_id) == Ok(()) {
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

/// Validation context tracking.
#[derive(Debug, Clone)]
pub(super) struct ValidationContext {
    /// Current function nesting depth (0 = not in function)
    function_depth: usize,
    /// Current loop nesting depth (0 = not in loop)
    loop_depth: usize,
}

impl ValidationContext {
    /// Creates a new validation context.
    pub(super) const fn new() -> Self {
        Self { function_depth: 0, loop_depth: 0 }
    }

    /// Enters a function context.
    pub(super) const fn enter_function(&mut self) {
        self.function_depth += 1;
    }

    /// Enters a loop context.
    pub(super) const fn enter_loop(&mut self) {
        self.loop_depth += 1;
    }

    /// Exits a function context.
    pub(super) const fn exit_function(&mut self) {
        if self.function_depth > 0 {
            self.function_depth -= 1;
        }
    }

    /// Exits a loop context.
    pub(super) const fn exit_loop(&mut self) {
        if self.loop_depth > 0 {
            self.loop_depth -= 1;
        }
    }

    /// Returns true if currently in a function.
    pub(super) const fn in_function(&self) -> bool {
        self.function_depth > 0
    }

    /// Returns true if currently in a loop.
    pub(super) const fn in_loop(&self) -> bool {
        self.loop_depth > 0
    }
}
