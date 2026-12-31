//! Operator expression lowering.

use typhon_ast::expressions::{BinaryOpExpr, BinaryOpKind, UnaryOpExpr, UnaryOpKind};
use typhon_ast::node::NodeId;
use typhon_mir::instr::{BinOpKind, MirOp, UnOpKind, ValueId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<BinaryOpExpr> for LoweringContext<'_, '_> {
    type Output = ValueId;

    fn lower(&mut self, node_id: NodeId, binary: &BinaryOpExpr) -> LoweringResult<ValueId> {
        if matches!(binary.op, BinaryOpKind::And | BinaryOpKind::Or) {
            return self.lower_logical(node_id, binary);
        }

        let lhs = self.lower_expr(binary.left)?;
        let rhs = self.lower_expr(binary.right)?;
        let op = map_binary_op(binary.op)?;
        let ty = self.query_expr_type_or_default(node_id);

        Ok(self.emit_value(MirOp::BinOp { op, lhs, rhs, ty }))
    }
}

impl Lower<UnaryOpExpr> for LoweringContext<'_, '_> {
    type Output = ValueId;

    fn lower(&mut self, node_id: NodeId, unary: &UnaryOpExpr) -> LoweringResult<ValueId> {
        let operand = self.lower_expr(unary.operand)?;
        let op = match unary.op {
            UnaryOpKind::Pos => return Ok(operand),
            UnaryOpKind::Neg => UnOpKind::Neg,
            UnaryOpKind::Not => UnOpKind::Not,
            UnaryOpKind::BitNot => UnOpKind::BitNot,
        };
        let ty = self.query_expr_type_or_default(node_id);

        Ok(self.emit_value(MirOp::UnOp { op, operand, ty }))
    }
}

fn map_binary_op(op: BinaryOpKind) -> Result<BinOpKind, LoweringError> {
    match op {
        BinaryOpKind::Add => Ok(BinOpKind::Add),
        BinaryOpKind::Sub => Ok(BinOpKind::Sub),
        BinaryOpKind::Mul => Ok(BinOpKind::Mul),
        BinaryOpKind::Div => Ok(BinOpKind::Div),
        BinaryOpKind::FloorDiv => Ok(BinOpKind::FloorDiv),
        BinaryOpKind::Mod => Ok(BinOpKind::Mod),
        BinaryOpKind::Pow => Ok(BinOpKind::Pow),
        BinaryOpKind::Eq => Ok(BinOpKind::Eq),
        BinaryOpKind::NotEq => Ok(BinOpKind::Ne),
        BinaryOpKind::Lt => Ok(BinOpKind::Lt),
        BinaryOpKind::LtEq => Ok(BinOpKind::Le),
        BinaryOpKind::Gt => Ok(BinOpKind::Gt),
        BinaryOpKind::GtEq => Ok(BinOpKind::Ge),
        BinaryOpKind::BitAnd => Ok(BinOpKind::BitAnd),
        BinaryOpKind::BitOr => Ok(BinOpKind::BitOr),
        BinaryOpKind::BitXor => Ok(BinOpKind::BitXor),
        BinaryOpKind::LShift => Ok(BinOpKind::Shl),
        BinaryOpKind::RShift => Ok(BinOpKind::Shr),
        BinaryOpKind::And
        | BinaryOpKind::Or
        | BinaryOpKind::Is
        | BinaryOpKind::IsNot
        | BinaryOpKind::In
        | BinaryOpKind::NotIn
        | BinaryOpKind::MatMul => Err(LoweringError::UnsupportedNode {
            node_kind: format!("Binary operator: {op:?}"),
            span: Span::default(),
        }),
    }
}
