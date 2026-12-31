//! Route logical operands directly to their continuations, testing each at most once.

use typhon_analyzer::type_checker::literal_truthiness;
use typhon_ast::ast::Ast;
use typhon_ast::expressions::{BinaryOpExpr, BinaryOpKind};
use typhon_ast::node::{AnyNode, NodeId};
use typhon_mir::instr::{BasicBlockId, MirOp, Terminator, ValueId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};

/// Only value contexts collect the original operands on edges to a shared result block.
#[derive(Default)]
struct Selection {
    incoming: Vec<(BasicBlockId, ValueId)>,
    join: Option<BasicBlockId>,
}

impl Selection {
    fn route(
        &mut self,
        context: &mut LoweringContext<'_, '_>,
        node_id: NodeId,
        then_block: &mut Option<BasicBlockId>,
        else_block: &mut Option<BasicBlockId>,
    ) -> LoweringResult<()> {
        match context.ast().get_node(node_id).map(|node| &node.data) {
            Some(AnyNode::GroupingExpr(group)) => {
                return self.route(context, group.expression, then_block, else_block);
            }
            Some(AnyNode::BinaryOpExpr(binary))
                if matches!(binary.op, BinaryOpKind::And | BinaryOpKind::Or) =>
            {
                // Allocate the right side only if a reachable edge actually needs it.
                let mut rhs = None;

                if binary.op == BinaryOpKind::And {
                    self.route(context, binary.left, &mut rhs, else_block)?;
                } else {
                    self.route(context, binary.left, then_block, &mut rhs)?;
                }

                if let Some(block) = rhs {
                    context.current_function()?.switch_to_block(block);
                    self.route(context, binary.right, then_block, else_block)?;
                }

                return Ok(());
            }
            _ => {}
        }

        let (then_block, else_block) =
            if let Some(truthy) = literal_truthiness(context.ast(), node_id) {
                let edge = if truthy { then_block } else { else_block };
                let target = *edge.get_or_insert_with(|| context.new_block());

                if Some(target) != self.join {
                    context.current_function()?.set_terminator(Terminator::Branch(target));

                    return Ok(());
                }

                (target, target)
            } else {
                (
                    *then_block.get_or_insert_with(|| context.new_block()),
                    *else_block.get_or_insert_with(|| context.new_block()),
                )
            };
        let value = context.lower_expr(node_id)?;
        let builder = context.current_function()?;

        if self.join == Some(then_block) || self.join == Some(else_block) {
            let predecessor =
                builder.current_block().ok_or_else(|| LoweringError::InternalError {
                    message: "No current block for logical operand".to_owned(),
                    span: Span::default(),
                })?;

            self.incoming.push((predecessor, value));
        }

        // The last operand of a value expression is returned without a truth test.
        builder.set_terminator(if then_block == else_block {
            Terminator::Branch(then_block)
        } else {
            Terminator::CondBranch { condition: value, then_block, else_block }
        });

        Ok(())
    }
}

impl LoweringContext<'_, '_> {
    pub(crate) fn lower_condition(
        &mut self,
        node_id: NodeId,
        then_block: BasicBlockId,
        else_block: BasicBlockId,
    ) -> LoweringResult<()> {
        Selection::default().route(self, node_id, &mut Some(then_block), &mut Some(else_block))
    }

    pub(super) fn lower_logical(
        &mut self,
        node_id: NodeId,
        binary: &BinaryOpExpr,
    ) -> LoweringResult<ValueId> {
        if let Some(selected) = selected_operand(self.ast(), binary) {
            return self.lower_expr(selected);
        }

        let join = self.new_block();
        let mut selection = Selection { incoming: vec![], join: Some(join) };

        selection.route(self, node_id, &mut Some(join), &mut Some(join))?;
        self.current_function()?.switch_to_block(join);

        let ty = self.query_expr_type_or_default(node_id);

        Ok(self.emit_value(MirOp::Phi { incoming: selection.incoming, ty }))
    }
}

/// Only discard a side-effect-free literal or a branch it proves unreachable.
fn selected_operand(ast: &Ast, binary: &BinaryOpExpr) -> Option<NodeId> {
    let truthy = literal_truthiness(ast, binary.left)?;

    Some(if truthy == (binary.op == BinaryOpKind::And) { binary.right } else { binary.left })
}
