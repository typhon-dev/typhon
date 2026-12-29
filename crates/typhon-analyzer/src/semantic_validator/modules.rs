//! Module semantic validation.

use typhon_ast::modules::Module;
use typhon_ast::node::NodeId;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::SemanticValidator;

impl VisitNode<Module> for SemanticValidator<'_> {
    fn visit_node(&mut self, _node_id: NodeId, module: &Module) -> VisitorResult<()> {
        // Visit all children of the module
        for &stmt_id in &module.statements {
            let _ = self.visit(stmt_id);
        }

        Ok(())
    }
}
