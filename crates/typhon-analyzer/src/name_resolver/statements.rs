//! Statement name resolution.

use typhon_ast::identifiers::BasicIdent;
use typhon_ast::node::NodeId;
use typhon_ast::statements::{
    AnnotatedAssignmentStmt,
    AssignmentStmt,
    ForStmt,
    GlobalStmt,
    NonlocalStmt,
    ReturnStmt,
    WithStmt,
};
use typhon_ast::visitor::{VisitNode, VisitorResult};

use super::NameResolver;

impl VisitNode<AnnotatedAssignmentStmt> for NameResolver<'_> {
    fn visit_node(
        &mut self,
        _node_id: NodeId,
        assignment: &AnnotatedAssignmentStmt,
    ) -> VisitorResult<()> {
        let target = self.ast.ungrouped(assignment.target);

        if let Some(value) = assignment.value {
            let _ = self.visit(value);
        }

        let _ = self.visit(target);

        match self.resolve_type_annotation(assignment.type_annotation) {
            Ok(ty) => {
                let id = self.type_env.add_type(ty);

                self.type_env.set_node_type(assignment.type_annotation, id);
                self.type_env.set_node_type(target, id);
            }
            Err(error) => self.errors.push(error),
        }

        Ok(())
    }
}

impl VisitNode<AssignmentStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, assignment: &AssignmentStmt) -> VisitorResult<()> {
        // Visit the value expression
        let _ = self.visit(assignment.value);

        // Visit the target (it might be a complex pattern)
        let _ = self.visit(assignment.target);

        Ok(())
    }
}

impl VisitNode<ForStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, for_stmt: &ForStmt) -> VisitorResult<()> {
        // Visit the iterable expression
        let _ = self.visit(for_stmt.iter);

        // Visit the target variable (it should already be defined)
        let _ = self.visit(for_stmt.target);

        // Visit loop body
        for &stmt_id in &for_stmt.body {
            let _ = self.visit(stmt_id);
        }

        // Visit else body if present
        if let Some(else_body) = &for_stmt.else_body {
            for &stmt_id in else_body {
                let _ = self.visit(stmt_id);
            }
        }

        Ok(())
    }
}

impl VisitNode<GlobalStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, global: &GlobalStmt) -> VisitorResult<()> {
        // Mark each name as global in the symbol table
        for &name_id in &global.names {
            // Get the name string from the identifier node
            let Ok(ident) = self.ast.get_as::<BasicIdent>(name_id) else {
                continue;
            };
            let Some(name) = self.ast.resolve(ident.name) else {
                continue;
            };
            let name = name.to_string();
            let _ = self.modify_symbol(&name, |symbol| {
                symbol.set_global(true);
            });
        }

        Ok(())
    }
}

impl VisitNode<NonlocalStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, nonlocal: &NonlocalStmt) -> VisitorResult<()> {
        // Mark each name as nonlocal in the symbol table
        for &name_id in &nonlocal.names {
            // Get the name string from the identifier node
            let Ok(ident) = self.ast.get_as::<BasicIdent>(name_id) else {
                continue;
            };
            let Some(name) = self.ast.resolve(ident.name) else {
                continue;
            };
            let name = name.to_string();
            let _ = self.modify_symbol(&name, |symbol| {
                symbol.set_nonlocal(true);
            });
        }

        Ok(())
    }
}

impl VisitNode<ReturnStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, return_stmt: &ReturnStmt) -> VisitorResult<()> {
        // Visit return value if present
        if let Some(value_id) = return_stmt.value {
            let _ = self.visit(value_id);
        }

        Ok(())
    }
}

impl VisitNode<WithStmt> for NameResolver<'_> {
    fn visit_node(&mut self, _node_id: NodeId, with_stmt: &WithStmt) -> VisitorResult<()> {
        // Visit context manager expressions
        for (context_expr, _opt_var) in &with_stmt.items {
            let _ = self.visit(*context_expr);
        }

        // Visit body
        for &stmt_id in &with_stmt.body {
            let _ = self.visit(stmt_id);
        }

        Ok(())
    }
}
