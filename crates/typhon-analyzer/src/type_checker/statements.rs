//! Statement type checking.

use typhon_ast::node::NodeId;
use typhon_ast::statements::{AnnotatedAssignmentStmt, AssignmentStmt, ForStmt, ReturnStmt};
use typhon_ast::visitor::{VisitNode, VisitorResult};
use typhon_source::types::Span;

use super::TypeChecker;
use crate::error::SemanticError;
use crate::types::Type;

impl VisitNode<AnnotatedAssignmentStmt> for TypeChecker<'_> {
    fn visit_node(
        &mut self,
        _node_id: NodeId,
        assignment: &AnnotatedAssignmentStmt,
    ) -> VisitorResult<()> {
        let target = self.ast.ungrouped(assignment.target);

        // A repeated annotation must respect the binding even without an initializer.
        if let Some(original) = self.binding_type(target)
            && let Some(annotation) = self.type_env.get_node_type(assignment.type_annotation)
            && let Err(error) =
                self.check_assignment_type(assignment.type_annotation, original, annotation)
        {
            self.errors.push(error);
        }

        if let Some(value) = assignment.value
            && let Err(error) = self.check_assignment(target, value)
        {
            self.errors.push(error);
        }

        Ok(())
    }
}

impl VisitNode<AssignmentStmt> for TypeChecker<'_> {
    fn visit_node(&mut self, _node_id: NodeId, assignment: &AssignmentStmt) -> VisitorResult<()> {
        // Check the assignment
        if let Err(err) = self.check_assignment(assignment.target, assignment.value) {
            self.errors.push(err);
        }

        Ok(())
    }
}

impl VisitNode<ForStmt> for TypeChecker<'_> {
    fn visit_node(&mut self, _node_id: NodeId, for_stmt: &ForStmt) -> VisitorResult<()> {
        // Infer iterable type
        let _iter_type_id = self.infer_expr_type(for_stmt.iter);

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

impl VisitNode<ReturnStmt> for TypeChecker<'_> {
    fn visit_node(&mut self, _node_id: NodeId, return_stmt: &ReturnStmt) -> VisitorResult<()> {
        let actual_type = if let Some(value_id) = return_stmt.value {
            match self.infer_expr_type(value_id) {
                Ok(type_id) => self.type_env.get_type(type_id).cloned().unwrap_or(Type::Any),
                Err(err) => {
                    self.errors.push(err);

                    return Ok(());
                }
            }
        } else {
            Type::None
        };
        let Some(expected_type_id) = self.current_function_return_type else {
            return Ok(());
        };
        let expected_type = self.type_env.get_type(expected_type_id).cloned().unwrap_or(Type::Any);

        if !actual_type.is_assignable_to(&expected_type) {
            let span = if let Some(value_id) = return_stmt.value {
                self.ast.get_node(value_id).map_or_else(Span::default, |node| node.span)
            } else {
                Span::default()
            };

            self.errors.push(SemanticError::ReturnTypeMismatch {
                expected: Box::new(expected_type),
                found: Box::new(actual_type),
                span,
            });
        }

        Ok(())
    }
}
