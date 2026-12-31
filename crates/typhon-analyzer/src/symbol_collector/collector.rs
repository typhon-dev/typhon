//! Symbol collection pass state and dispatch.

use typhon_ast::ast::Ast;
use typhon_ast::declarations::{
    AsyncFunctionDecl,
    ClassDecl,
    FunctionDecl,
    TypeDecl,
    VariableDecl,
};
use typhon_ast::expressions::{
    DictComprehensionExpr,
    GeneratorExpr,
    LambdaExpr,
    ListComprehensionExpr,
    SetComprehensionExpr,
    VariableExpr,
};
use typhon_ast::identifiers::{BasicIdent, ParameterIdent};
use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::{NodeId, NodeKind};
use typhon_ast::statements::{
    AnnotatedAssignmentStmt,
    AssignmentStmt,
    AsyncForStmt,
    AsyncWithStmt,
    ForStmt,
    IfStmt,
    TryStmt,
    WhileStmt,
    WithStmt,
};
use typhon_ast::visitor::AstVisitor;

use crate::error::SemanticError;
use crate::symbol::{ScopeId, ScopeKind, Symbol, SymbolKind, SymbolTable};

/// Visitor that collects symbol declarations and builds the scope hierarchy.
///
/// This visitor implements the first phase of semantic analysis by:
/// - Traversing the AST in pre-order
/// - Creating scopes for module, functions, classes, and blocks
/// - Collecting symbols from all declarations
/// - Handling Python-specific scoping rules (hoisting, etc.)
/// - Detecting duplicate symbol definitions
#[derive(Debug)]
pub struct SymbolCollector<'ast> {
    /// Reference to the AST being analyzed
    pub(super) ast: &'ast Ast,
    /// Current module name (if any)
    pub(super) current_module: Option<String>,
    /// Collected errors during traversal
    pub(super) errors: Vec<SemanticError>,
    /// The symbol table being built
    pub(super) symbol_table: SymbolTable,
}

impl<'ast> SymbolCollector<'ast> {
    /// Creates a new symbol collector visitor.
    #[must_use]
    pub fn new(ast: &'ast Ast) -> Self {
        Self { ast, current_module: None, errors: vec![], symbol_table: SymbolTable::new() }
    }

    /// Collects symbols from a module, returning the built symbol table.
    ///
    /// ## Errors
    ///
    /// Returns collected semantic errors if any were found during collection.
    pub fn collect(mut self, module_id: NodeId) -> Result<SymbolTable, Vec<SemanticError>> {
        // Visit the module to collect all symbols
        self.visit_any(module_id);

        // Return errors if any were collected
        if !self.errors.is_empty() {
            return Err(self.errors);
        }

        Ok(self.symbol_table)
    }

    /// Collects parameters from a function or lambda.
    pub(super) fn collect_parameters(&mut self, parameters: &[NodeId]) {
        for &param_id in parameters {
            // Parameters are ParameterIdent nodes
            if let Ok(param) = self.ast.get_as::<ParameterIdent>(param_id)
                && let Some(name) = self.ast.resolve(param.name)
            {
                self.define_symbol(name.to_string(), SymbolKind::Parameter, param_id);
            }
        }
    }

    /// Defines a named exception binding without changing ordinary assignment lookup rules.
    pub(super) fn define_exception_symbol(&mut self, name_id: NodeId) {
        if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(name_id)
            && let Some(name) = self.ast.resolve(var_expr.name)
        {
            self.define_symbol(name.to_string(), SymbolKind::Variable, name_id);
        } else if let Ok(ident) = self.ast.get_as::<BasicIdent>(name_id)
            && let Some(name) = self.ast.resolve(ident.name)
        {
            self.define_symbol(name.to_string(), SymbolKind::Variable, name_id);
        }
    }

    /// Defines a symbol in the current scope.
    ///
    /// ## Errors
    ///
    /// Adds a duplicate symbol error to the errors list if a symbol with the
    /// same name already exists in the current scope.
    pub(super) fn define_symbol(&mut self, name: String, kind: SymbolKind, node_id: NodeId) {
        let Some(scope_id) = self.symbol_table.current_scope() else {
            self.errors.push(SemanticError::NoActiveScope);

            return;
        };

        // Get the node's span
        let span = match self.ast.get_node(node_id) {
            Some(node) => node.span,
            None => {
                // Node doesn't exist, skip symbol definition
                return;
            }
        };
        let symbol = Symbol::new(name.clone(), kind, node_id, span, scope_id);

        if let Err(err) = self.symbol_table.define_symbol(name, symbol) {
            self.errors.push(err);
        }
    }

    /// Defines a variable symbol for an assignment target if needed.
    pub(super) fn define_target_symbol(&mut self, target_id: NodeId) {
        if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(target_id)
            && let Some(name) = self.ast.resolve(var_expr.name)
        {
            if self.symbol_table.lookup_in_scope_chain(name).is_none() {
                self.define_symbol(name.to_string(), SymbolKind::Variable, target_id);
            }
        } else if let Ok(basic_ident) = self.ast.get_as::<BasicIdent>(target_id)
            && let Some(name) = self.ast.resolve(basic_ident.name)
            && self.symbol_table.lookup_in_scope_chain(name).is_none()
        {
            self.define_symbol(name.to_string(), SymbolKind::Variable, target_id);
        }
    }

    /// Enters a new scope of the specified kind.
    ///
    /// Creates a new scope as a child of the current scope and pushes it onto the scope stack.
    pub(super) fn enter_scope(&mut self, kind: ScopeKind) -> ScopeId {
        let parent = self.symbol_table.current_scope();
        let scope_id = self.symbol_table.create_scope(kind, parent);

        self.symbol_table.enter_scope(scope_id);

        scope_id
    }

    /// Exits the current scope.
    pub(super) fn exit_scope(&mut self) {
        let _ = self.symbol_table.exit_scope();
    }

    /// Pre-registers function and class names for hoisting.
    ///
    /// In Python, functions and classes are available throughout their containing scope,
    /// not just after their definition. This method pre-registers them before processing
    /// the body.
    pub(super) fn hoist_declarations(&mut self, statements: &[NodeId]) {
        for &stmt_id in statements {
            let Some(node) = self.ast.get_node(stmt_id) else {
                continue;
            };

            if node.kind != NodeKind::Declaration {
                continue;
            }

            // Check if it's a function or class declaration
            if let Ok(func) = self.ast.get_as::<FunctionDecl>(stmt_id)
                && let Some(name) = self.ast.resolve(func.name)
            {
                self.define_symbol(name.to_string(), SymbolKind::Function, stmt_id);
            } else if let Ok(class) = self.ast.get_as::<ClassDecl>(stmt_id)
                && let Some(name) = self.ast.resolve(class.name)
            {
                self.define_symbol(name.to_string(), SymbolKind::Class, stmt_id);
            }
        }
    }

    /// Visits a node by its arena ID.
    pub(super) fn visit(&mut self, node_id: NodeId) -> Option<()> {
        self.visit_any(node_id)
    }
}

impl AstVisitor for SymbolCollector<'_> {
    type Output = ();

    fn ast(&self) -> &Ast {
        self.ast
    }

    fn visit_any(&mut self, node_id: NodeId) -> Option<Self::Output> {
        let node = self.ast.get_node(node_id)?;

        match node.kind {
            NodeKind::Module => self.visit_as::<Module>(node_id).ok(),
            NodeKind::Declaration => {
                if self
                    .visit_as::<FunctionDecl>(node_id)
                    .or_else(|_| self.visit_as::<AsyncFunctionDecl>(node_id))
                    .or_else(|_| self.visit_as::<ClassDecl>(node_id))
                    .or_else(|_| self.visit_as::<VariableDecl>(node_id))
                    .or_else(|_| self.visit_as::<TypeDecl>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                Some(())
            }
            NodeKind::Statement => {
                if self
                    .visit_as::<AnnotatedAssignmentStmt>(node_id)
                    .or_else(|_| self.visit_as::<AssignmentStmt>(node_id))
                    .or_else(|_| self.visit_as::<ForStmt>(node_id))
                    .or_else(|_| self.visit_as::<AsyncForStmt>(node_id))
                    .or_else(|_| self.visit_as::<WhileStmt>(node_id))
                    .or_else(|_| self.visit_as::<IfStmt>(node_id))
                    .or_else(|_| self.visit_as::<WithStmt>(node_id))
                    .or_else(|_| self.visit_as::<AsyncWithStmt>(node_id))
                    .or_else(|_| self.visit_as::<TryStmt>(node_id))
                    .or_else(|_| self.visit_as::<ImportStmt>(node_id))
                    .or_else(|_| self.visit_as::<FromImportStmt>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            NodeKind::Expression => {
                if self
                    .visit_as::<LambdaExpr>(node_id)
                    .or_else(|_| self.visit_as::<ListComprehensionExpr>(node_id))
                    .or_else(|_| self.visit_as::<DictComprehensionExpr>(node_id))
                    .or_else(|_| self.visit_as::<SetComprehensionExpr>(node_id))
                    .or_else(|_| self.visit_as::<GeneratorExpr>(node_id))
                    == Ok(())
                {
                    return Some(());
                }

                self.visit_children(node_id).ok()?;

                Some(())
            }
            _ => Some(()),
        }
    }
}
