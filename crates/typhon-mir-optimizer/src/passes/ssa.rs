//! SSA construction, phi insertion, and variable renaming.
//!
//! These phases use dominance information to construct SSA form. Phi operand filling and
//! load replacement remain incomplete; consolidation does not complete those algorithms.
use indexmap::{IndexMap, IndexSet};
use rustc_hash::FxHashMap;
use typhon_mir::function::MIRFunction;
use typhon_mir::instr::{BasicBlockID, LocalID, MIRInstr, ValueID};
use typhon_mir::types::MIRType;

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
    block_id: BasicBlockID,
    /// Index in phi's incoming list to update.
    incoming_index: usize,
    /// Variable being renamed.
    local_id: LocalID,
    /// Index of phi instruction in block.
    phi_index: usize,
}

/// Variable renamer for SSA construction.
///
/// Maintains stacks of SSA values for each variable and renames all uses
/// and definitions to enforce the SSA property.
#[derive(Debug)]
pub struct VariableRenamer {
    /// Track which phi nodes need their incoming values filled.
    #[expect(
        dead_code,
        reason = "Phi-update storage is retained while SSA phi-to-local mapping and operand filling remain unfinished."
    )]
    phi_updates: Vec<PhiUpdate>,
    /// Stacks of SSA values for each variable.
    /// When we see a use of a variable, we use the top value from its stack.
    stacks: FxHashMap<LocalID, Vec<ValueID>>,
    /// Counter for generating fresh SSA value IDs.
    value_counter: u32,
}

impl VariableRenamer {
    /// Create a new variable renamer.
    #[must_use]
    pub fn new() -> Self {
        Self { phi_updates: vec![], stacks: FxHashMap::default(), value_counter: 0 }
    }

    /// Generate a fresh SSA value ID.
    const fn new_value(&mut self) -> ValueID {
        let id = self.value_counter;

        self.value_counter += 1;

        ValueID(id)
    }

    /// Push a value onto a variable's stack.
    fn push_value(&mut self, local: LocalID, value: ValueID) {
        self.stacks.entry(local).or_default().push(value);
    }

    /// Rename variables in a block and its dominated children.
    fn rename_block(
        &mut self,
        func: &mut MIRFunction,
        block_id: BasicBlockID,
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
    fn rename_instruction(&mut self, func: &MIRFunction, block_idx: usize, instr_idx: usize) {
        let instr = &func.blocks[block_idx].instrs[instr_idx];

        match instr {
            MIRInstr::Store { local, value: _value } => {
                // This is a definition - create new SSA value
                let fresh_value = self.new_value();

                self.push_value(*local, fresh_value);

                // Rename the value being stored (if it references a variable)
                // Note: Store instruction itself doesn't change, but we track the new value
            }
            MIRInstr::Load { local, .. } => {
                // This is a use - replace with top of stack for this variable
                if let Some(&current_value) = self.top_value(*local) {
                    // In SSA form, loads should be replaced with direct value references
                    // For now, we track but don't modify (will be handled by load elimination)
                    let _ = current_value;
                }
            }
            MIRInstr::Phi { .. } => {
                // Phi nodes create definitions
                // For now, assign a fresh value to represent the phi result
                // The actual phi operands will be filled in fill_phi_operands
                let _fresh_value = self.new_value();

                // Note: We need to know which variable this phi is for
                // This information should be tracked during phi insertion
                // For now, we'll handle this during phi operand filling
            }
            _ => {
                // Other instructions don't define variables
            }
        }
    }

    /// Rename all variables in a function to enforce SSA property.
    ///
    /// This uses the dominance tree to process blocks in dominance order,
    /// maintaining value stacks for each variable.
    ///
    /// ## Errors
    ///
    /// Returns an error if variable renaming encounters invalid structure.
    pub fn rename_variables(
        &mut self,
        func: &mut MIRFunction,
        dom_tree: &DominatorTree,
    ) -> OptimizerResult<usize> {
        if func.blocks.is_empty() {
            return Ok(0);
        }

        // Initialize stacks for parameters
        for param in &func.params {
            let fresh_value = self.new_value();

            self.push_value(param.local, fresh_value);
        }

        // Rename starting from entry block
        let entry_block_id = func.blocks[0].id;

        self.rename_block(func, entry_block_id, dom_tree)?;

        // Apply all phi updates
        Self::apply_phi_updates(func);

        Ok(self.value_counter as usize)
    }

    /// Restore stacks to a previous snapshot.
    fn restore_stacks(&mut self, snapshot: IndexMap<LocalID, usize>) {
        for (local, size) in snapshot {
            if let Some(stack) = self.stacks.get_mut(&local) {
                stack.truncate(size);
            }
        }
    }

    /// Take a snapshot of current stack state.
    fn snapshot_stacks(&self) -> IndexMap<LocalID, usize> {
        self.stacks.iter().map(|(local, stack)| (*local, stack.len())).collect()
    }

    /// Get the current (top) value for a variable.
    fn top_value(&self, local: LocalID) -> Option<&ValueID> {
        self.stacks.get(&local).and_then(|stack| stack.last())
    }

    /// Apply all recorded phi updates.
    const fn apply_phi_updates(_func: &mut MIRFunction) {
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
pub fn compute_definitions(func: &MIRFunction) -> IndexMap<LocalID, IndexSet<BasicBlockID>> {
    let mut definitions: IndexMap<LocalID, IndexSet<BasicBlockID>> = IndexMap::new();

    // Walk through all blocks and instructions
    for block in &func.blocks {
        for instr in &block.instrs {
            // Check if this instruction defines a local variable
            if let MIRInstr::Store { local, .. } = instr {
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

/// Construct SSA form for a function.
///
/// This is a three-phase process:
///
/// 1. Compute dominance tree and dominance frontiers
/// 2. Insert phi nodes at dominance frontiers
/// 3. Rename variables to enforce SSA property
///
/// ## Errors
///
/// Returns an error if SSA construction fails.
pub fn construct_ssa(func: &mut MIRFunction) -> OptimizerResult<()> {
    // Phase 1: Compute dominance information
    let dom_tree = DominatorTree::compute(func);
    let frontiers = DominanceFrontiers::compute(func, &dom_tree);

    // Phase 2: Insert phi nodes at dominance frontiers
    let phi_count = insert_phi_nodes(func, &frontiers)?;

    // Phase 3: Rename variables to enforce SSA property
    let mut renamer = VariableRenamer::new();
    let _value_count = renamer.rename_variables(func, &dom_tree)?;

    // SSA construction complete (inserted {phi_count} phi nodes)
    let _ = phi_count; // Suppress unused variable warning

    Ok(())
}

/// Fill phi node operands for a successor block.
fn fill_phi_operands(
    func: &MIRFunction,
    pred_id: BasicBlockID,
    succ_id: BasicBlockID,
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
        if let MIRInstr::Phi { incoming, .. } = instr {
            // For each phi node, we need to fill in the value from this predecessor
            // The phi insertion phase should have created placeholders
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

/// Insert phi nodes at dominance frontiers for all variables.
///
/// This implements the algorithm from Cytron et al., placing phi nodes
/// at join points where multiple definitions of a variable converge.
///
/// ## Errors
///
/// Returns an error if the function structure is invalid.
pub fn insert_phi_nodes(
    func: &mut MIRFunction,
    frontiers: &DominanceFrontiers,
) -> OptimizerResult<usize> {
    let mut phi_count = 0;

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
            .map_or(MIRType::Object { type_id: None }, |l| l.ty.clone());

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

            // Create phi node with placeholders for each predecessor
            // The actual values will be filled in during variable renaming
            let incoming =
                block.predecessors.iter().map(|&pred_id| (pred_id, ValueID(0))).collect();
            let phi_instr = MIRInstr::Phi { incoming, ty: local_type.clone() };

            // Insert phi at the beginning of the block
            block.instrs.insert(0, phi_instr);
            phi_count += 1;
        }
    }

    Ok(phi_count)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
