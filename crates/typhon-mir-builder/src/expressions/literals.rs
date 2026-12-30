//! Literal expression lowering.

use typhon_ast::expressions::{LiteralExpr, LiteralValue};
use typhon_ast::node::NodeId;
use typhon_mir::instr::{MirConst, MirInstr, ValueId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<LiteralExpr> for LoweringContext<'_, '_> {
    type Output = ValueId;

    fn lower(&mut self, _node_id: NodeId, literal: &LiteralExpr) -> LoweringResult<ValueId> {
        let mir_const = match &literal.kind {
            LiteralValue::Bool(value) => MirConst::Bool(*value),
            LiteralValue::Int(value) => MirConst::Int(*value),
            LiteralValue::Float(value) => MirConst::Float(*value),
            LiteralValue::String(symbol) => MirConst::Str(
                self.ast().resolve(*symbol).unwrap_or("<invalid-string-symbol>").to_string(),
            ),
            LiteralValue::None => MirConst::None,
            LiteralValue::Bytes(_) | LiteralValue::Ellipsis => {
                return Err(LoweringError::UnsupportedNode {
                    node_kind: format!("Unsupported literal type: {:?}", literal.kind),
                    span: Span::default(),
                });
            }
        };

        Ok(self.emit(MirInstr::Const(mir_const)))
    }
}
