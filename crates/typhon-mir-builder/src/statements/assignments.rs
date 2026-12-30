//! Assignment statement lowering.

use typhon_ast::node::{AnyNode, NodeId};
use typhon_ast::statements::AssignmentStmt;
use typhon_mir::instr::MirOp;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<AssignmentStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, assignment: &AssignmentStmt) -> LoweringResult<()> {
        let value = self.lower_expr(assignment.value)?;
        let assign_span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);
        let target_node =
            self.ast().get_node(assignment.target).ok_or_else(|| LoweringError::InternalError {
                message: format!("Target node not found: {}", assignment.target),
                span: assign_span,
            })?;

        match &target_node.data {
            AnyNode::VariableExpr(variable) => {
                let target_span = target_node.span;
                let name = self
                    .ast()
                    .resolve(variable.name)
                    .ok_or_else(|| LoweringError::InternalError {
                        message: format!("Variable name not found: {}", variable.name),
                        span: target_span,
                    })?
                    .to_string();
                let local = self.get_local(&name).unwrap_or_else(|_| {
                    let ty = self.get_type(assignment.target);
                    let new_local = self.new_local(Some(name.clone()), ty, true);

                    self.register_local(name.clone(), new_local);

                    new_local
                });

                self.emit_effect(MirOp::Store { local, value });

                Ok(())
            }
            AnyNode::AttributeExpr(attribute) => {
                let target_span = target_node.span;
                let object = self.lower_expr(attribute.value)?;
                let name = self.ast().resolve(attribute.name).ok_or_else(|| {
                    LoweringError::InternalError {
                        message: "Attribute name not found".to_string(),
                        span: target_span,
                    }
                })?;

                self.emit_effect(MirOp::SetAttr { object, attr: name.to_string(), value });

                Ok(())
            }
            AnyNode::SubscriptionExpr(subscription) => {
                let object = self.lower_expr(subscription.value)?;
                let key = self.lower_expr(subscription.index)?;

                self.emit_effect(MirOp::SetItem { object, key, value });

                Ok(())
            }
            _ => Err(LoweringError::InvalidAssignmentTarget { span: assign_span }),
        }
    }
}
