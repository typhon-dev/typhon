//! Operator expression lowering.

use typhon_ast::expressions::{BinaryOpExpr, BinaryOpKind, UnaryOpExpr, UnaryOpKind};
use typhon_ast::node::NodeID;
use typhon_mir::instr::{BinOpKind, MIRInstr, UnOpKind, ValueID};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<BinaryOpExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, node_id: NodeID, binary: &BinaryOpExpr) -> LoweringResult<ValueID> {
        let lhs = self.lower_expr(binary.left)?;
        let rhs = self.lower_expr(binary.right)?;
        let op = map_binary_op(binary.op)?;
        let ty = self.query_expr_type_or_default(node_id);

        Ok(self.emit(MIRInstr::BinOp { op, lhs, rhs, ty }))
    }
}

impl Lower<UnaryOpExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, node_id: NodeID, unary: &UnaryOpExpr) -> LoweringResult<ValueID> {
        let operand = self.lower_expr(unary.operand)?;
        let op = map_unary_op(unary.op);
        let ty = self.query_expr_type_or_default(node_id);

        Ok(self.emit(MIRInstr::UnOp { op, operand, ty }))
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
        BinaryOpKind::And => Ok(BinOpKind::And),
        BinaryOpKind::Or => Ok(BinOpKind::Or),
        BinaryOpKind::BitAnd => Ok(BinOpKind::BitAnd),
        BinaryOpKind::BitOr => Ok(BinOpKind::BitOr),
        BinaryOpKind::BitXor => Ok(BinOpKind::BitXor),
        BinaryOpKind::LShift => Ok(BinOpKind::Shl),
        BinaryOpKind::RShift => Ok(BinOpKind::Shr),
        BinaryOpKind::Is
        | BinaryOpKind::IsNot
        | BinaryOpKind::In
        | BinaryOpKind::NotIn
        | BinaryOpKind::MatMul => Err(LoweringError::UnsupportedNode {
            node_kind: format!("Binary operator: {op:?}"),
            span: Span::default(),
        }),
    }
}

const fn map_unary_op(op: UnaryOpKind) -> UnOpKind {
    match op {
        UnaryOpKind::Not => UnOpKind::Not,
        UnaryOpKind::BitNot => UnOpKind::BitNot,
        UnaryOpKind::Neg | UnaryOpKind::Pos => UnOpKind::Neg,
    }
}
