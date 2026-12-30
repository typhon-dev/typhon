//! Dead Code Elimination Pass
//!
//! This pass removes instructions whose results are never used and unreachable basic blocks.
//! It works in three phases:
//! 1. Remove unreachable blocks and their phi inputs
//! 2. Mark live instructions via backward dataflow
//! 3. Remove dead instructions
use indexmap::{IndexMap, IndexSet};
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirInstr, MirOp, ValueId};

/// Dead code elimination optimization pass.
///
/// This pass removes:
/// - Unreachable basic blocks
/// - Side-effect-free instructions whose results are not live
///
/// Instructions with side effects are always kept:
/// - Function calls
/// - Method calls
/// - Store operations
/// - Reference count operations
/// - Raises and returns
#[derive(Clone, Copy, Debug)]
pub struct DeadCodeEliminator {
    /// Number of dead blocks removed.
    removed_blocks: usize,
    /// Number of dead instructions removed.
    removed_instrs: usize,
}

impl DeadCodeEliminator {
    /// Create a new dead code eliminator.
    #[must_use]
    pub const fn new() -> Self {
        Self { removed_blocks: 0, removed_instrs: 0 }
    }

    /// Eliminate dead code from the function.
    ///
    /// Returns `(blocks_removed, instrs_removed)`.
    pub fn eliminate_dead_code(&mut self, func: &mut MirFunction) -> (usize, usize) {
        self.removed_blocks = remove_unreachable_blocks(func);
        self.removed_instrs = 0;

        let live = find_live_values(func);

        for block in &mut func.blocks {
            block.instrs.retain(|instr| {
                let keep = has_side_effects(instr.op())
                    || instr.result().is_some_and(|id| live.contains(&id));

                self.removed_instrs += usize::from(!keep);

                keep
            });
        }

        (self.removed_blocks, self.removed_instrs)
    }
}

impl Default for DeadCodeEliminator {
    fn default() -> Self {
        Self::new()
    }
}

/// Find all live values using backward dataflow analysis.
fn find_live_values(func: &MirFunction) -> IndexSet<ValueId> {
    let mut live = IndexSet::new();
    let mut definitions = IndexMap::new();
    let mut pending = vec![];

    for block in &func.blocks {
        for instr in &block.instrs {
            if let Some(id) = instr.result() {
                definitions.insert(id, instr.op());
            }

            if has_side_effects(instr.op()) {
                instr.op().for_each_operand(|id| pending.push(id));
            }
        }

        block.terminator.for_each_operand(|id| pending.push(id));
    }

    // Follow each definition once, including loop-carried phi cycles.
    while let Some(id) = pending.pop() {
        if live.insert(id)
            && let Some(op) = definitions.get(&id)
        {
            op.for_each_operand(|operand| pending.push(operand));
        }
    }

    live
}

/// Find all reachable blocks using depth-first search from entry.
fn find_reachable_blocks(func: &MirFunction) -> IndexSet<BasicBlockId> {
    let mut reachable = IndexSet::new();
    let mut worklist = vec![];

    if func.blocks.is_empty() {
        return reachable;
    }

    // Start from entry block (always blocks[0])
    let entry_id = func.blocks[0].id;

    worklist.push(entry_id);
    reachable.insert(entry_id);

    while let Some(block_id) = worklist.pop() {
        // Find the block
        let Some(block) = func.blocks.iter().find(|b| b.id == block_id) else {
            continue;
        };

        // Add successors to worklist
        block.terminator.for_each_successor(|id| {
            if reachable.insert(id) {
                worklist.push(id);
            }
        });
    }

    reachable
}

/// Check if an instruction has side effects and must be kept.
const fn has_side_effects(op: &MirOp) -> bool {
    !op.produces_value() || matches!(op, MirOp::Call { .. } | MirOp::MethodCall { .. })
}

/// Discard obsolete incoming edges before tracing the operands of live phi nodes.
fn remove_unreachable_blocks(func: &mut MirFunction) -> usize {
    let reachable = find_reachable_blocks(func);
    let removed: IndexSet<_> =
        func.blocks.iter().map(|block| block.id).filter(|id| !reachable.contains(id)).collect();

    if removed.is_empty() {
        return 0;
    }

    func.blocks.retain(|block| reachable.contains(&block.id));

    for block in &mut func.blocks {
        block.predecessors.retain(|id| !removed.contains(id));
        block.successors.retain(|id| !removed.contains(id));

        for instr in &mut block.instrs {
            let (Some(id), MirOp::Phi { incoming, ty }) = (instr.result(), instr.op()) else {
                continue;
            };
            let incoming =
                incoming.iter().copied().filter(|(pred, _)| !removed.contains(pred)).collect();

            *instr = MirInstr::value(id, MirOp::Phi { incoming, ty: ty.clone() });
        }
    }

    removed.len()
}
