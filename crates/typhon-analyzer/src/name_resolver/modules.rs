//! Module name resolution.

use typhon_ast::modules::{FromImportStmt, ImportStmt, Module};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::NameResolver;

impl VisitNode<FromImportStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _from_import: &FromImportStmt) -> VisitorResult<()> {
        // From-import statements don't need name resolution
        // The imported names were already collected
        Ok(())
    }
}

impl VisitNode<ImportStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeID, _import: &ImportStmt) -> VisitorResult<()> {
        // Import statements don't need name resolution
        // The imported names were already collected
        Ok(())
    }
}

impl VisitNode<Module> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeID, module: &Module) -> VisitorResult<()> {
        // Process all statements
        for &stmt_id in &module.statements {
            let _ = self.visit(stmt_id);
        }

        Ok(())
    }
}
