//! Declaration name resolution.

use typhon_ast::declarations::{ClassDecl, FunctionDecl, VariableDecl};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::NodeId;
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::NameResolver;

impl VisitNode<ClassDecl> for NameResolver<'_> {
    fn visit_node(&mut self, node_id: NodeId, class: &ClassDecl) -> VisitorResult<()> {
        // Resolve base classes
        for &base_id in &class.bases {
            let _ = self.visit(base_id);
        }

        // Enter class scope
        if let Some(scope_id) = self.symbol_table.get_node_scope(node_id) {
            self.symbol_table.enter_scope(scope_id);

            // Visit class body
            for &stmt_id in &class.body {
                let _ = self.visit(stmt_id);
            }

            let _ = self.symbol_table.exit_scope();
        }

        Ok(())
    }
}

impl VisitNode<FunctionDecl> for NameResolver<'_> {
    fn visit_node(&mut self, node_id: NodeId, function: &FunctionDecl) -> VisitorResult<()> {
        // Get the function's scope
        let func_scope_id = self.symbol_table.get_node_scope(node_id);

        // Save previous function context
        let prev_function = self.current_function;

        // Set current function to this function
        self.current_function = func_scope_id;

        // Enter function scope
        if let Some(scope_id) = func_scope_id {
            self.symbol_table.enter_scope(scope_id);
        }

        // Resolve return type annotation if present
        if let Some(return_type_id) = function.return_type
            && let Ok(typ) = self.resolve_type_annotation(return_type_id)
        {
            let type_id = self.type_env.add_type(typ);

            self.type_env.set_node_type(return_type_id, type_id);
            self.type_env.set_node_type(node_id, type_id);
        }

        // Resolve parameter type annotations
        for &param_id in &function.parameters {
            if let Ok(param) = self.ast.get_as::<ParameterIdent>(param_id)
                && let Some(type_ann_id) = param.type_annotation
                && let Ok(typ) = self.resolve_type_annotation(type_ann_id)
            {
                let type_id = self.type_env.add_type(typ);

                self.type_env.set_node_type(param_id, type_id);
                self.type_env.set_node_type(type_ann_id, type_id);
            }
        }

        // Visit function body
        for &stmt_id in &function.body {
            let _ = self.visit(stmt_id);
        }

        // Exit function scope
        if func_scope_id.is_some() {
            let _ = self.symbol_table.exit_scope();
        }

        // Restore previous function context
        self.current_function = prev_function;

        Ok(())
    }
}

impl VisitNode<VariableDecl> for NameResolver<'_> {
    fn visit_node(&mut self, node_id: NodeId, variable: &VariableDecl) -> VisitorResult<()> {
        // Resolve type annotation if present
        if let Some(type_ann_id) = variable.type_annotation {
            match self.resolve_type_annotation(type_ann_id) {
                Ok(typ) => {
                    let type_id = self.type_env.add_type(typ);

                    self.type_env.set_node_type(node_id, type_id);
                }
                Err(_error) => {
                    // Ignore type resolution errors for now
                }
            }
        }

        // Resolve value expression if present
        if let Some(value_id) = variable.value {
            let _ = self.visit(value_id);
        }

        Ok(())
    }
}
