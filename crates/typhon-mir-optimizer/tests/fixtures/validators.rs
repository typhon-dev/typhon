//! MIR size measurements for optimizer tests.
use typhon_mir::function::MirFunction;
use typhon_mir::instr::MirInstr;

/// Measurements on optimizer inputs and outputs.
pub trait FunctionCounts {
    /// Count basic blocks.
    #[must_use]
    fn count_blocks(&self) -> usize;

    /// Count `Const` instructions in the entry block.
    #[must_use]
    fn count_const_instrs(&self) -> usize;

    /// Count instructions across all blocks.
    #[must_use]
    fn count_instrs(&self) -> usize;
}

impl FunctionCounts for MirFunction {
    fn count_blocks(&self) -> usize {
        self.blocks.len()
    }

    fn count_const_instrs(&self) -> usize {
        self.blocks[0].instrs.iter().filter(|instr| matches!(instr, MirInstr::Const(_))).count()
    }

    fn count_instrs(&self) -> usize {
        self.blocks.iter().map(|block| block.instrs.len()).sum()
    }
}
