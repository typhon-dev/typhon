//! Module symbol collection.

use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::SymbolCollector;
use crate::symbol::SymbolKind;

impl VisitNode<FromImportStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, import: &FromImportStmt) -> VisitorResult<()> {
        // Define each imported name
        for (name, alias) in &import.names {
            let symbol_name = alias.unwrap_or(*name);

            if let Some(symbol_name) = self.ast.resolve(symbol_name) {
                self.define_symbol(symbol_name.to_string(), SymbolKind::Import, node_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<ImportStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, node_id: NodeID, import: &ImportStmt) -> VisitorResult<()> {
        // Define the imported name
        let name = import.alias.unwrap_or(import.module_parts[0]);

        if let Some(name) = self.ast.resolve(name) {
            self.define_symbol(name.to_string(), SymbolKind::Import, node_id);
        }

        Ok(())
    }
}

impl VisitNode<Module> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, module: &Module) -> VisitorResult<()> {
        // Store module name
        self.current_module = self.ast.resolve(module.name).map(str::to_string);

        // The module scope was already created in SymbolTable::new()
        // Just hoist declarations and process statements
        self.hoist_declarations(&module.statements);

        // Process all statements
        for &stmt_id in &module.statements {
            let _ = self.visit(stmt_id);
        }

        Ok(())
    }
}
