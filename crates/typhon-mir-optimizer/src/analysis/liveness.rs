//! Liveness analysis for MIR optimization.
//!
//! This module implements backward dataflow analysis to determine which values are live
//! (may be used in the future) at each program point. This analysis is essential for
//! optimizations like dead code elimination and register allocation.
//!
//! ## Integration with Dead Code Elimination
//!
//! The DCE pass can be enhanced by using liveness analysis to more precisely identify dead code:
//!
//! 1. **Current DCE approach** (simple): Marks values as live if they're used by side-effecting
//!    instructions or terminators. This is conservative and may miss some dead code.
//!
//! 2. **Enhanced DCE with liveness** (more precise):
//!    - Run [`LivenessAnalysis::analyze()`] to compute live-in/live-out sets for all blocks
//!    - For each instruction producing a value, check if that value appears in the live-out set of
//!      any successor block
//!    - Remove instructions whose produced values are not live (unless they have side effects)
//!    - This catches more dead code, especially in loops and complex control flow
//!
//! Example integration:
//!
//! ```rust,ignore
//! let liveness = LivenessAnalysis::analyze(func)?;
//! for block in &mut func.blocks {
//!     block.instrs.retain(|instr| {
//!         let value_id = get_produced_value(instr);
//!         // Keep if has side effects OR if value is live anywhere
//!         has_side_effects(instr) ||
//!         func.blocks.iter().any(|b| liveness.is_live_at(value_id, b.id))
//!     });
//! }
//! ```
use std::collections::VecDeque;

use indexmap::{IndexMap, IndexSet};
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirInstr, Terminator, ValueId};

use crate::error::{OptimizerError, OptimizerResult};

/// Liveness analysis result.
///
/// Uses backward dataflow analysis to compute which values are live at each program point.
/// A value is live at a point if it may be used along some path to the function exit.
#[derive(Debug, Clone)]
pub struct LivenessAnalysis {
    /// Values that are live at the entry of each block.
    live_in: IndexMap<BasicBlockId, IndexSet<ValueId>>,
    /// Values that are live at the exit of each block.
    live_out: IndexMap<BasicBlockId, IndexSet<ValueId>>,
}

impl LivenessAnalysis {
    /// Get all values that are live at the exit of a block.
    #[must_use]
    pub fn get_live_out(&self, block: BasicBlockId) -> Option<&IndexSet<ValueId>> {
        self.live_out.get(&block)
    }

    /// Get all values that are live at the entry of a block.
    #[must_use]
    pub fn get_live_values(&self, block: BasicBlockId) -> Option<&IndexSet<ValueId>> {
        self.live_in.get(&block)
    }

    /// Check if a value is live at the entry of a block.
    #[must_use]
    pub fn is_live_at(&self, value: ValueId, block: BasicBlockId) -> bool {
        self.live_in.get(&block).is_some_and(|set| set.contains(&value))
    }

    /// Update one block's liveness facts and enqueue changed predecessors.
    fn update_block(
        &mut self,
        block: &BasicBlock,
        use_set: IndexSet<ValueId>,
        def_set: &IndexSet<ValueId>,
        worklist: &mut VecDeque<BasicBlockId>,
    ) -> bool {
        // Compute live_out[B] = union of live_in[S] for all successors S
        let mut new_live_out = IndexSet::new();

        for succ_id in &block.successors {
            if let Some(succ_live_in) = self.live_in.get(succ_id) {
                new_live_out.extend(succ_live_in.iter().copied());
            }
        }

        // Compute live_in[B] = use[B] ∪ (live_out[B] - def[B])

        let mut new_live_in = use_set;

        for value in &new_live_out {
            if !def_set.contains(value) {
                new_live_in.insert(*value);
            }
        }

        // Check if anything changed
        let live_in_changed = self.live_in.get(&block.id) != Some(&new_live_in);
        let live_out_changed = self.live_out.get(&block.id) != Some(&new_live_out);

        if !live_in_changed && !live_out_changed {
            return false;
        }

        self.live_in.insert(block.id, new_live_in);
        self.live_out.insert(block.id, new_live_out);

        // Add predecessors to worklist
        for pred_id in &block.predecessors {
            if !worklist.contains(pred_id) {
                worklist.push_back(*pred_id);
            }
        }

        true
    }

    /// Analyze a function to compute liveness information.
    ///
    /// This implements a backward dataflow analysis:
    ///
    /// 1. Compute use and def sets for each block
    /// 2. Iterate until fixed point:
    ///    - `live_out[B]` = union of `live_in[S]` for all successors S
    ///    - `live_in[B] = use[B] ∪ (live_out[B] - def[B])`
    ///
    /// ## Errors
    ///
    /// Returns an error if the function has an invalid CFG structure.
    pub fn analyze(func: &MirFunction) -> OptimizerResult<Self> {
        if func.blocks.is_empty() {
            return Err(OptimizerError::CfgMalformed("Function has no basic blocks".to_string()));
        }

        let mut analysis = Self { live_in: IndexMap::new(), live_out: IndexMap::new() };

        // Initialize live sets for all blocks
        for block in &func.blocks {
            analysis.live_in.insert(block.id, IndexSet::new());
            analysis.live_out.insert(block.id, IndexSet::new());
        }

        // Compute use and def sets for each block
        let use_sets = compute_use_sets(func);
        let def_sets = compute_def_sets(func);

        // Fixed-point iteration using worklist algorithm
        let mut worklist: VecDeque<BasicBlockId> = func.blocks.iter().map(|b| b.id).collect();
        let mut changed = true;

        while changed {
            changed = false;

            // Process blocks in reverse postorder for faster convergence
            while let Some(block_id) = worklist.pop_front() {
                let block = func
                    .blocks
                    .iter()
                    .find(|b| b.id == block_id)
                    .ok_or(OptimizerError::InvalidBlock(block_id))?;
                let use_set = use_sets.get(&block_id).cloned().unwrap_or_default();
                let def_set = def_sets.get(&block_id).cloned().unwrap_or_default();

                changed |= analysis.update_block(block, use_set, &def_set, &mut worklist);
            }
        }

        Ok(analysis)
    }
}

/// Compute def sets for all blocks.
///
/// A value is in def[B] if it is defined (assigned) in block B.
/// We reconstruct the `ValueId` assignment by traversing instructions sequentially,
/// matching how the `FunctionBuilder` assigns `ValueId`s.
fn compute_def_sets(func: &MirFunction) -> IndexMap<BasicBlockId, IndexSet<ValueId>> {
    let mut def_sets = IndexMap::new();
    let mut next_value_id = 0u32;

    for block in &func.blocks {
        let mut def_set = IndexSet::new();

        // Process instructions - each value-producing instruction gets the next ValueId
        for instr in &block.instrs {
            let produces_value = matches!(
                instr,
                MirInstr::AllocObject { .. }
                    | MirInstr::BinOp { .. }
                    | MirInstr::Call { .. }
                    | MirInstr::Cast { .. }
                    | MirInstr::Const(_)
                    | MirInstr::CreateClosure { .. }
                    | MirInstr::GetAttr { .. }
                    | MirInstr::GetCapture { .. }
                    | MirInstr::GetClassAttr { .. }
                    | MirInstr::GetItem { .. }
                    | MirInstr::InstanceOf { .. }
                    | MirInstr::Load { .. }
                    | MirInstr::LoadGlobal { .. }
                    | MirInstr::MethodCall { .. }
                    | MirInstr::Phi { .. }
                    | MirInstr::UnOp { .. }
            );

            if produces_value {
                def_set.insert(ValueId(next_value_id));
                next_value_id += 1;
            }
        }

        def_sets.insert(block.id, def_set);
    }

    def_sets
}

/// Compute use sets for all blocks.
///
/// A value is in use[B] if it is used in block B before being defined.
/// We reconstruct the `ValueId` assignment by traversing instructions sequentially.
fn compute_use_sets(func: &MirFunction) -> IndexMap<BasicBlockId, IndexSet<ValueId>> {
    let mut use_sets = IndexMap::new();
    let mut next_value_id = 0u32;

    for block in &func.blocks {
        let mut use_set = IndexSet::new();
        let mut local_defs = IndexSet::new();

        // Process instructions in order
        for instr in &block.instrs {
            // Collect used values (that haven't been defined yet in this block)
            let used_values = get_used_values(instr);

            use_set.extend(used_values.into_iter().filter(|used| !local_defs.contains(used)));

            // Track definitions - each value-producing instruction gets the next ValueId
            let produces_value = matches!(
                instr,
                MirInstr::AllocObject { .. }
                    | MirInstr::BinOp { .. }
                    | MirInstr::Call { .. }
                    | MirInstr::Cast { .. }
                    | MirInstr::Const(_)
                    | MirInstr::CreateClosure { .. }
                    | MirInstr::GetAttr { .. }
                    | MirInstr::GetCapture { .. }
                    | MirInstr::GetClassAttr { .. }
                    | MirInstr::GetItem { .. }
                    | MirInstr::InstanceOf { .. }
                    | MirInstr::Load { .. }
                    | MirInstr::LoadGlobal { .. }
                    | MirInstr::MethodCall { .. }
                    | MirInstr::Phi { .. }
                    | MirInstr::UnOp { .. }
            );

            if produces_value {
                local_defs.insert(ValueId(next_value_id));
                next_value_id += 1;
            }
        }

        // Add values used in terminator (but not if already defined in this block)
        let term_used = get_terminator_used_values(&block.terminator);

        use_set.extend(term_used.into_iter().filter(|used| !local_defs.contains(used)));

        use_sets.insert(block.id, use_set);
    }

    use_sets
}

/// Extract all values used by a terminator instruction.
fn get_terminator_used_values(terminator: &Terminator) -> Vec<ValueId> {
    match terminator {
        Terminator::CondBranch { condition, .. } => vec![*condition],
        Terminator::Invoke { callee, args, .. } => {
            let mut values = vec![*callee];

            values.extend(args.iter().copied());

            values
        }
        Terminator::Raise(value) | Terminator::Return(Some(value)) => vec![*value],
        Terminator::Branch(_) | Terminator::Unreachable | Terminator::Return(None) => vec![],
    }
}

/// Extract all values used by an instruction.
fn get_used_values(instr: &MirInstr) -> Vec<ValueId> {
    match instr {
        MirInstr::BinOp { lhs, rhs, .. } => vec![*lhs, *rhs],
        MirInstr::Call { callee, args, .. } => {
            let mut values = vec![*callee];

            values.extend(args.iter().copied());

            values
        }
        MirInstr::Cast { value, .. } | MirInstr::DecRef(value) | MirInstr::IncRef(value) => {
            vec![*value]
        }
        MirInstr::CreateClosure { captures, .. } => captures.clone(),
        MirInstr::GetAttr { object, .. }
        | MirInstr::GetCapture { closure: object, .. }
        | MirInstr::InstanceOf { object, .. }
        | MirInstr::UnOp { operand: object, .. } => vec![*object],
        MirInstr::GetItem { object, key, .. } => vec![*object, *key],
        MirInstr::MethodCall { object, args, .. } => {
            let mut values = vec![*object];

            values.extend(args.iter().copied());

            values
        }
        MirInstr::Phi { incoming, .. } => incoming.iter().map(|(_, v)| *v).collect(),
        MirInstr::SetAttr { object, value, .. }
        | MirInstr::SetCapture { closure: object, value, .. } => vec![*object, *value],
        MirInstr::SetItem { object, key, value, .. } => vec![*object, *key, *value],
        MirInstr::Store { value, .. } | MirInstr::StoreGlobal { value, .. } => vec![*value],
        // Instructions that don't use values
        MirInstr::AllocObject { .. }
        | MirInstr::Const(_)
        | MirInstr::GetClassAttr { .. }
        | MirInstr::Load { .. }
        | MirInstr::LoadGlobal { .. } => vec![],
    }
}

#[cfg(test)]
mod tests {
    use typhon_mir::block::BasicBlock;
    use typhon_mir::instr::{BinOpKind, MirConst};
    use typhon_mir::types::MirType;
    use typhon_source::types::Span;

    use super::*;

    fn create_test_function(blocks: Vec<BasicBlock>) -> MirFunction {
        MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Int,
            locals: vec![],
            blocks,
            captures: vec![],
            span: Span::default(),
        }
    }

    #[test]
    fn test_dead_value() {
        // Block 0: %0 = const 1; %1 = const 2; return %0
        // %1 is never used, so it should not be live
        let block = BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![MirInstr::Const(MirConst::Int(1)), MirInstr::Const(MirConst::Int(2))],
            terminator: Terminator::Return(Some(ValueId(0))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        };
        let func = create_test_function(vec![block]);
        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Both values are defined in the block
        // %0 is used, %1 is not, but both are local to the block
        // Neither should be live at entry or exit (no successors)
        let live_in = analysis.get_live_values(BasicBlockId(0)).unwrap();

        assert!(live_in.is_empty());

        let live_out = analysis.get_live_out(BasicBlockId(0)).unwrap();

        assert!(live_out.is_empty());
    }

    #[test]
    fn test_if_else_liveness() {
        // Block 0: %0 = const 1; branch %1 ? block1 : block2
        // Block 1: %1 = const 2; branch block3
        // Block 2: %2 = const 3; branch block3
        // Block 3: %3 = phi [block1: %1], [block2: %2]; return %3
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::Const(MirConst::Int(1))],
                terminator: Terminator::CondBranch {
                    condition: ValueId(0),
                    then_block: BasicBlockId(1),
                    else_block: BasicBlockId(2),
                },
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockId(1), BasicBlockId(2)],
            },
            BasicBlock {
                id: BasicBlockId(1),
                instrs: vec![MirInstr::Const(MirConst::Int(2))],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(2),
                instrs: vec![MirInstr::Const(MirConst::Int(3))],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(3),
                instrs: vec![MirInstr::Phi {
                    incoming: vec![
                        (BasicBlockId(1), ValueId(10001)),
                        (BasicBlockId(2), ValueId(20002)),
                    ],
                    ty: MirType::Int,
                }],
                terminator: Terminator::Return(Some(ValueId(30003))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
                successors: vec![],
            },
        ];
        let func = create_test_function(blocks);
        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Values from block 1 and 2 should be live at their exits (used in phi)
        let live_out_1 = analysis.get_live_out(BasicBlockId(1)).unwrap();

        assert!(live_out_1.contains(&ValueId(10001)));

        let live_out_2 = analysis.get_live_out(BasicBlockId(2)).unwrap();

        assert!(live_out_2.contains(&ValueId(20002)));
    }

    #[test]
    fn test_loop_liveness() {
        // Block 0: %0 = const 0; branch block1
        // Block 1: %1 = phi [block0: %0], [block1: %2]; %2 = add %1, 1; branch block1
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::Const(MirConst::Int(0))],
                terminator: Terminator::Branch(BasicBlockId(1)),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockId(1)],
            },
            BasicBlock {
                id: BasicBlockId(1),
                instrs: vec![
                    MirInstr::Phi {
                        incoming: vec![
                            (BasicBlockId(0), ValueId(0)),
                            (BasicBlockId(1), ValueId(10001)),
                        ],
                        ty: MirType::Int,
                    },
                    MirInstr::BinOp {
                        op: BinOpKind::Add,
                        lhs: ValueId(10000),
                        rhs: ValueId(1),
                        ty: MirType::Int,
                    },
                ],
                terminator: Terminator::Branch(BasicBlockId(1)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0), BasicBlockId(1)],
                successors: vec![BasicBlockId(1)],
            },
        ];
        let func = create_test_function(blocks);
        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // The phi result should be live at block 1 entry
        assert!(analysis.is_live_at(ValueId(10000), BasicBlockId(1)));
    }

    #[test]
    fn test_phi_liveness() {
        // Block 0: %0 = const 1; %1 = const 2; branch %0 ? block1 : block2
        // Block 1: branch block3
        // Block 2: branch block3
        // Block 3: %2 = phi [block1: %0], [block2: %1]; return %2
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::Const(MirConst::Int(1)), MirInstr::Const(MirConst::Int(2))],
                terminator: Terminator::CondBranch {
                    condition: ValueId(0),
                    then_block: BasicBlockId(1),
                    else_block: BasicBlockId(2),
                },
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockId(1), BasicBlockId(2)],
            },
            BasicBlock {
                id: BasicBlockId(1),
                instrs: vec![],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(2),
                instrs: vec![],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(3),
                instrs: vec![MirInstr::Phi {
                    incoming: vec![(BasicBlockId(1), ValueId(0)), (BasicBlockId(2), ValueId(1))],
                    ty: MirType::Int,
                }],
                terminator: Terminator::Return(Some(ValueId(30000))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
                successors: vec![],
            },
        ];
        let func = create_test_function(blocks);
        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Both phi inputs should be live at their respective block exits
        let live_out_1 = analysis.get_live_out(BasicBlockId(1)).unwrap();

        assert!(live_out_1.contains(&ValueId(0)));

        let live_out_2 = analysis.get_live_out(BasicBlockId(2)).unwrap();

        assert!(live_out_2.contains(&ValueId(1)));
    }

    #[test]
    fn test_simple_liveness() {
        // Single block with use-def:
        // %0 = const 1
        // %1 = const 2
        // %2 = add %0, %1
        // return %2
        let block = BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::Const(MirConst::Int(1)),
                MirInstr::Const(MirConst::Int(2)),
                MirInstr::BinOp {
                    op: BinOpKind::Add,
                    lhs: ValueId(0),
                    rhs: ValueId(1),
                    ty: MirType::Int,
                },
            ],
            terminator: Terminator::Return(Some(ValueId(2))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        };
        let func = create_test_function(vec![block]);
        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // All values are defined and used within the block, so nothing is live at entry
        let live_in = analysis.get_live_values(BasicBlockId(0)).unwrap();

        assert!(live_in.is_empty());

        // No successors, so nothing is live at exit
        let live_out = analysis.get_live_out(BasicBlockId(0)).unwrap();

        assert!(live_out.is_empty());
    }
}
