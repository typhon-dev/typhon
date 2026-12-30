//! Liveness analysis for MIR optimization.
//!
//! This module implements backward dataflow analysis to determine which values are live
//! (may be used in the future) at each program point. This analysis is essential for
//! optimizations like dead code elimination and register allocation.

use std::collections::VecDeque;

use indexmap::{IndexMap, IndexSet};
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, ValueId};

use crate::error::{OptimizerError, OptimizerResult};

/// Liveness analysis result.
///
/// Uses backward dataflow analysis to compute which values are live at each program point.
/// A value is live at a point if it may be used along some path to the function exit.
///
/// ## Block entry liveness
///
/// Find the blocks where a value is live on entry. A value defined and consumed within
/// one block need not be live on entry, so this query alone cannot prove a definition dead.
///
/// ```no_run
/// use typhon_mir::function::MirFunction;
/// use typhon_mir::instr::{BasicBlockId, ValueId};
/// use typhon_mir_optimizer::analysis::LivenessAnalysis;
/// use typhon_mir_optimizer::error::OptimizerResult;
///
/// fn live_entries(func: &MirFunction, value: ValueId) -> OptimizerResult<Vec<BasicBlockId>> {
///     let liveness = LivenessAnalysis::analyze(func)?;
///     Ok(func.blocks.iter().map(|block| block.id)
///         .filter(|&id| liveness.is_live_at(value, id))
///         .collect())
/// }
/// ```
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
        let facts: IndexMap<_, _> =
            func.blocks.iter().map(|block| (block.id, block_facts(block))).collect();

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
                let (used, defined) = &facts[&block_id];

                changed |= analysis.update_block(block, used.clone(), defined, &mut worklist);
            }
        }

        Ok(analysis)
    }
}

/// Collect uses preceding their definitions and all explicit results in one pass.
fn block_facts(block: &BasicBlock) -> (IndexSet<ValueId>, IndexSet<ValueId>) {
    let mut used = IndexSet::new();
    let mut defined = IndexSet::new();
    let mut record = |id, definitions: &IndexSet<ValueId>| {
        if !definitions.contains(&id) {
            used.insert(id);
        }
    };

    for instr in &block.instrs {
        instr.op().for_each_operand(|id| record(id, &defined));
        defined.extend(instr.result());
    }

    block.terminator.for_each_operand(|id| record(id, &defined));

    (used, defined)
}

#[cfg(test)]
mod tests {
    use typhon_mir::block::BasicBlock;
    use typhon_mir::instr::{BinOpKind, MirConst, MirInstr, MirOp, Terminator};
    use typhon_mir::types::MirType;

    use super::*;
    use crate::fixtures::mir_function;

    #[rstest::rstest]
    fn test_dead_value(#[from(mir_function)] mut func: MirFunction) {
        // Block 0: %0 = const 1; %1 = const 2; return %0
        // %1 is never used, so it should not be live
        let block = BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
                MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
            ],
            terminator: Terminator::Return(Some(ValueId(0))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        };

        func.blocks = vec![block];

        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Both values are defined in the block
        // %0 is used, %1 is not, but both are local to the block
        // Neither should be live at entry or exit (no successors)
        let live_in = analysis.get_live_values(BasicBlockId(0)).unwrap();

        assert!(live_in.is_empty());

        let live_out = analysis.get_live_out(BasicBlockId(0)).unwrap();

        assert!(live_out.is_empty());
    }

    #[rstest::rstest]
    fn test_if_else_liveness(#[from(mir_function)] mut func: MirFunction) {
        // The join consumes sparse results defined on separate branches.
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1)))],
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
                instrs: vec![MirInstr::value(ValueId(10001), MirOp::Const(MirConst::Int(2)))],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(2),
                instrs: vec![MirInstr::value(ValueId(20002), MirOp::Const(MirConst::Int(3)))],
                terminator: Terminator::Branch(BasicBlockId(3)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0)],
                successors: vec![BasicBlockId(3)],
            },
            BasicBlock {
                id: BasicBlockId(3),
                instrs: vec![MirInstr::value(ValueId(30003), MirOp::Phi {
                    incoming: vec![
                        (BasicBlockId(1), ValueId(10001)),
                        (BasicBlockId(2), ValueId(20002)),
                    ],
                    ty: MirType::Int,
                })],
                terminator: Terminator::Return(Some(ValueId(30003))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
                successors: vec![],
            },
        ];

        func.blocks = blocks;

        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Values from block 1 and 2 should be live at their exits (used in phi)
        let live_out_1 = analysis.get_live_out(BasicBlockId(1)).unwrap();

        assert!(live_out_1.contains(&ValueId(10001)));

        let live_out_2 = analysis.get_live_out(BasicBlockId(2)).unwrap();

        assert!(live_out_2.contains(&ValueId(20002)));
        assert!(!analysis.is_live_at(ValueId(30003), BasicBlockId(3)));
    }

    #[rstest::rstest]
    fn test_loop_liveness(#[from(mir_function)] mut func: MirFunction) {
        // The increment feeds the next iteration through the loop header phi.
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(0))),
                    MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(1))),
                ],
                terminator: Terminator::Branch(BasicBlockId(1)),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![BasicBlockId(1)],
            },
            BasicBlock {
                id: BasicBlockId(1),
                instrs: vec![
                    MirInstr::value(ValueId(10000), MirOp::Phi {
                        incoming: vec![
                            (BasicBlockId(0), ValueId(0)),
                            (BasicBlockId(1), ValueId(10001)),
                        ],
                        ty: MirType::Int,
                    }),
                    MirInstr::value(ValueId(10001), MirOp::BinOp {
                        op: BinOpKind::Add,
                        lhs: ValueId(10000),
                        rhs: ValueId(1),
                        ty: MirType::Int,
                    }),
                ],
                terminator: Terminator::Branch(BasicBlockId(1)),
                landing_pad: None,
                predecessors: vec![BasicBlockId(0), BasicBlockId(1)],
                successors: vec![BasicBlockId(1)],
            },
        ];

        func.blocks = blocks;

        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // The phi defines its own result; only the increment escapes along the back edge.
        assert!(!analysis.is_live_at(ValueId(10000), BasicBlockId(1)));
        assert!(analysis.get_live_out(BasicBlockId(1)).unwrap().contains(&ValueId(10001)));
    }

    #[rstest::rstest]
    fn test_phi_liveness(#[from(mir_function)] mut func: MirFunction) {
        // Both inputs are defined before the branch and used at the join.
        let blocks = vec![
            BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
                    MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
                ],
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
                instrs: vec![MirInstr::value(ValueId(30000), MirOp::Phi {
                    incoming: vec![(BasicBlockId(1), ValueId(0)), (BasicBlockId(2), ValueId(1))],
                    ty: MirType::Int,
                })],
                terminator: Terminator::Return(Some(ValueId(30000))),
                landing_pad: None,
                predecessors: vec![BasicBlockId(1), BasicBlockId(2)],
                successors: vec![],
            },
        ];

        func.blocks = blocks;

        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // Both phi inputs should be live at their respective block exits
        let live_out_1 = analysis.get_live_out(BasicBlockId(1)).unwrap();

        assert!(live_out_1.contains(&ValueId(0)));

        let live_out_2 = analysis.get_live_out(BasicBlockId(2)).unwrap();

        assert!(live_out_2.contains(&ValueId(1)));
    }

    #[rstest::rstest]
    fn test_simple_liveness(#[from(mir_function)] mut func: MirFunction) {
        // Single block with use-def:
        // %0 = const 1
        // %1 = const 2
        // %2 = add %0, %1
        // return %2
        let block = BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![
                MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(1))),
                MirInstr::value(ValueId(1), MirOp::Const(MirConst::Int(2))),
                MirInstr::value(ValueId(2), MirOp::BinOp {
                    op: BinOpKind::Add,
                    lhs: ValueId(0),
                    rhs: ValueId(1),
                    ty: MirType::Int,
                }),
            ],
            terminator: Terminator::Return(Some(ValueId(2))),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        };

        func.blocks = vec![block];

        let analysis = LivenessAnalysis::analyze(&func).unwrap();

        // All values are defined and used within the block, so nothing is live at entry
        let live_in = analysis.get_live_values(BasicBlockId(0)).unwrap();

        assert!(live_in.is_empty());

        // No successors, so nothing is live at exit
        let live_out = analysis.get_live_out(BasicBlockId(0)).unwrap();

        assert!(live_out.is_empty());
    }
}
