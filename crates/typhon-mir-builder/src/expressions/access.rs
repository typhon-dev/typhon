//! Attribute access expression lowering.

use typhon_ast::expressions::AttributeExpr;
use typhon_ast::node::NodeID;
use typhon_mir::instr::{MIRInstr, ValueID};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<AttributeExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, node_id: NodeID, attribute: &AttributeExpr) -> LoweringResult<ValueID> {
        let object = self.lower_expr(attribute.value)?;
        let ty = self.query_expr_type_or_default(node_id);
        let name =
            self.ast().resolve(attribute.name).ok_or_else(|| LoweringError::InternalError {
                message: "Attribute name not found".to_string(),
                span: self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span),
            })?;

        Ok(self.emit(MIRInstr::GetAttr { object, attr: name.to_string(), ty }))
    }
}
