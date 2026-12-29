//! Literal expression lowering.

use typhon_ast::expressions::{LiteralExpr, LiteralValue};
use typhon_ast::node::NodeID;
use typhon_mir::instr::{MIRConst, MIRInstr, ValueID};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<LiteralExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, _node_id: NodeID, literal: &LiteralExpr) -> LoweringResult<ValueID> {
        let mir_const = match &literal.kind {
            LiteralValue::Bool(value) => MIRConst::Bool(*value),
            LiteralValue::Int(value) => MIRConst::Int(*value),
            LiteralValue::Float(value) => MIRConst::Float(*value),
            LiteralValue::String(symbol) => MIRConst::Str(
                self.ast().resolve(*symbol).unwrap_or("<invalid-string-symbol>").to_string(),
            ),
            LiteralValue::None => MIRConst::None,
            LiteralValue::Bytes(_) | LiteralValue::Ellipsis => {
                return Err(LoweringError::UnsupportedNode {
                    node_kind: format!("Unsupported literal type: {:?}", literal.kind),
                    span: Span::default(),
                });
            }
        };

        Ok(self.emit(MIRInstr::Const(mir_const)))
    }
}
