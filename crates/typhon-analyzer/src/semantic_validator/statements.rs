//! Statement semantic validation.

use typhon_ast::node::NodeId;
use typhon_ast::statements::{BreakStmt, ContinueStmt, ForStmt, ReturnStmt, WhileStmt};
use typhon_ast::visitor::{VisitNode, VisitorResult};
use typhon_source::types::Span;

use super::SemanticValidator;
use crate::error::SemanticError;

impl VisitNode<BreakStmt> for SemanticValidator<'_> {
    fn visit_node(&mut self, node_id: NodeId, _break_stmt: &BreakStmt) -> VisitorResult<()> {
        let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

        if !self.context.in_loop() {
            self.errors.push(SemanticError::BreakOutsideLoop { span });
        }

        Ok(())
    }
}

impl VisitNode<ContinueStmt> for SemanticValidator<'_> {
    fn visit_node(&mut self, node_id: NodeId, _continue_stmt: &ContinueStmt) -> VisitorResult<()> {
        let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

        if !self.context.in_loop() {
            self.errors.push(SemanticError::ContinueOutsideLoop { span });
        }

        Ok(())
    }
}

impl VisitNode<ForStmt> for SemanticValidator<'_> {
    fn visit_node(&mut self, _node_id: NodeId, for_stmt: &ForStmt) -> VisitorResult<()> {
        visit_loop_suites(self, &for_stmt.body, for_stmt.else_body.as_deref());

        Ok(())
    }
}

impl VisitNode<ReturnStmt> for SemanticValidator<'_> {
    fn visit_node(&mut self, node_id: NodeId, _return_stmt: &ReturnStmt) -> VisitorResult<()> {
        let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

        if !self.context.in_function() {
            self.errors.push(SemanticError::ReturnOutsideFunction { span });
        }

        Ok(())
    }
}

impl VisitNode<WhileStmt> for SemanticValidator<'_> {
    fn visit_node(&mut self, _node_id: NodeId, while_stmt: &WhileStmt) -> VisitorResult<()> {
        visit_loop_suites(self, &while_stmt.body, while_stmt.else_body.as_deref());

        Ok(())
    }
}

fn visit_loop_suites(
    validator: &mut SemanticValidator<'_>,
    body: &[NodeId],
    else_body: Option<&[NodeId]>,
) {
    validator.context.enter_loop();

    for &stmt_id in body {
        let _ = validator.visit(stmt_id);
    }

    // A transfer in `else` can only target an enclosing loop.
    validator.context.exit_loop();

    if let Some(else_body) = else_body {
        for &stmt_id in else_body {
            let _ = validator.visit(stmt_id);
        }
    }
}
