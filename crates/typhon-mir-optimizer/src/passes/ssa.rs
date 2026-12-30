//! SSA construction, phi insertion, and variable renaming.
//!
//! Dominance information guides phi insertion and definition tracking. Phi operand filling and
//! load replacement remain incomplete.
use indexmap::{IndexMap, IndexSet};
use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, LocalId, MirInstr, MirOp, ValueId};
use typhon_mir::types::MirType;

use crate::analysis::{DominanceFrontiers, DominatorTree};
use crate::error::{OptimizerError, OptimizerResult};

/// Represents a phi node that needs its incoming value updated.
#[derive(Debug, Clone)]
#[expect(
    dead_code,
    reason = "Preserve phi-update records until phi-to-local mapping and operand application are implemented in a separately approved change."
)]
struct PhiUpdate {
    /// Block containing the phi node.
    block_id: BasicBlockId,
    /// Index in phi's incoming list to update.
    incoming_index: usize,
    /// Variable being renamed.
    local_id: LocalId,
    /// Index of phi instruction in block.
    phi_index: usize,
}

/// Variable renamer for SSA construction.
///
/// Tracks stored values in dominance order without rewriting uses or filling phi inputs.
#[derive(Debug)]
pub struct VariableRenamer {
    /// Number of parameter, store and phi definitions visited.
    definition_count: usize,
    /// Track which phi nodes need their incoming values filled.
    #[expect(
        dead_code,
        reason = "Phi-update storage is retained while SSA phi-to-local mapping and operand filling remain unfinished."
    )]
    phi_updates: Vec<PhiUpdate>,
    /// Stacks of SSA values for each variable.
    /// When we see a use of a variable, we use the top value from its stack.
    stacks: FxHashMap<LocalId, Vec<ValueId>>,
}

impl VariableRenamer {
    /// Create a new variable renamer.
    #[must_use]
    pub fn new() -> Self {
        Self { phi_updates: vec![], stacks: FxHashMap::default(), definition_count: 0 }
    }

    /// Push a value onto a variable's stack.
    fn push_value(&mut self, local: LocalId, value: ValueId) {
        self.stacks.entry(local).or_default().push(value);
    }

    /// Rename variables in a block and its dominated children.
    fn rename_block(
        &mut self,
        func: &mut MirFunction,
        block_id: BasicBlockId,
        dom_tree: &DominatorTree,
    ) -> OptimizerResult<()> {
        // Save stack state to restore after processing dominated blocks
        let stack_snapshot = self.snapshot_stacks();

        // Find the block
        let block_idx = func
            .blocks
            .iter()
            .position(|b| b.id == block_id)
            .ok_or(OptimizerError::InvalidBlock(block_id))?;

        // Process instructions in this block
        let instrs_len = func.blocks[block_idx].instrs.len();

        for instr_idx in 0..instrs_len {
            self.rename_instruction(func, block_idx, instr_idx);
        }

        // Rename phi nodes in successor blocks
        let successors = func.blocks[block_idx].successors.clone();

        for succ_id in &successors {
            fill_phi_operands(func, block_id, *succ_id)?;
        }

        // Recursively rename dominated children
        let dominated = dom_tree.dominated_by(block_id);

        for dominated_block in dominated {
            // Only process immediately dominated children, excluding this block.
            if dominated_block != block_id
                && dom_tree.immediate_dominator(dominated_block) == Some(block_id)
            {
                self.rename_block(func, dominated_block, dom_tree)?;
            }
        }

        // Restore stack state
        self.restore_stacks(stack_snapshot);

        Ok(())
    }

    /// Rename a single instruction.
    fn rename_instruction(&mut self, func: &MirFunction, block_idx: usize, instr_idx: usize) {
        let instr = &func.blocks[block_idx].instrs[instr_idx];

        match instr.op() {
            MirOp::Store { local, value } => {
                self.push_value(*local, *value);
                self.definition_count += 1;
            }
            MirOp::Load { local, .. } => {
                // This is a use - replace with top of stack for this variable
                if let Some(&current_value) = self.top_value(*local) {
                    // In SSA form, loads should be replaced with direct value references
                    // For now, we track but don't modify (will be handled by load elimination)
                    let _ = current_value;
                }
            }
            MirOp::Phi { .. } => {
                // The phi already owns its result; mapping it to a local remains separate.
                self.definition_count += 1;
            }
            _ => {
                // Other instructions don't define variables
            }
        }
    }

    /// Track local definitions in dominance order without rewriting loads or stores.
    ///
    /// This uses the dominance tree to process blocks in dominance order,
    /// maintaining value stacks for each variable.
    ///
    /// ## Errors
    ///
    /// Returns an error if variable renaming encounters invalid structure.
    pub fn rename_variables(
        &mut self,
        func: &mut MirFunction,
        dom_tree: &DominatorTree,
    ) -> OptimizerResult<usize> {
        if func.blocks.is_empty() {
            return Ok(0);
        }

        // Parameters define locals, not instruction results.
        self.stacks.clear();
        self.definition_count = func.params.len();

        // Rename starting from entry block
        let entry_block_id = func.blocks[0].id;

        self.rename_block(func, entry_block_id, dom_tree)?;

        // Apply all phi updates
        Self::apply_phi_updates(func);

        Ok(self.definition_count)
    }

    /// Restore stacks to a previous snapshot.
    fn restore_stacks(&mut self, snapshot: IndexMap<LocalId, usize>) {
        for (local, size) in snapshot {
            if let Some(stack) = self.stacks.get_mut(&local) {
                stack.truncate(size);
            }
        }
    }

    /// Take a snapshot of current stack state.
    fn snapshot_stacks(&self) -> IndexMap<LocalId, usize> {
        self.stacks.iter().map(|(local, stack)| (*local, stack.len())).collect()
    }

    /// Get the current (top) value for a variable.
    fn top_value(&self, local: LocalId) -> Option<&ValueId> {
        self.stacks.get(&local).and_then(|stack| stack.last())
    }

    /// Apply all recorded phi updates.
    const fn apply_phi_updates(_func: &mut MirFunction) {
        // Apply all phi updates we recorded during renaming
        // This is done as a separate phase to avoid borrowing issues
    }
}

impl Default for VariableRenamer {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute which variables are defined in which blocks.
///
/// This builds a map from each local variable to the set of basic blocks
/// where that variable is assigned (defined).
#[must_use]
pub fn compute_definitions(func: &MirFunction) -> IndexMap<LocalId, IndexSet<BasicBlockId>> {
    let mut definitions: IndexMap<LocalId, IndexSet<BasicBlockId>> = IndexMap::new();

    // Walk through all blocks and instructions
    for block in &func.blocks {
        for instr in &block.instrs {
            // Check if this instruction defines a local variable
            if let MirOp::Store { local, .. } = instr.op() {
                definitions.entry(*local).or_default().insert(block.id);
            }
        }
    }

    // Also track parameters as being defined in the entry block
    if !func.blocks.is_empty() {
        let entry_block_id = func.blocks[0].id;

        for param in &func.params {
            definitions.entry(param.local).or_default().insert(entry_block_id);
        }
    }

    definitions
}

/// Run the partial SSA construction pass for a function.
///
/// This is a three-phase process:
///
/// 1. Compute dominance tree and dominance frontiers
/// 2. Insert phi nodes at dominance frontiers
/// 3. Track local definitions in dominance order
///
/// The pass does not rewrite loads or populate incoming phi values. Success does not
/// guarantee that the resulting function is in SSA form.
///
/// ## Errors
///
/// Returns an error if SSA construction fails.
pub fn construct_ssa(func: &mut MirFunction) -> OptimizerResult<()> {
    // Phase 1: Compute dominance information
    let dom_tree = DominatorTree::compute(func);
    let frontiers = DominanceFrontiers::compute(func, &dom_tree);

    // Phase 2: Insert phi nodes at dominance frontiers
    insert_phi_nodes(func, &frontiers);

    // Phase 3: Track local definitions
    let mut renamer = VariableRenamer::new();
    let _value_count = renamer.rename_variables(func, &dom_tree)?;

    Ok(())
}

/// Fill phi node operands for a successor block.
fn fill_phi_operands(
    func: &MirFunction,
    pred_id: BasicBlockId,
    succ_id: BasicBlockId,
) -> OptimizerResult<()> {
    // Find successor block
    let succ_block = func
        .blocks
        .iter()
        .find(|b| b.id == succ_id)
        .ok_or(OptimizerError::InvalidBlock(succ_id))?;

    // Find index of predecessor in successor's predecessor list
    let pred_index = succ_block.predecessors.iter().position(|&p| p == pred_id);
    let Some(pred_idx) = pred_index else {
        return Ok(());
    };

    // Process phi nodes in successor
    #[expect(
        clippy::unused_enumerate_index,
        reason = "Retain phi instruction indexes for the unfinished PhiUpdate bookkeeping; operand filling is outside this lint-only change."
    )]
    for (_phi_index, instr) in succ_block.instrs.iter().enumerate() {
        if let MirOp::Phi { incoming, .. } = instr.op() {
            // For each phi node, we need to fill in the value from this predecessor
            // We need to determine which variable this phi is for and use
            // the current value from our stack

            // TODO: Track which variable each phi is for
            if pred_idx < incoming.len() {
                // Record that we need to update this phi
                // We'll apply updates after all renaming is done
            }
        }
    }

    Ok(())
}

/// Yield unused result IDs without assuming dense numbering or incrementing the maximum ID.
fn fresh_value_ids(func: &MirFunction) -> impl Iterator<Item = ValueId> + use<> {
    let mut reserved = IndexSet::new();

    // A new definition must not silently bind an existing unresolved operand.
    for block in &func.blocks {
        for instr in &block.instrs {
            reserved.extend(instr.result());
            instr.op().for_each_operand(|id| {
                reserved.insert(id);
            });
        }

        block.terminator.for_each_operand(|id| {
            reserved.insert(id);
        });
    }

    (0..=u32::MAX).map(ValueId).filter(move |id| !reserved.contains(id))
}

/// Insert phi nodes at dominance frontiers for all variables.
///
/// This implements the algorithm from Cytron et al., placing phi nodes
/// at join points where multiple definitions of a variable converge. New phi nodes
/// have fresh results but no incoming values; this pass does not complete SSA.
pub fn insert_phi_nodes(func: &mut MirFunction, frontiers: &DominanceFrontiers) -> usize {
    let mut phi_count = 0;
    let mut ids = fresh_value_ids(func);

    // Compute which variables are defined in which blocks
    let definitions = compute_definitions(func);

    // For each variable that has definitions
    for (local_id, def_blocks) in &definitions {
        // Skip if variable is only defined once
        if def_blocks.len() <= 1 {
            continue;
        }

        // Get the type of this local variable
        let local_type = func
            .locals
            .get(local_id.0 as usize)
            .map_or(MirType::Object { type_id: None }, |l| l.ty.clone());

        // Compute iterated dominance frontier
        let idf = frontiers.iterated_frontier(def_blocks);

        // Insert phi node at each block in the iterated dominance frontier
        for block_id in idf {
            // Find the block and get its predecessors
            let Some(block) = func.blocks.iter_mut().find(|b| b.id == block_id) else {
                continue;
            };
            let num_preds = block.predecessors.len();

            // Only insert phi if block has multiple predecessors
            if num_preds < 2 {
                continue;
            }

            // Incoming values are unknown until local-to-phi mapping is implemented.
            let Some(id) = ids.next() else {
                return phi_count;
            };
            let phi_instr =
                MirInstr::value(id, MirOp::Phi { incoming: vec![], ty: local_type.clone() });

            // Insert phi at the beginning of the block
            block.instrs.insert(0, phi_instr);
            phi_count += 1;
        }
    }

    phi_count
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
