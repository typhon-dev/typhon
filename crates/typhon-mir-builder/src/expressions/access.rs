//! Attribute access expression lowering.

use typhon_ast::expressions::AttributeExpr;
use typhon_ast::node::NodeId;
use typhon_mir::instr::{MirOp, ValueId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<AttributeExpr> for LoweringContext<'_, '_> {
    type Output = ValueId;

    fn lower(&mut self, node_id: NodeId, attribute: &AttributeExpr) -> LoweringResult<ValueId> {
        let object = self.lower_expr(attribute.value)?;
        let ty = self.query_expr_type_or_default(node_id);
        let name =
            self.ast().resolve(attribute.name).ok_or_else(|| LoweringError::InternalError {
                message: "Attribute name not found".to_string(),
                span: self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span),
            })?;

        Ok(self.emit_value(MirOp::GetAttr { object, attr: name.to_string(), ty }))
    }
}
