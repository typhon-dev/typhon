//! Expression lowering dispatcher.

use typhon_ast::expressions::{
    AttributeExpr,
    BinaryOpExpr,
    CallExpr,
    LiteralExpr,
    UnaryOpExpr,
    VariableExpr,
};
use typhon_ast::node::{AnyNode, NodeId};
use typhon_mir::instr::ValueId;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};

impl LoweringContext<'_, '_> {
    /// Lower an expression node to MIR.
    ///
    /// Returns the `ValueId` of the resulting value.
    ///
    /// ## Errors
    ///
    /// Returns an error if:
    /// - The node does not exist in the AST
    /// - The node is not a supported expression type
    /// - Lowering of a sub-expression fails
    pub fn lower_expr(&mut self, node_id: NodeId) -> LoweringResult<ValueId> {
        let node = self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Node not found: {node_id}"),
            span: Span::default(),
        })?;

        match &node.data {
            AnyNode::AttributeExpr(_) => self.lower_as::<AttributeExpr>(node_id),
            AnyNode::BinaryOpExpr(_) => self.lower_as::<BinaryOpExpr>(node_id),
            AnyNode::CallExpr(_) => self.lower_as::<CallExpr>(node_id),
            AnyNode::GroupingExpr(group) => self.lower_expr(group.expression),
            AnyNode::LiteralExpr(_) => self.lower_as::<LiteralExpr>(node_id),
            AnyNode::UnaryOpExpr(_) => self.lower_as::<UnaryOpExpr>(node_id),
            AnyNode::VariableExpr(_) => self.lower_as::<VariableExpr>(node_id),
            _ => Err(LoweringError::UnsupportedNode {
                node_kind: format!("{:?}", node.kind),
                span: node.span,
            }),
        }
    }
}
