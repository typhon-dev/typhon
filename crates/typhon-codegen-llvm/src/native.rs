//! Prove that a standalone entry can run without boxed values or overflowing integers.

use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BinOpKind, MirConst, MirInstr, MirOp, Terminator, UnOpKind, ValueId};
use typhon_mir::types::MirType;

use crate::error::{CodegenError, CodegenResult};

/// Stores change slots, but a load snapshots the value at that point in execution.
struct State {
    locals: Vec<Option<MirConst>>,
    values: FxHashMap<ValueId, MirConst>,
}

impl State {
    fn evaluate(&mut self, instruction: &MirInstr) -> CodegenResult<()> {
        let value = match *instruction.op() {
            MirOp::Const(ref value @ (MirConst::Int(_) | MirConst::Bool(_) | MirConst::None)) => {
                value.clone()
            }
            MirOp::Store { local, value } => {
                let stored = self.value(value)?.clone();
                let slot = self
                    .locals
                    .get_mut(local.0 as usize)
                    .ok_or(CodegenError::LocalNotFound(local))?;

                *slot = Some(stored);

                return Ok(());
            }
            MirOp::Load { local, .. } => {
                let slot =
                    self.locals.get(local.0 as usize).ok_or(CodegenError::LocalNotFound(local))?;

                slot.clone().ok_or_else(|| {
                    CodegenError::InvalidFunction(format!("uninitialized native local {local:?}"))
                })?
            }
            MirOp::UnOp { op: UnOpKind::Neg, operand, ty: MirType::Int } => MirConst::Int(
                self.integer(operand)?.checked_neg().ok_or_else(|| overflow("negation"))?,
            ),
            MirOp::BinOp { lhs, op, rhs, ref ty } => {
                let left = self.integer(lhs)?;
                let right = self.integer(rhs)?;

                match (op, ty) {
                    (BinOpKind::Add, MirType::Int) => {
                        MirConst::Int(left.checked_add(right).ok_or_else(|| overflow("addition"))?)
                    }
                    (BinOpKind::Sub, MirType::Int) => MirConst::Int(
                        left.checked_sub(right).ok_or_else(|| overflow("subtraction"))?,
                    ),
                    (BinOpKind::Eq, MirType::Bool) => MirConst::Bool(left == right),
                    (BinOpKind::Ne, MirType::Bool) => MirConst::Bool(left != right),
                    (BinOpKind::Lt, MirType::Bool) => MirConst::Bool(left < right),
                    (BinOpKind::Le, MirType::Bool) => MirConst::Bool(left <= right),
                    (BinOpKind::Gt, MirType::Bool) => MirConst::Bool(left > right),
                    (BinOpKind::Ge, MirType::Bool) => MirConst::Bool(left >= right),
                    _ => return Err(unsupported_operation()),
                }
            }
            _ => return Err(unsupported_operation()),
        };
        let id = instruction.result().ok_or_else(unsupported_operation)?;

        self.values.insert(id, value);

        Ok(())
    }

    fn integer(&self, id: ValueId) -> CodegenResult<i64> {
        match self.value(id)? {
            MirConst::Int(value) => Ok(*value),
            _ => Err(CodegenError::InvalidFunction("expected a native integer".to_owned())),
        }
    }

    fn value(&self, id: ValueId) -> CodegenResult<&MirConst> {
        self.values.get(&id).ok_or(CodegenError::ValueNotFound(id))
    }
}

fn overflow(operation: &str) -> CodegenError {
    CodegenError::InstructionTranslationError(format!("native integer overflow in {operation}"))
}

fn unsupported_operation() -> CodegenError {
    CodegenError::InvalidFunction(
        "unsupported native operation: expected integer arithmetic, comparison or a local access"
            .to_owned(),
    )
}

/// Validate the entry before selecting unboxed representations for LLVM translation.
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private entry validator must be visible to sibling modules without unreachable pub items."
)]
pub(crate) fn validate_entry(entry: &MirFunction) -> CodegenResult<()> {
    if !entry.params.is_empty()
        || !entry.captures.is_empty()
        || !matches!(entry.return_type, MirType::Int | MirType::None)
    {
        return Err(CodegenError::InvalidFunction(
            "native entry must take no arguments and return int or None".to_owned(),
        ));
    }

    let [block] = entry.blocks.as_slice() else {
        return Err(CodegenError::InvalidFunction(
            "native control flow is not supported yet".to_owned(),
        ));
    };
    let Terminator::Return(Some(result)) = block.terminator else {
        return Err(unsupported_operation());
    };

    if entry.locals.iter().any(|slot| !matches!(slot.ty, MirType::Int | MirType::Bool)) {
        return Err(unsupported_operation());
    }

    let mut state = State { locals: vec![None; entry.locals.len()], values: FxHashMap::default() };

    for instruction in &block.instrs {
        state.evaluate(instruction)?;
    }

    match (&entry.return_type, state.value(result)?) {
        (MirType::Int, MirConst::Int(_)) | (MirType::None, MirConst::None) => Ok(()),
        _ => Err(CodegenError::InvalidFunction("incorrect native return type".to_owned())),
    }
}
