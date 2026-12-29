//! Expression name resolution.

use typhon_ast::expressions::{AttributeExpr, CallExpr, LambdaExpr, VariableExpr};
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};
use typhon_source::types::Span;

use super::NameResolver;
use crate::error::SemanticError;
use crate::symbol::ScopeKind;

impl VisitNode<AttributeExpr> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeID, attribute: &AttributeExpr) -> VisitorResult<()> {
        // Resolve the base expression first
        let _ = self.visit(attribute.value);

        // Note: Attribute names themselves don't need resolution at this stage
        // They'll be resolved during type checking

        Ok(())
    }
}

impl VisitNode<CallExpr> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeID, call: &CallExpr) -> VisitorResult<()> {
        // Resolve the function expression
        let _ = self.visit(call.func);

        // Resolve all arguments
        for &arg_id in &call.args {
            let _ = self.visit(arg_id);
        }

        // Resolve all keyword arguments
        for &kwarg_id in &call.keywords {
            let _ = self.visit(kwarg_id);
        }

        Ok(())
    }
}

impl VisitNode<LambdaExpr> for NameResolver<'_> {
    fn visit_node(&mut self, node_id: NodeID, lambda: &LambdaExpr) -> VisitorResult<()> {
        // Get the lambda's scope
        let lambda_scope_id = self.symbol_table.get_node_scope(node_id);

        // Save previous function context
        let prev_function = self.current_function;

        // Set current function to this lambda
        self.current_function = lambda_scope_id;

        // Enter lambda scope
        if let Some(scope_id) = lambda_scope_id {
            self.symbol_table.enter_scope(scope_id);
        }

        // Parameters were already collected, just visit the body
        let _ = self.visit(lambda.body);

        // Exit lambda scope
        if lambda_scope_id.is_some() {
            let _ = self.symbol_table.exit_scope();
        }

        // Restore previous function context
        self.current_function = prev_function;

        Ok(())
    }
}

impl VisitNode<VariableExpr> for NameResolver<'_> {
    fn visit_node(&mut self, node_id: NodeID, variable: &VariableExpr) -> VisitorResult<()> {
        let Some(name) = self.ast.resolve(variable.name) else {
            return Ok(());
        };

        if let Some(symbol) = self.symbol_table.lookup_in_scope_chain(name) {
            let symbol_scope = symbol.scope_id;
            let symbol_name = symbol.name.clone();
            let _ = self.modify_symbol(&symbol_name, |symbol| {
                symbol.add_reference(node_id);
                symbol.mark_used();
            });
            let Some(current_scope_id) = self.symbol_table.current_scope() else {
                return Ok(());
            };

            if let Some(current_func) = self.current_function
                && symbol_scope != current_scope_id
                && symbol_scope != current_func
                && let Some(symbol_scope_ref) = self.symbol_table.get_scope(symbol_scope)
                && matches!(symbol_scope_ref.kind, ScopeKind::Function | ScopeKind::Lambda)
            {
                let _ = self.modify_symbol(&symbol_name, |symbol| {
                    symbol.add_capture(current_func);
                });
            }
        } else {
            let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

            self.errors.push(SemanticError::UndefinedName { name: name.to_string(), span });
        }

        Ok(())
    }
}
