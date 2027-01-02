//! Prove that a closed MIR function can run without boxed values or overflowing integers.

use rustc_hash::FxHashMap;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{
    BasicBlockId,
    BinOpKind,
    MirConst,
    MirInstr,
    MirOp,
    Terminator,
    UnOpKind,
    ValueId,
};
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

    fn truthy(&self, id: ValueId) -> CodegenResult<bool> {
        match self.value(id)? {
            MirConst::Bool(value) => Ok(*value),
            MirConst::Int(value) => Ok(*value != 0),
            _ => Err(unsupported_operation()),
        }
    }

    fn value(&self, id: ValueId) -> CodegenResult<&MirConst> {
        self.values.get(&id).ok_or(CodegenError::ValueNotFound(id))
    }
}

/// Check all edges, even on untaken paths. MIR block IDs need not be dense or in execution order,
/// and the builder does not require cached predecessor and successor lists to be populated.
fn checked_blocks(blocks: &[BasicBlock]) -> CodegenResult<FxHashMap<BasicBlockId, usize>> {
    let mut indices = FxHashMap::default();
    let mut incoming = vec![0usize; blocks.len()];

    for (index, block) in blocks.iter().enumerate() {
        if indices.insert(block.id, index).is_some() {
            return Err(CodegenError::InvalidFunction(format!(
                "duplicate native block {:?}",
                block.id
            )));
        }
    }

    for block in blocks {
        let mut missing = None;

        block.terminator.for_each_successor(|target| {
            if let Some(&index) = indices.get(&target) {
                incoming[index] += 1;
            } else {
                missing = Some(target);
            }
        });

        if let Some(target) = missing {
            return Err(CodegenError::BlockNotFound(target));
        }
    }

    if incoming.first() != Some(&0) {
        return Err(CodegenError::InvalidFunction(
            "expected a native entry block without predecessors".to_owned(),
        ));
    }

    // Removing all sources must exhaust an acyclic graph, including disconnected blocks.
    let mut ready: Vec<_> = (0..blocks.len()).filter(|&index| incoming[index] == 0).collect();
    let mut visited = 0;

    while let Some(index) = ready.pop() {
        visited += 1;
        blocks[index].terminator.for_each_successor(|target| {
            let next = indices[&target];

            incoming[next] -= 1;

            if incoming[next] == 0 {
                ready.push(next);
            }
        });
    }

    if visited != blocks.len() {
        return Err(CodegenError::InvalidFunction("native loops are not supported yet".to_owned()));
    }

    Ok(indices)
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

/// Prove that a function qualifies for native values, independently of its name or output.
#[expect(
    clippy::redundant_pub_crate,
    reason = "The private native validator must be visible to sibling modules without unreachable pub items."
)]
pub(crate) fn validate_function(entry: &MirFunction) -> CodegenResult<()> {
    if !entry.params.is_empty()
        || !entry.captures.is_empty()
        || !matches!(entry.return_type, MirType::Int | MirType::None)
    {
        return Err(CodegenError::InvalidFunction(
            "native entry must take no arguments and return int or None".to_owned(),
        ));
    }

    if entry.locals.iter().any(|slot| !matches!(slot.ty, MirType::Int | MirType::Bool)) {
        return Err(unsupported_operation());
    }

    let indices = checked_blocks(&entry.blocks)?;

    validate_operations(entry)?;

    // Without parameters, calls or external inputs the entry has one provable path. Check each
    // intermediate on that path, not arithmetic skipped by a branch or a short-circuit condition.
    let mut state = State { locals: vec![None; entry.locals.len()], values: FxHashMap::default() };
    let mut block = &entry.blocks[0];

    loop {
        for instruction in &block.instrs {
            state.evaluate(instruction)?;
        }

        let target = match block.terminator {
            Terminator::Branch(target) => target,
            Terminator::CondBranch { condition, then_block, else_block } => {
                if state.truthy(condition)? { then_block } else { else_block }
            }
            Terminator::Return(Some(result)) => {
                state.value(result)?;

                return Ok(());
            }
            _ => return Err(unsupported_operation()),
        };

        block = &entry.blocks[indices[&target]];
    }
}

/// Every block is emitted into LLVM. Require supported operations and compatible terminators
/// independently of the path that the overflow proof takes.
fn validate_operations(entry: &MirFunction) -> CodegenResult<()> {
    let mut types = FxHashMap::default();

    for instruction in entry.blocks.iter().flat_map(|block| &block.instrs) {
        let ty = match instruction.op() {
            MirOp::Const(MirConst::Int(_)) => &MirType::Int,
            MirOp::Const(MirConst::Bool(_)) => &MirType::Bool,
            MirOp::Const(MirConst::None) => &MirType::None,
            MirOp::Store { .. } => continue,
            MirOp::Load { ty, .. }
            | MirOp::UnOp { ty, op: UnOpKind::Neg, .. }
            | MirOp::BinOp {
                ty,
                op:
                    BinOpKind::Add
                    | BinOpKind::Sub
                    | BinOpKind::Eq
                    | BinOpKind::Ne
                    | BinOpKind::Lt
                    | BinOpKind::Le
                    | BinOpKind::Gt
                    | BinOpKind::Ge,
                ..
            } => ty,
            _ => return Err(unsupported_operation()),
        };
        let id = instruction.result().ok_or_else(unsupported_operation)?;

        if types.insert(id, ty).is_some() {
            return Err(CodegenError::InvalidFunction(format!("duplicate native value {id:?}")));
        }
    }

    for block in &entry.blocks {
        match block.terminator {
            Terminator::Branch(_) => {}
            Terminator::CondBranch { condition, .. }
                if matches!(types.get(&condition), Some(MirType::Int | MirType::Bool)) => {}
            Terminator::Return(Some(result))
                if types.get(&result).copied() == Some(&entry.return_type) => {}
            _ => {
                return Err(CodegenError::InvalidFunction(
                    "invalid native branch or return type".to_owned(),
                ));
            }
        }
    }

    Ok(())
}
