//! Module and import node types for the AST.
//!
//! Contains: `FromImport`, `Import`, `Module`

use std::fmt;

use super::{ASTNode, NodeID, NodeKind};
use crate::symbols::SymbolID;

// ============================================================================
// From Import Statements
// ============================================================================

/// `FromImport` statement node in the AST (e.g. `from module import name1, name2 as alias`)
#[derive(Debug, Clone)]
pub struct FromImportStmt {
    /// Interned module path components being imported from
    pub module_parts: Vec<SymbolID>,
    /// Interned names being imported (name, alias)
    pub names: Vec<(SymbolID, Option<SymbolID>)>,
    /// Level of relative import (0 for absolute, >0 for relative imports with dots)
    pub level: usize,
}

impl FromImportStmt {
    /// Creates a new from-import statement
    #[must_use]
    pub const fn new(
        module_parts: Vec<SymbolID>,
        names: Vec<(SymbolID, Option<SymbolID>)>,
        level: usize,
    ) -> Self {
        Self { module_parts, names, level }
    }
}

impl ASTNode for FromImportStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { Vec::new() }
}

impl_visitable!(FromImportStmt, visit_from_import_stmt);

impl fmt::Display for FromImportStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "FromImport(level: {}, names: {})", self.level, self.names.len())
    }
}

// ============================================================================
// Import Statement
// ============================================================================

/// Import statement (e.g. `import module [as name]`).
#[derive(Debug, Clone)]
pub struct ImportStmt {
    /// Interned module name or path components
    pub module_parts: Vec<SymbolID>,
    /// Optional interned alias for the imported module
    pub alias: Option<SymbolID>,
}

impl ImportStmt {
    /// Creates a new import statement
    #[must_use]
    pub const fn new(module_parts: Vec<SymbolID>, alias: Option<SymbolID>) -> Self {
        Self { module_parts, alias }
    }
}

impl ASTNode for ImportStmt {
    fn kind(&self) -> NodeKind { NodeKind::Statement }

    fn children(&self) -> Vec<NodeID> { Vec::new() }
}

impl_visitable!(ImportStmt, visit_import_stmt);

impl fmt::Display for ImportStmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Import(parts: {})", self.module_parts.len())
    }
}

// ============================================================================
// Module - Top-level module representing a source file
// ============================================================================

/// Module node in the AST
///
/// Represents an entire source file with its statements.
#[derive(Debug, Clone)]
pub struct Module {
    /// The ID of the interned module name
    pub name: SymbolID,
    /// The statements in the module
    pub statements: Vec<NodeID>,
}

impl Module {
    /// Creates a new module
    #[must_use]
    pub const fn new(name: SymbolID, statements: Vec<NodeID>) -> Self { Self { name, statements } }
}

impl ASTNode for Module {
    fn kind(&self) -> NodeKind { NodeKind::Module }

    fn children(&self) -> Vec<NodeID> { self.statements.clone() }
}

impl_visitable!(Module, visit_module);

impl fmt::Display for Module {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "Module({})", self.name) }
}
