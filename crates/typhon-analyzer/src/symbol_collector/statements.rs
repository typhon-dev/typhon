//! Statement symbol collection.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::identifiers::BasicIdent;
use typhon_ast::node::NodeID;
use typhon_ast::statements::{
    AssignmentStmt,
    AsyncForStmt,
    AsyncWithStmt,
    ExceptHandler,
    ForStmt,
    IfStmt,
    TryStmt,
    WhileStmt,
    WithStmt,
};
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::SymbolCollector;
use crate::symbol::{ScopeKind, SymbolKind};

impl VisitNode<AssignmentStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, assignment: &AssignmentStmt) -> VisitorResult<()> {
        // For simple assignments, collect the target as a variable
        // The target might be an identifier, tuple, or other pattern
        // Only define as a new symbol if it doesn't already exist in the scope chain
        // (this allows reassignment while tracking first declarations)
        self.define_target_symbol(assignment.target);

        // Visit the value expression
        let _ = self.visit(assignment.value);

        Ok(())
    }
}

impl VisitNode<AsyncForStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, for_stmt: &AsyncForStmt) -> VisitorResult<()> {
        // Similar to regular for loop - no new scope for loop body
        self.define_target_symbol(for_stmt.target);

        let _ = self.visit(for_stmt.iter);

        for &stmt_id in &for_stmt.body {
            let _ = self.visit(stmt_id);
        }

        if let Some(else_body) = &for_stmt.else_body {
            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<AsyncWithStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, with_stmt: &AsyncWithStmt) -> VisitorResult<()> {
        // Similar to regular with statement
        for item in &with_stmt.items {
            // Visit the context expression (first element of tuple)
            let _ = self.visit(item.0);

            // If there's an optional variable (second element of tuple), define it
            if let Some(opt_var_id) = item.1 {
                self.define_target_symbol(opt_var_id);
            }
        }

        let _ = self.enter_scope(ScopeKind::Block);

        for &stmt_id in &with_stmt.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        Ok(())
    }
}

impl VisitNode<ForStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, for_stmt: &ForStmt) -> VisitorResult<()> {
        // Python: loop variables are scoped to the containing function/module, not the loop
        // So we define them in the current scope, not a block scope
        self.define_target_symbol(for_stmt.target);

        // Visit the iterable
        let _ = self.visit(for_stmt.iter);

        // For-loops don't create a new scope - just visit body statements directly
        for &stmt_id in &for_stmt.body {
            let _ = self.visit(stmt_id);
        }

        // Handle else body if present
        if let Some(else_body) = &for_stmt.else_body {
            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<IfStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, if_stmt: &IfStmt) -> VisitorResult<()> {
        // Visit condition
        let _ = self.visit(if_stmt.condition);

        // If-statements don't create new scopes - variables defined in if/else
        // are scoped to the containing function/module
        for &stmt_id in &if_stmt.body {
            let _ = self.visit(stmt_id);
        }

        // Handle elif branches
        for (cond_id, elif_body) in &if_stmt.elif_branches {
            let _ = self.visit(*cond_id);

            for &stmt_id in elif_body {
                let _ = self.visit(stmt_id);
            }
        }

        // Handle else body if present
        if let Some(else_body) = &if_stmt.else_body {
            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<TryStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, try_stmt: &TryStmt) -> VisitorResult<()> {
        // Enter block scope for try body
        let _ = self.enter_scope(ScopeKind::Block);

        for &stmt_id in &try_stmt.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        // Handle exception handlers
        for &handler_id in &try_stmt.handlers {
            if let Ok(handler) = self.ast.get_as::<ExceptHandler>(handler_id) {
                // Enter scope for handler
                let _ = self.enter_scope(ScopeKind::Block);

                // If there's a name for the exception, define it as a variable
                if let Some(name_id) = handler.name {
                    if let Ok(var_expr) = self.ast.get_as::<VariableExpr>(name_id)
                        && let Some(name) = self.ast.resolve(var_expr.name)
                    {
                        self.define_symbol(name.to_string(), SymbolKind::Variable, name_id);
                    } else if let Ok(basic_ident) = self.ast.get_as::<BasicIdent>(name_id)
                        && let Some(name) = self.ast.resolve(basic_ident.name)
                    {
                        self.define_symbol(name.to_string(), SymbolKind::Variable, name_id);
                    }
                }

                // Process handler body
                for &stmt_id in &handler.body {
                    let _ = self.visit(stmt_id);
                }

                self.exit_scope();
            }
        }

        // Handle else body if present
        if let Some(else_body) = &try_stmt.else_body {
            let _ = self.enter_scope(ScopeKind::Block);

            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }

            self.exit_scope();
        }

        // Handle finally body if present
        if let Some(finally_body) = &try_stmt.finally_body {
            let _ = self.enter_scope(ScopeKind::Block);

            for &stmt_id in finally_body {
                let _ = self.visit(stmt_id);
            }

            self.exit_scope();
        }

        Ok(())
    }
}

impl VisitNode<WhileStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, while_stmt: &WhileStmt) -> VisitorResult<()> {
        // Visit condition
        let _ = self.visit(while_stmt.test);

        // While-loops don't create new scopes - variables defined in while
        // are scoped to the containing function/module
        for &stmt_id in &while_stmt.body {
            let _ = self.visit(stmt_id);
        }

        // Handle else body if present
        if let Some(else_body) = &while_stmt.else_body {
            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<WithStmt> for SymbolCollector<'_> {
    fn visit_node(&mut self, _node_id: NodeID, with_stmt: &WithStmt) -> VisitorResult<()> {
        // Collect context manager variables
        for item in &with_stmt.items {
            // Visit the context expression (first element of tuple)
            let _ = self.visit(item.0);

            // If there's an optional variable (second element of tuple), define it
            if let Some(opt_var_id) = item.1 {
                self.define_target_symbol(opt_var_id);
            }
        }

        // Enter block scope for body
        let _ = self.enter_scope(ScopeKind::Block);

        for &stmt_id in &with_stmt.body {
            let _ = self.visit(stmt_id);
        }

        self.exit_scope();

        Ok(())
    }
}
