//! Statement lowering dispatcher.

use typhon_ast::declarations::VariableDecl;
use typhon_ast::node::{AnyNode, NodeId};
use typhon_ast::statements::{
    AnnotatedAssignmentStmt,
    AssignmentStmt,
    BreakStmt,
    ContinueStmt,
    ExpressionStmt,
    ForStmt,
    IfStmt,
    ReturnStmt,
    WhileStmt,
};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};

impl LoweringContext<'_, '_> {
    /// Analysis has checked the entire suite. Do not overwrite a completed path with dead code.
    pub(crate) fn lower_body(&mut self, body: &[NodeId]) -> LoweringResult<()> {
        for &statement in body {
            if self.is_current_block_terminated() {
                break;
            }

            self.lower_stmt(statement)?;
        }

        Ok(())
    }

    /// Lower a statement node to MIR.
    ///
    /// ## Errors
    ///
    /// Returns an error if:
    /// - The node does not exist in the AST
    /// - The node is not a supported statement type
    /// - Lowering of the statement fails
    pub fn lower_stmt(&mut self, node_id: NodeId) -> LoweringResult<()> {
        let node = self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Node not found: {node_id}"),
            span: Span::default(),
        })?;

        match &node.data {
            AnyNode::AnnotatedAssignmentStmt(_) => {
                self.lower_as::<AnnotatedAssignmentStmt>(node_id)
            }
            AnyNode::AssignmentStmt(_) => self.lower_as::<AssignmentStmt>(node_id),
            AnyNode::BreakStmt(_) => self.lower_as::<BreakStmt>(node_id),
            AnyNode::ContinueStmt(_) => self.lower_as::<ContinueStmt>(node_id),
            AnyNode::ExpressionStmt(_) => self.lower_as::<ExpressionStmt>(node_id),
            AnyNode::ForStmt(_) => self.lower_as::<ForStmt>(node_id),
            AnyNode::FunctionDecl(_) => self.lower_nested_function(node_id),
            AnyNode::IfStmt(_) => self.lower_as::<IfStmt>(node_id),
            AnyNode::PassStmt(_) => Ok(()),
            AnyNode::ReturnStmt(_) => self.lower_as::<ReturnStmt>(node_id),
            AnyNode::VariableDecl(_) => self.lower_as::<VariableDecl>(node_id),
            AnyNode::WhileStmt(_) => self.lower_as::<WhileStmt>(node_id),
            _ => Err(LoweringError::UnsupportedNode {
                node_kind: format!("{:?}", node.kind),
                span: node.span,
            }),
        }
    }
}
