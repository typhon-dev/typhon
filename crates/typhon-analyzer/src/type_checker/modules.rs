//! Module type checking.

use typhon_ast::modules::Module;
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::TypeChecker;

impl VisitNode<Module> for TypeChecker<'_> {
    fn visit_node(&mut self, _node_id: NodeID, module: &Module) -> VisitorResult<()> {
        // Process all statements
        for &stmt_id in &module.statements {
            let _ = self.visit(stmt_id);
        }

        Ok(())
    }
}
