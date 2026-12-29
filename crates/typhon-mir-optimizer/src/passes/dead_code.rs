//! Dead Code Elimination Pass
//!
//! This pass removes instructions whose results are never used and unreachable basic blocks.
//! It works in three phases:
//! 1. Mark reachable blocks via DFS from entry
//! 2. Mark live instructions via backward dataflow
//! 3. Remove dead instructions and blocks
use indexmap::IndexSet;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirInstr, Terminator, ValueId};

/// Dead code elimination optimization pass.
///
/// This pass removes:
/// - Unreachable basic blocks
/// - Instructions whose results are never used
/// - Instructions with no side effects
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
        self.removed_blocks = 0;
        self.removed_instrs = 0;

        // Phase 1: Mark reachable blocks
        let reachable = find_reachable_blocks(func);

        // Phase 2: Build use-def chains to find live values
        let live_values = find_live_values(func, &reachable);

        // Phase 3: Remove dead instructions and blocks
        self.remove_dead_code(func, &reachable, &live_values);

        (self.removed_blocks, self.removed_instrs)
    }

    /// Remove dead instructions and blocks.
    fn remove_dead_code(
        &mut self,
        func: &mut MirFunction,
        reachable: &IndexSet<BasicBlockId>,
        live: &IndexSet<ValueId>,
    ) {
        let mut value_counter = 0u32;

        // Remove dead instructions from reachable blocks
        for block in &mut func.blocks {
            if !reachable.contains(&block.id) {
                continue;
            }

            block.instrs.retain(|instr| {
                let value_id = ValueId(value_counter);

                value_counter += 1;

                // Keep if it has side effects or if its value is used
                let keep = has_side_effects(instr) || live.contains(&value_id);

                self.removed_instrs += usize::from(!keep);

                keep
            });
        }

        // Remove unreachable blocks
        func.blocks.retain(|block| {
            let keep = reachable.contains(&block.id);

            if !keep {
                self.removed_blocks += 1;
            }

            keep
        });
    }
}

impl Default for DeadCodeEliminator {
    fn default() -> Self {
        Self::new()
    }
}

/// Find all live values using backward dataflow analysis.
fn find_live_values(func: &MirFunction, reachable: &IndexSet<BasicBlockId>) -> IndexSet<ValueId> {
    let mut live = IndexSet::new();

    // Mark all values used in side-effecting instructions as live
    for block in &func.blocks {
        if !reachable.contains(&block.id) {
            continue;
        }

        for instr in &block.instrs {
            // Check if instruction has side effects
            if !has_side_effects(instr) {
                continue;
            }

            // Mark all used values as live
            mark_used_values(instr, &mut live);
        }

        // Terminator uses are always live
        mark_terminator_uses(&block.terminator, &mut live);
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
        worklist.extend(block.successors.iter().copied().filter(|id| reachable.insert(*id)));
    }

    reachable
}

/// Check if an instruction has side effects and must be kept.
const fn has_side_effects(instr: &MirInstr) -> bool {
    matches!(
        instr,
        MirInstr::Call { .. }
            | MirInstr::MethodCall { .. }
            | MirInstr::Store { .. }
            | MirInstr::StoreGlobal { .. }
            | MirInstr::SetItem { .. }
            | MirInstr::SetAttr { .. }
            | MirInstr::SetCapture { .. }
            | MirInstr::IncRef(_)
            | MirInstr::DecRef(_)
    )
}

/// Mark all values used by a terminator as live.
fn mark_terminator_uses(terminator: &Terminator, live: &mut IndexSet<ValueId>) {
    match terminator {
        Terminator::CondBranch { condition, .. } => {
            live.insert(*condition);
        }
        Terminator::Return(Some(value)) | Terminator::Raise(value) => {
            live.insert(*value);
        }
        Terminator::Invoke { callee, args, .. } => {
            live.insert(*callee);

            for arg in args {
                live.insert(*arg);
            }
        }
        Terminator::Branch(_) | Terminator::Return(None) | Terminator::Unreachable => {
            // No values used
        }
    }
}

/// Mark all values used by an instruction as live.
fn mark_used_values(instr: &MirInstr, live: &mut IndexSet<ValueId>) {
    match instr {
        MirInstr::BinOp { lhs, rhs, .. } => {
            live.insert(*lhs);
            live.insert(*rhs);
        }
        MirInstr::UnOp { operand, .. } => {
            live.insert(*operand);
        }
        MirInstr::Call { callee, args, .. } => {
            live.insert(*callee);

            for arg in args {
                live.insert(*arg);
            }
        }
        MirInstr::MethodCall { object, args, .. } => {
            live.insert(*object);

            for arg in args {
                live.insert(*arg);
            }
        }
        MirInstr::Store { value, .. }
        | MirInstr::StoreGlobal { value, .. }
        | MirInstr::Cast { value, .. } => {
            live.insert(*value);
        }
        MirInstr::GetItem { object, key, .. } => {
            live.insert(*object);
            live.insert(*key);
        }
        MirInstr::SetItem { object, key, value } => {
            live.insert(*object);
            live.insert(*key);
            live.insert(*value);
        }
        MirInstr::GetAttr { object, .. } | MirInstr::InstanceOf { object, .. } => {
            live.insert(*object);
        }
        MirInstr::SetAttr { object, value, .. } => {
            live.insert(*object);
            live.insert(*value);
        }
        MirInstr::CreateClosure { captures, .. } => {
            for cap in captures {
                live.insert(*cap);
            }
        }
        MirInstr::GetCapture { closure, .. } => {
            live.insert(*closure);
        }
        MirInstr::SetCapture { closure, value, .. } => {
            live.insert(*closure);
            live.insert(*value);
        }
        MirInstr::Phi { incoming, .. } => {
            for (_, value) in incoming {
                live.insert(*value);
            }
        }
        MirInstr::IncRef(val) | MirInstr::DecRef(val) => {
            live.insert(*val);
        }
        MirInstr::Const(_)
        | MirInstr::Load { .. }
        | MirInstr::LoadGlobal { .. }
        | MirInstr::AllocObject { .. }
        | MirInstr::GetClassAttr { .. } => {
            // These don't use values
        }
    }
}
