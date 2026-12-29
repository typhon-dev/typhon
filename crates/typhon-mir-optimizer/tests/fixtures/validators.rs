//! Test-specific validation helpers.
use typhon_mir::function::MirFunction;
use typhon_mir::instr::MirInstr;

/// Helper to count `BinOp` instructions in a function.
#[must_use]
pub fn count_binop_instrs(func: &MirFunction) -> usize {
    func.blocks[0].instrs.iter().filter(|instr| matches!(instr, MirInstr::BinOp { .. })).count()
}

/// Helper to count basic blocks in a function.
#[must_use]
pub const fn count_blocks(func: &MirFunction) -> usize {
    func.blocks.len()
}

/// Helper to count Const instructions in a function.
#[must_use]
pub fn count_const_instrs(func: &MirFunction) -> usize {
    func.blocks[0].instrs.iter().filter(|instr| matches!(instr, MirInstr::Const(_))).count()
}

/// Helper to count instructions in a function.
#[must_use]
pub fn count_instrs(func: &MirFunction) -> usize {
    func.blocks.iter().map(|block| block.instrs.len()).sum()
}
