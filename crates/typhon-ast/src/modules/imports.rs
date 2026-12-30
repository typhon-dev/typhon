//! Import statement node types.

use std::fmt;

use crate::node::{AstNode, NodeId, NodeKind};
use crate::symbols::SymbolId;

/// `FromImport` statement node in the AST (e.g. `from module import name1, name2 as alias`)
#[derive(Debug, Clone)]
pub struct FromImportStmt {
    /// Level of relative import (0 for absolute, >0 for relative imports with dots)
    pub level: usize,
    /// Interned module path components being imported from
    pub module_parts: Vec<SymbolId>,
    /// Interned names being imported (name, alias)
    pub names: Vec<(SymbolId, Option<SymbolId>)>,
}

impl FromImportStmt {
    /// Creates a new from-import statement
    #[must_use]
    pub const fn new(
        module_parts: Vec<SymbolId>,
        names: Vec<(SymbolId, Option<SymbolId>)>,
        level: usize,
    ) -> Self {
        Self { level, module_parts, names }
    }
}

impl AstNode for FromImportStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for FromImportStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "FromImport(level: {}, names: {})", self.level, self.names.len())
    }
}

/// Import statement (e.g. `import module [as name]`).
#[derive(Debug, Clone)]
pub struct ImportStmt {
    /// Optional interned alias for the imported module
    pub alias: Option<SymbolId>,
    /// Interned module name or path components
    pub module_parts: Vec<SymbolId>,
}

impl ImportStmt {
    /// Creates a new import statement
    #[must_use]
    pub const fn new(module_parts: Vec<SymbolId>, alias: Option<SymbolId>) -> Self {
        Self { alias, module_parts }
    }
}

impl AstNode for ImportStmt {
    fn children(&self) -> Vec<NodeId> {
        vec![]
    }

    fn kind(&self) -> NodeKind {
        NodeKind::Statement
    }
}

impl fmt::Display for ImportStmt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Import(parts: {})", self.module_parts.len())
    }
}
