//! Declaration type checking.

use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::TypeChecker;
use crate::types::Type;

impl VisitNode<FunctionDecl> for TypeChecker<'_> {
    fn visit_node(&mut self, node_id: NodeID, function: &FunctionDecl) -> VisitorResult<()> {
        // Get return type if annotated
        let return_type_id = if let Some(return_type_node) = function.return_type {
            self.type_env.get_node_type(return_type_node)
        } else {
            Some(self.type_env.add_type(Type::None))
        };

        // Save previous return type and set current
        let prev_return_type = self.current_function_return_type;

        self.current_function_return_type = return_type_id;

        // Enter the function's scope so variable lookups work correctly
        if let Some(scope_id) = self.symbol_table.get_node_scope(node_id) {
            self.symbol_table.enter_scope(scope_id);
        }

        // Visit function body
        for &stmt_id in &function.body {
            let _ = self.visit(stmt_id);
        }

        // Exit the function's scope
        if self.symbol_table.get_node_scope(node_id).is_some() {
            let _ = self.symbol_table.exit_scope();
        }

        // Restore previous return type
        self.current_function_return_type = prev_return_type;

        Ok(())
    }
}

impl VisitNode<VariableDecl> for TypeChecker<'_> {
    fn visit_node(&mut self, node_id: NodeID, variable: &VariableDecl) -> VisitorResult<()> {
        // If there's a value, check the assignment
        if let Some(value_id) = variable.value
            && let Err(err) = self.check_assignment(node_id, value_id)
        {
            self.errors.push(err);
        }

        Ok(())
    }
}
